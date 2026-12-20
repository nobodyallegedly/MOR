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
- **How an act is signed.** The signature signs the act id, with a key of the signer's identity, under a scheme Identity names. Which key signs which act, and how it is bound to the identity, is Identity's (Identity, rules 1, 5 and 27). A verifier MUST check that the signature is valid for that key, and that the key is bound to the signer's identity by an act that counts. Every verifier implements both founding schemes (§9); no act is unchecked for its scheme.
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
- **Text in an act.** Every text string in an act, a map's key included, MUST be canonical text, as Text defines it. An act that carries one that is not is invalid (§5).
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

The signature is an array of three items: `[ scheme, key, sig ]`. The scheme is an unsigned integer, 1, 2 or 3, or a hash, the fingerprint of a specification; the key and the signature are byte strings. In an act's signature the scheme is 1 or 2, naming a founding scheme; a signature whose scheme is 3 or a hash is invalid. The founding schemes, which of an identity's keys each is tied to, and the length of the key and of the signature under each, are Identity's.

- The act id is the tagged hash, tag `MOR/act`, of the encoded outside. A verifier MUST compute it from the outside as held, and MUST name the act by it and by nothing else. A verifier that holds two copies of one act id that differ in their signature MUST keep the one whose signature is valid; what a relay does with the other is Envelopes'.
- **Opening.** A verifier MUST check an act in this order: that the outside is in its shape; that SHA-256 of the locked bytes equals the locked hash; then, where it holds the key, that the key opens the locked bytes with the nonce; that the tagged hash, tag `MOR/inside`, of what they open to equals the inside commitment; and that what they open to is deterministic CBOR in the shape of the inside, with canonical text in every text string. Bytes outside the shape of the outside or of the inside, or nested too deep, are not an act. An act whose locked bytes do not hash to its locked hash, or whose key does not open them, or whose inside does not hash to its commitment, is invalid (§5).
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
- **`text`** names, by act id, the **Text act** that carries the act's human form: an act of Text, type 0, whose payload carries one canonical text, which any client can show, with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST reach such a Text act: directly, by `text` in its own format, or indirectly, through the acts it names. The route is each layer's: an act of Money by its own `text`, or through the act it serves, answers or closes; Terms by `body`; a Statement through the Terms it names; an act of Envelopes by the field its format gives; an act of Development by its field 9. The Text act comes first; the acts that need it are made after it and point to it. An act of those four layers whose fields reach no Text act is not valid; one whose route to it runs through an act the verifier does not hold is unchecked. Acts of Identity and of Text carry no `text` and need none; nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 8).

## 5. The answers

A **verifier's answer** is one word of this list, given with its ground: the rule it is given under, and the acts it rests on. The list is closed: a verifier MUST give one of these words and no other, and no layer's part adds a word of its own; each layer's part says of which of its things each word is said. A verifier answers questions; it decides no dispute.

- **valid**: the core can verify it. The act is held fully, and passes every check the core makes from bytes: the shape, the signature, its place in its sequence, what it names, the rules of its layer and of the layers below it, and the rules of the cMIP each of its sockets names, with the core's guarantees (§6) beneath them: one check, not two. In Agreements, valid is always given under the cMIPs the agreement names, and the answer names them.
- **not valid**: the act is held fully and fails a check the core makes. Not valid is not invalid.
- **invalid**: the act's own bytes show that it cannot count as what it claims to be: its locked bytes, key or commitment do not agree (§3, Opening), its `prev` is missing or has more than one entry (§3, Sequences), its signature's scheme is 3 or a hash (§3, The shape of an act), a text string of its inside is not canonical (§3, Text in an act), or a layer's part says so of one of its checks. An invalid act counts for nothing; it stays readable, and a verifier shows it, with the answer. An act is never invalid where an act the verifier does not hold could change the answer.
- **not an act**: the bytes are outside the shape of an act (§3). It is said with no layer's name.
- not an act of that layer: the bytes have the shape of an act and fall outside the format of the type they claim (§3, Closed formats). It is said with the layer's name, "not a Money act", or with the cMIP's where a cMIP's type was named; one wording, so that a client shows one thing.
- **unchecked**: the verifier lacks something it would need to answer: an act it does not hold or holds in part, a cMIP or a Module it does not implement, a key it was not given, a relay a rule names that it could not reach. Unchecked is never a yes and never a no. An answer that depends on an unchecked answer is unchecked. A verifier that lacks a cMIP an act names MUST answer unchecked for every question that cMIP answers; it has no other way to the result.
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

- **Header**: lines at the head of a Text act that is the human form of one or more acts, each line the human translation of one field of one of those acts, written from the bytes. The header is the client's: no verifier reads it, and no answer of §5 rests on it. Acts of Envelopes, Money, Agreements and Development carry header lines, the encryption key (Envelopes, type 4) excepted; acts of Identity and of Text carry none, and where one is listed in a header it is written by its layer and type, in the kind line's form. A tool reads an act's layer from the inside's `spec`, for every act.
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
- **The founding signature schemes** are two, each tied to one of an identity's keys: scheme 1 is the signing key's, scheme 2 the chain key's (Identity, §3, Identity's conventions). Scheme 3 is named and not given, and its number is never reused; the numbers do not change. Every verifier implements both. A post-quantum scheme for the signing key is MOR2's; none is specified in this version, the chain key's scheme being post-quantum already. A scheme published as a specification is not an identity's: its fingerprint names it only for a signature inside a payload, as a cMIP or an agreement defines it, never for the key that signs an act.
- **The lock** is one scheme, XChaCha20-Poly1305, and the shape of an act has no field that names another.
- **How an act is anchored**, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
- **The key of `text`** in each layer's formats is that layer's part's; Money's is the encoding's. `for` is one field, key 11, in Terms and Statements too.
- **The identifier of a relay** is the identity that operates it, and none of its own.
- **The nesting depth** of an act is at most 128 levels below the outermost item (§3, Encoding and conventions).
- **Test vectors** of the running summary over 0 to 11 acts are given with Envelopes' conformance vectors.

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
- **Home rule**: what decides, among an identity's homes, which homes' receipts make a rotation count, and which of two competing rotations counts: one home **authoritative**, or a **threshold** of distinct operators; declared by the identity, or the default this part gives (rule 41).
- **Counts**: of a chain act, that it is the chain's act at its position for every verifier; of a receipt, an objection, an absence statement or a cosignature, that it is read toward what it is evidence of.
- **Log summary**: an act (type 9) by a home's operator stating the size of the home's log of receipts and its root, a Merkle tree hash over the log. An **auditor** is any identity the owner declares to check that each new log summary of a home extends the last, to cosign it, and to sign absence statements; an auditor need run no relay. A **cosignature** (type 10) is an auditor's act over a log summary; an **absence statement** (type 13) is an auditor's act naming a homeless rotation and a home it found not answering. An **audit** is a declaration by the identity that its homes' receipts count only under a log summary **cosigned** by at least a stated number of its auditors (rule 52).
- **Route**: an entry of a routes act (type 3) stating where acts of one **scope** are found, the scope being a specification or everything else. An **outbox route** says where the identity's own acts of that scope are fetched; an **inbox route** says where others deliver acts of that scope addressed to it. Everything in a route is a hint.
- **Name**: an act (type 4) by which an identity claims a text as its name under a naming cMIP (task 2); a **name withdrawal** (type 5) ends the claim.
- **Link**: a two-sided tie between an identity and another identity, or an account on another protocol: a **link claim** (type 6) by one side and a **link confirmation** (type 7) by the other; a **link termination** (type 8) by either side ends it. Either side may start a link: an account on another protocol signs first, and the MOR identity publishes the claim carrying that signature as its proof. A link gives no authority.
- **Declaration**: an entry of a genesis or a rotation stating, under a specification and a kind that specification defines, a value; the layers' parts and cMIPs' specifications define the kinds. The **declarations slot** is the field that carries them, which only the chain key changes (rule 31).
- **End**: the declaration, of the kind this part defines under its own name, by which the identity ends on MOR. An end whose value points to an account on another protocol is the **transfer**: the identity ends here, one way, and points to where its holder continues.
- **Homeless rotation**: a rotation marked homeless, by which an owner whose homes are **gone**, shown no longer to serve as rule 46 says, moves the identity to new homes under the new homes' receipts.
- **Objection**: an act (type 12) by the operator of a home a homeless rotation leaves, naming the homeless rotation and showing the home alive after it was made.
- **Closure**: a flag carried in an operator's own rotation stating that every home of that operator stops serving every identity (rule 50).
- **Escape endorsement**: an act (type 14) signed with the owner's current signing key, naming a homeless rotation; with it the homeless rotation carries both keys, and is an **escape with both keys** (rule 53). It may name earlier rotations at the same position as **abandoned**: rotations the owner gives up, which never count afterwards.
- **Final**: of a homeless rotation, that no objection can make it not valid any longer (rule 55); until then it is **provisional**.
- **Succession** and **recovery**: Identity has no succession: no act of this part makes an identity another's, and no one acts in an identity's name. The recovery this part gives an owner is the escape with both keys; there is no other.

## 3. The data each act carries

### Identity's conventions

- **The chain key commitment** is the tagged hash, tag `MOR/safety`, of the scheme's bytes followed by the key's bytes. The scheme's bytes are one byte holding the number of the chain key's scheme, 2 (rules 1 and 27). A verifier MUST compute it from the scheme and the key as the rotation's signature gives them, the scheme having been checked to be 2; a signature whose scheme is not the one the commitment was computed over does not match it.
- **The signature schemes.** The founding schemes and the lengths each sets:

| scheme | name | public key | signature | used by |
| --- | --- | --- | --- | --- |
| 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes, x-only | 64 bytes | the signing key |
| 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | the chain key |

  A signature under scheme 2 is made in FIPS 205's pure mode, with no pre-hash, over the 32 bytes of the act id, with the context string `MOR`. A key or a signature of a founding scheme whose length is not the table's makes the act invalid. The column "used by" is a rule: the signing key is of scheme 1 and the chain key of scheme 2, and a verifier checks it at every chain act (rules 1 and 27). Scheme 3 is named and not given, and its number is never reused (the frame, §9).
- **Hashes.** Every hash this part defines is tagged, but one: plain SHA-256 is used in Identity only in the Merkle tree of a home's log (type 9).
- **The forms this part's formats use**, in CDDL:
  - `scheme = 1 / 2 / 3 / hash`: the form is kept as the bytes have it; of its values, 1 is the signing key's founding scheme and 2 the chain key's; 3 is named and not given, and a hash, the fingerprint of a specification, names no scheme of an identity's key, so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid (the frame, §3; rules 1 and 27); any other value is invalid.
  - `signing-key = [ scheme, key: bstr ]`. This is the form of a key in the human form `mkey` (the frame, §3, Written for people).
  - `chain-key-commit = [ scheme, commit: hash ]`.
  - `home = [ operator: hash / null, hint: tstr ]`: the operator's identity, `null` for the identity itself; the address hint.
  - `home-rule = [ 0, index: uint ] / [ 1, threshold: uint ]`: form 0 names one home, authoritative, by its index in the home list, counted from 0; form 1 names how many distinct operators' homes must hold a rotation.
  - `audit = [ threshold: uint, auditors: [+ hash] ]`.
  - `declaration = [ spec: hash, kind: uint, value: any / null ]`: `null` removes the kind.
  - `other-side = [ protocol: tstr, identifier: bstr ]`: an account on a protocol, named as that protocol names it. A MOR identity is written with the protocol `mor`, three small letters exactly, and the identity's 32 bytes as the identifier; a `mor` identifier of another length names no MOR identity, and no client follows it.
  - `kept-tip = [ act: hash, position: uint, summary: hash ]`: the summary is the running summary including the act at that position, the one the next act of the sequence would carry.
  - `route = [ scope: hash / null, hints: [+ tstr], ? kind: 0 / 1 ]`: the scope a specification's fingerprint, or `null` for everything else; kind 0, the outbox route, is the default and is written as absent, never as 0; kind 1 is the inbox route.
- **The outside and the inside of Identity's acts.** A genesis carries no `signer`, no `binding`, no `prev` and no `objects`; its signer is the identity it begins. A rotation carries `signer` and no `binding`; it carries no `prev` in the inside, naming the chain act before it in its own payload; `objects` on a rotation, if present, is not read. An inside position or running summary on a chain act is not read, nor are its `refs`, its hint or an outside `to`. Every other act of Identity is an everyday act and carries `signer`, `binding` and `prev`. An act of these types whose outside or inside departs from this is invalid.
- **What an Identity act names in `objects`.** A name withdrawal names the name act it withdraws, in an entry `[ signer, name act ]`. A link confirmation and a link termination name the link claim they answer, in an entry `[ claim's signer, claim ]`; a verifier reads any entry whose second item is the claim. A cosignature names the log summary it signs, in an entry `[ home's operator, log summary ]`. For these four kinds one such entry is enough, and the act may carry more, each naming an act; two Identity acts naming one act so are a fork of that chain as Envelopes reads it, which Identity reads as normal and on which nothing of Identity turns. An objection, an absence statement and an escape endorsement name exactly one entry, `[ identity, homeless rotation ]`: the identity whose homeless rotation is in question, and that rotation; more entries, or none, puts the act outside its format.
- **Which key signs which type.** The genesis is signed by the signing key it declares; a rotation by the chain key the chain act before it committed; a home receipt, a log summary and an objection by the operator's signing key, in the operator's own sequence; a cosignature and an absence statement by the auditor's signing key, in the auditor's own sequence; routes, names, links and name withdrawals by the identity's signing key, in its sequence; an escape endorsement by the owner's current signing key, its `binding` naming the chain act just before the homeless rotation it endorses.
- **On a list in a header** (the frame, §7), an Identity act is written `Identity, ` and its type's name.
- **Types not written.** Types 11, 15 and 16 are not written, and never reused.

### Type 0, Genesis

The payload is a map with these keys, 0, 1 and 2 required:

| key | name | value |
| --- | --- | --- |
| 0 | signing key | `signing-key`: the first signing key |
| 1 | chain key | `chain-key-commit`: the commitment of the chain key that signs the first rotation |
| 2 | homes | `[+ home]`: at least one home |
| 3 | home rule | `? home-rule`: only with several homes (rule 2) |
| 4 | declarations | `? [+ declaration]` |
| 5 | audit | `? audit` |

No other key is written.

### Type 1, Rotation

The payload is a map with these keys, 0 to 4 required:

| key | name | value |
| --- | --- | --- |
| 0 | prev | a hash: the chain act before this one |
| 1 | position | `uint`, from 1: this act's position in the identity chain |
| 2 | signing key | `signing-key`: the new signing key |
| 3 | chain key | `chain-key-commit`: the commitment of the chain key that signs the next rotation |
| 4 | kept | `[* kept-tip]`: the sequences kept, one tip each |
| 5 | disowned | `? [+ hash]`: the acts disowned |
| 6 | homes | `? [+ home]`: the new home list, replacing the one in effect |
| 7 | home rule | `? home-rule / null`: a new rule, or `null` to remove the declared rule |
| 8 | declarations | `? [+ declaration]` |
| 9 | | not written, and never reused |
| 10 | audit | `? audit / null`: a new audit, or `null` to remove it |
| 11 | homeless | `? true`: the rotation is a homeless rotation (rule 46) |
| 12 | closure | `? true`: the operator's homes close (rule 50) |

A field that is absent leaves what the chain had in effect; keys 7 and 10 written as `null` remove it. Keys 11 and 12 are written only as `true`, and are absent otherwise. The end is a declaration at key 8 (rule 31, The end): `[ IDENTITY, 0, true / other-side ]`, `IDENTITY` being this part's own fingerprint; `true` is an end with no pointer, an `other-side` is the transfer; any other value is invalid.

### Type 2, Home receipt

| key | name | value |
| --- | --- | --- |
| 0 | identity | a hash: the identity whose chain act is held |
| 1 | act | a hash: the chain act |
| 2 | position | `uint`: the chain act's position in the identity chain, 0 for the genesis |
| 3 | log position | `uint`: the receipt's position in the home's log |

All four keys are required. The log position is a counter the home keeps, 0 for its first receipt and one more for each receipt it signs, for any identity; it is the receipt's index in the home's Merkle tree (type 9).

### Type 3, Routes

| key | name | value |
| --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first routes act, then the previous version plus one |
| 1 | previous | `? hash`: the routes act this one replaces; absent only at version 1 |
| 2 | routes | `[* route]` |

Keys 0 and 2 are required. Version 0, version 1 with key 1 written, or a later version without it, is invalid. An identity MAY declare no inbox route.

### Type 4, Name

| key | name | value |
| --- | --- | --- |
| 0 | name | `tstr`: the text claimed |
| 1 | naming | a hash: the cMIP that answers task 2 for this claim |

Both keys are required; key 1 is the socket of task 2.

### Type 5, Name withdrawal

The payload is an empty map. The name withdrawn is named in `objects`.

### Type 6, Link claim

| key | name | value |
| --- | --- | --- |
| 0 | other side | `other-side`: the account the identity claims a link to |
| 1 | proof | `? bstr`: a proof, for task 3, that the other side is the claimant's |

Key 0 is required.

### Type 7, Link confirmation

The payload is an empty map. The claim confirmed is named in `objects`.

### Type 8, Link termination

The payload is an empty map. The claim whose link ends is named in `objects`. A termination is signed by the MOR side of the link; an account on another protocol ends a link by that protocol's own means.

### Type 9, Log summary

| key | name | value |
| --- | --- | --- |
| 0 | size | `uint`: the number of receipts in the home's log |
| 1 | root | a hash: the Merkle tree hash over the log |
| 2 | prev | `? hash`: the log summary before this one |

Keys 0 and 1 are required. The root is the Merkle tree hash of RFC 9162, section 2.1, with plain SHA-256, over the act ids of the home's receipts in log order: a leaf is SHA-256 of the byte 0x00 followed by the act id, a node is SHA-256 of the byte 0x01 followed by its left child and its right child, and the root over no receipts is SHA-256 of nothing. A receipt's log position is its index in the tree.

**The proofs a verifier is handed.** Proofs are not acts; a home serves them on request beside its summary, and anyone may carry them. A verifier checks a proof only where it holds both acts the proof names.

- `inclusion-proof = [ summary: hash, receipt: hash, index: uint, path: [* hash] ]`: the summary a log summary's act id, the receipt a home receipt by the same operator, the index equal to the receipt's key 3 and lower than the summary's size, the path the audit path of RFC 9162, section 2.1.3.1. A verifier checks it by section 2.1.3.2 against the summary's size and root; an index that is not the receipt's key 3 proves nothing.
- `consistency-proof = [ old: hash, new: hash, path: [* hash] ]`: two log summaries of one operator and the consistency path of RFC 9162, section 2.1.4.1; a verifier checks it by section 2.1.4.2. An old size of 0, or larger than the new, proves nothing.

A proof that fails proves nothing, and makes no act invalid.

### Type 10, Cosignature

The payload is an empty map. The log summary cosigned is named in `objects`.

### Type 12, Objection

| key | name | value |
| --- | --- | --- |
| 0 | identity | a hash: the identity whose homeless rotation the home objects to |

Key 0 is required.

### Type 13, Absence statement

| key | name | value |
| --- | --- | --- |
| 0 | operator | a hash: the operator whose home did not answer |
| 1 | last summary | `? hash`: the last log summary of that home the auditor has seen |

Key 0 is required.

### Type 14, Escape endorsement

| key | name | value |
| --- | --- | --- |
| 0 | abandoned | `? [+ hash]`: earlier rotations at the same position that the owner abandons |

## 4. The validity rules

### The genesis

Rule 1. Genesis. A verifier MUST check a genesis so: its outside carries no `signer` and no `binding`, and its inside no `prev` and no `objects`; the scheme and key in its signature are the signing key its key 0 declares, whose scheme is 1, and the signature is valid under it; the chain key commitment at its key 1 names scheme 2; it declares at least one home; a home rule it declares fits its homes (rule 2); an audit it declares is satisfiable (rule 52). A genesis that fails any of these is invalid. The identity is the genesis act's id, and the genesis is the identity's chain act at position 0. Where a rule of the core asks for the signer of a genesis, it is the identity the genesis begins.

Rule 2. Several homes: the home rule, and its default. A verifier counts an identity's homes by distinct operators: every entry whose operator is `null`, and every entry naming the identity itself, count together as one operator, the identity; every other entry counts under the identity it names, once however many entries name it. With several homes a genesis or a rotation MAY declare a home rule; a declared rule is valid only where the home list names at least two distinct operators; under form 0 the index MUST be below the number of entries; under form 1 the threshold MUST be at most the number of distinct operators and more than half of it. A verifier MUST check a declared rule against the home list in effect with it, at the genesis and at every rotation (rules 1 and 27). Where no rule is declared, the default of rule 41 applies; the default is always one of the two declared forms, never a third. Under either form, at most one of two competing rotations can ever count (rule 40). The home list and the rule in effect are those the latest counting chain act sets.

Rule 3. A single home's security is the owner's. Where an identity's homes are of one operator, or one home is authoritative, that home's receipt alone makes a rotation count (rule 28), and a verifier checks it against no other home. *Client conformance:* a client SHOULD tell an owner who relies on a single home, or on an authoritative home, plainly, that the home's key security is part of their own. No verifier can check it.

Rule 4. Self-hosting is a trust model. A self-hosted identity is trusted on its own signatures: its rotation counts with no home receipt, and first held wins (rule 30) does not apply to it; a verifier holding one rotation at a position counts it. A self-hosted home signs no home receipts: the rotation the identity itself serves stands in for one, and the identity re-homes by a rotation that counts on its own signatures. A homeless rotation at a self-hosted identity counts only with an escape endorsement (rule 53), and only once the new homes' receipts meet the new rule: its old home, the identity itself, is never gone. Two rotations served at one position of a self-hosted identity are a fork nothing resolves: no rotation counts there, and the owner leaves it only by the escape with both keys (rule 29, second exception).

### The checks on every act

Rule 5. The verifier runs the checks. A verifier MUST run this part's checks, in this order: the checks on every act (the frame, §3, Opening; rules 6 and 7); the genesis checks (rule 1); the rotation checks (rule 27); the everyday checks (rules 7 and 33 to 35); the home receipt checks (rules 20, 21 and 52); conflicting home receipts (rules 44 and 45); log summaries and audits (rule 52); the homeless procedure (rules 46 to 49 and 53 to 55); the objection and absence statement checks (rules 48 and 49); resolving an operator (rule 21); which rotation counts (rule 28); which value counts (the paragraph after rule 17; rules 14, 15 and 31). Where a check does not say what its failure means, the act is invalid. A check the verifier cannot run for want of an act it does not hold makes the act unchecked. In particular, a verifier MUST check the signature against the key it names, and, for an everyday act, that the `binding` names a counting chain act that bound that key (rule 7). A verifier MUST itself compute from signed acts which chain act is the tip, which key signs and whether a rotation counts, and MUST NOT take a home's or any relay's word for it (the frame, §7).

The answers of the frame (§5), as this part gives them. Invalid: an act whose own bytes fail a check of this part, as each check says. Not valid: an act left out or disowned (rule 34); an act signed after an end (rule 31, The end); a rotation that passes its checks and does not count, because another counts at its position or an objection stands; a receipt its operator's rotation did not keep (rule 21). Unchecked: an act named and not held; a rotation whose receipts are lacking (rule 28); an act below a kept tip whose line is not rebuilt; evidence whose signer's chain cannot be resolved. Fork: two chain acts at one position, or two routes acts naming one predecessor. As shown: every answer of which chain act is latest, and every answer that rests on the verifier's own attempt to reach a home. A verifier that cannot tell answers unchecked: not valid under rule 34 needs the line of every kept tip of the rotation rebuilt and the act in none of them; a rotation built on a rotation the verifier does not hold, and every act bound to it, is unchecked; where an objection that would make a homeless rotation not valid is itself unchecked, the position is unchecked.

Every verifier gives the same answer from the same inputs: the identity chain, the signer's sequences up to the kept tips, the inclusion proofs and content keys it was handed, the same attempts to reach the homes, and the same acts found at the signer's homes. An answer that rests on the verifier's own failed attempt to reach a home is given as shown, naming the attempt; reading and following the identity MAY rest on such an answer, and nothing else MAY: for every other purpose it is unchecked until it no longer rests on the verifier's own attempt.

Rule 6. A signing key never adds to the identity chain. A verifier MUST NOT count as a chain act any act signed with a signing key, or with any key other than the chain key the chain act before it committed; such an act claiming type 0 or 1 is invalid, the genesis excepted (rule 1).

Rule 7. A chain key signs only rotations. An act signed with a chain key MUST be a rotation; any other act so signed is invalid. An everyday act MUST be signed with the signing key bound by the chain act its `binding` names, that chain act being a chain act of the identity named in `signer`; signing with the key declared at key 0 or key 2 of a chain act is what binding means. A verifier MUST check an everyday act so: where the `binding` is not held, the act is unchecked; where it names a rotation that does not count yet, the act is unchecked, naming the rotation and the receipts lacking; where it names a rotation that can no longer count, the act is not valid; where it names a rotation an escape endorsement abandons, the act is answered as rule 34 answers a left-out act; where it names the rotation carrying an end, or a later one, the act is not valid, naming the end; where the scheme or the key in the signature is not what that chain act set as the signing key, the act is invalid, and this failure is read before the others.

Rule 8. Not written.

Rule 9. A client implements every layer it acts on. Not written here: the frame states it (§2, Client conformance).

Rules 10 and 11. Not written.

### Finding, links and routes

Rule 12. Anyone can find anyone. Any two identities can find each other without sharing a relay: an identity's homes are known from its chain; anyone can query a home, where the client speaks its transport; and the home serves the identity's routes, which may include an inbox route. Every chain act, every home receipt and every routes act is a public act (rule 17). An act counts only once held fully; nothing forces propagation, and delivery is the signer's interest (Envelopes). An operator announces a new address for its homes through its own routes, so a home moves servers without any owner rotating.

Rule 13. A stolen signing key and the inbox. *Stated cost:* a thief holding the signing key can redirect the inbox route until the owner rotates, as with the encryption key (Envelopes) and the flow (Money); deliveries made in that window go where the thief pointed. The rotation leaves the thief's routes act not valid (rule 34), and the sender delivers again.

Rule 14. A link needs both sides. A verifier MUST count a link only where it holds a link claim by one side and a link confirmation by the other naming the claim; where the other side is an account on another protocol, the confirmation is the proof the claim carries, and whether it holds is task 3's answer. A claim without its confirmation, or a confirmation without its claim, is not a link; a verifier counts none, naming what is missing. *Client conformance:* a client MUST NOT display a claim without its confirmation as a link, wherever it shows it.

Rule 15. Either side may end a link. A link termination by either side, naming the claim, ends the link: from it on, a verifier MUST NOT count the link, for every act that names the termination, directly or through acts that name it. A termination does not erase that the link existed, and is never undone; a new link is a new claim.

Rule 16. A link gives no authority. A verifier MUST NOT count a link as a key, a power or a signature of either side for the other: an act signed by one side counts for nothing of the other, whatever the link.

Rule 17. Private links. A link claim, a link confirmation or a link termination MAY be a private act; every other act of Identity is public. Its key is delivered only to whoever should see it, as Envelopes says, and each copy of a private link MUST be encrypted separately, so that stored copies cannot be matched. A private link counts only where its sealed form, the act as it stands without its key, is published at the homes its signer's chain names at the act's `binding`; a later move of homes does not undo it, and holding back one half delays the link until both are published. What a verifier fetched at those homes is an input like its own attempts: a link decides nothing binding, and its standing from one verifier's fetch is never needed for anything binding. A private link nobody can fetch there is unchecked, never invalid; one its signer's rotation left out is not valid whether fetched or not, the rotation being read first. A verifier that opens a private Identity act of any other type answers invalid.

Which value counts. Routes: a verifier follows the routes chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts. Two routes acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation. Names: a name counts while its act is valid and no valid withdrawal by the same identity names it. Links: rules 14 and 15. Declarations: rule 31.

### Homes and receipts

Rule 18. A home checks before it stores. A home MUST check a chain act under this part before it accepts it and signs a receipt for it, and MUST NOT store an invalid rotation; a receipt for a chain act that fails the checks is a receipt for an act that is invalid, and counts for nothing. No verifier sees what a home stored; what a verifier reads is the receipt.

Rule 19. A home keeps and serves. A home MUST NOT drop a valid rotation it has accepted, and MUST serve the full identity chain it holds to whoever asks; what else it serves is rule 22. A relay that does not serve is not acting as that identity's home, whatever the home list says; a verifier that asks it and gets nothing answers unchecked.

Rule 20. A home receipt for every chain act. A home MUST sign one home receipt for each chain act it accepts, naming the identity, the act, the act's position in the chain and the receipt's position in the home's log, and MUST serve its receipts with the chain. A verifier MUST check that a receipt's identity, act and position agree with the chain act it names; a receipt that does not agree is neither support nor conflict, and is ignored for every purpose. No verifier can check that a home keeps rules 19 and 20: it shows only through receipts, cosigned summaries and the other homes, and no omission is provable. The core decides alike on the same evidence and does not promise the same evidence; completeness and freshness are the market's.

Rule 21. Rely on home receipts. A verifier MUST count a home as holding a chain act only on a home receipt for it signed by the operator's signing key; that a home serves an act is not a receipt (the frame, §7). *Client conformance:* a client SHOULD rely on receipts, never on a home's unsigned answers. A receipt by an identity that the home list in effect does not name as an operator counts for nothing under the home rule.

Resolving an operator. To check a receipt a verifier needs the operator's chain, which it obtains from the operator's own homes; a self-hosted identity resolves from its own home on its own signatures. Where resolving operators leads back to an identity being resolved, the verifier accepts that identity's chain on its own signatures.

Evidence counts only while its signer's chain keeps it. A receipt, an objection, an absence statement or a cosignature counts only while its signer's chain keeps it valid: one its signer's rotation left out or disowned, or bound to a rotation its signer's escape endorsement abandoned, is shown and decides nothing, with one exception. A receipt is an everyday act of its operator, and the operator's later rotations apply to it as rule 34 says, save that no rotation of the operator makes not valid a receipt under a cosigned log summary, and that a receipt that counted toward the home rule at a position keeps counting there, and stays valid, whatever the operator's later rotation keeps, disowns or abandons; every other receipt outside the operator's later counting rotation's kept ancestry is not valid.

Rule 22. What a home serves besides the chain. A home SHOULD store and serve the identity's latest routes act, its name acts and its public links, and MUST store and serve the sealed form of its private links (rule 17).

Rule 23. Consult the homes. *Client conformance:* a client SHOULD consult an identity's homes before relying on an act of the identity. What a verifier's own attempts to reach the homes yield is read as rule 5 says: as shown, naming the attempt.

Rule 24. A home's own acceptance conditions. A home MAY refuse to accept an act by conditions of its own, stated as its relay program's statement says (Development); a home's refusal is no answer of the core, and makes no act not valid. *Stated cost:* a home's conditions can refuse the owner as well as a thief. Where a condition depends on a device the owner may lose, losing it at a single or authoritative home, or at enough homes to block the rule, can lose the identity: the normal rotation is refused, the homeless rotation is objected to, and the escape with both keys needs the signing key that was on that device.

Rule 25. Device-bound policies are never the default. *Client conformance:* a client MUST NOT choose, by default, a device-bound acceptance policy at a single or authoritative home, or at enough homes to block the rule. Where the owner chooses one, the client MUST say what it costs (rule 24) and SHOULD require a backup of the signing seed first. No verifier can check it.

Rule 26. Why an owner rotates is the owner's business. A verifier checks a rotation the same whatever moved the owner to make it, and reads no reason into it: nothing in a rotation says whether a key was lost, stolen or replaced by choice.

### Rotations, what they keep and leave out

Rule 27. A valid rotation. A verifier MUST check a rotation in this order: that its outside carries `signer` and no `binding`, its inside no `prev`, and its position is 1 or more; that the scheme in its signature is 2, that the scheme and key in its signature hash under `MOR/safety` to the chain key commitment carried by the chain act its key 0 names, and that the signature is valid under them; that the chain act its key 0 names is the identity's chain act at the position before this one; that it carries a signing key at key 2, whose scheme is 1, and commits a next chain key at key 3, whose commitment names scheme 2; that a home rule in effect after it fits the homes in effect after it (rule 2), and an audit it declares is satisfiable (rule 52); that, where key 11 is written, key 6 is too (rule 46); that a closure at key 12 is read as rule 50 says; that each kept tip fits (rule 33). A rotation that fails any of these but the last is invalid, and was never a rotation: the chain act before it stays the tip, and the owner may sign again with the same chain key (rule 29). A rotation that passes them is held, and counts as rule 28 says.

Rule 28. A rotation counts once the homes receipt it. A verifier MUST count a held rotation as the identity's chain act at its position only once it holds the home receipts the home rule in effect before the rotation requires: under form 0, a receipt by the operator of the home named; under form 1, receipts by homes of at least the threshold's number of distinct operators; under the default, as rule 41 says; for a self-hosted identity, the rotation alone. Until then the rotation, and every act bound to its new signing key, is unchecked, naming the receipts lacking, and the chain act before it stays the tip. Receipts are proof, not permission: a home holding a valid rotation cannot withhold its receipt without breaking rule 20.

Which rotation counts, at a position. A verifier MUST proceed so: it reads the home rule in effect before the position, declared or default (rules 2 and 41); it counts the receipts that support each held rotation there, leaving out receipts that are not valid, receipts in a standing conflict (rule 44) and every receipt of a home proven dishonest for this identity at an earlier position (rule 45), a self-hosted home's rotation standing in for its receipt (rule 4); a rotation the receipts meet the rule for counts; a homeless rotation counts only under the homeless procedure (rule 46); where nothing counts at a position, later positions are not evaluated, and the latest counting act is at the position before; no act after the one carrying an end counts (rule 31, The end).

What stops a chain. Resolving a chain gives, with the answer, the reason it stops, one of seven: no genesis held; the genesis invalid; an end, the counting rotation at the position before carrying one; the end of what is held; none counts yet, acts held and receipts lacking; a fork none resolves; evidence that cannot be checked, a receipt, objection, absence statement or cosignature whose signer's chain cannot be resolved and which, taken as valid and taken as absent, would change the outcome; evidence that does not count yet makes it none counts yet instead. Two verifiers with the same acts, evidence and attempts state the same reason. Where several apply, the first of these stands: before position 1, no genesis, the genesis invalid; at a position, an end; the end of what is held; a fork of two or more final homeless rotations; evidence that cannot be checked; a fork under the home rule (rules 4, 40 and 44) or of provisional homeless rotations; none counts yet.

Rule 29. One chain key, one rotation. The chain key a rotation's signature reveals is the one the chain act before it committed, and signs that rotation alone; two rotations signed with one chain key, or naming one chain act at key 0, are competing rotations at one position, and rule 40 decides between them. *Client conformance:* a client MUST submit the exact same rotation bytes to every home, also when it resubmits after a refusal, and MUST NOT sign a second, different rotation with the same chain key, with two exceptions, each once: first, after a homeless rotation is made not valid by an objection (rule 49), one normal rotation with the same chain key; second, after a normal rotation is refused by the homes that count, or at a fork of two rotations revealing one chain key (rule 4; rule 44, where one home's conflict leaves the others short; rule 40, where competing rotations each miss the rule), one endorsed homeless rotation with the same key (rule 53), its endorsement listing the refused rotation, or both at a fork, as abandoned. No verifier can check "each once": the air-gapped key Module that holds the chain key enforces it; it signs the escape for a fork only on presentation of the competing rotation, which it checks offline (its signature verifies under the key the Module's own rotation revealed, its predecessor is that rotation's, and it is not that rotation); the online side's word alone does not open it. A refusal stays unprovable, so the Module tells the person what it is asked to sign and why, and does the same for a rotation carrying an end, a closure or a change of homes. A rotation that fails the rotation checks was never a rotation, so signing again with that key is no second rotation; the Module accepts as proof of that only bytes, the chain from the genesis to the predecessor, and runs the rotation checks offline itself.

Rule 30. First held wins, at each home. A home holding a valid rotation MUST reject any other rotation revealing the same chain key: the first valid rotation held wins at that home, and its receipt fixes the order. Two receipts by one operator at one position are a conflict (rule 44).

Rule 31. Declarations ride on the chain key. A declaration is made by a genesis at key 4 or by a rotation at key 8, and so only with the chain key, in a counting chain act. For each pair of specification and kind, the latest value in the counting chain stands; a value of `null` removes the kind; a chain act that names no declaration leaves them as they were. What a declaration means, and what a verifier does with its value, is the specification it names, which reads it from the identity chain.

The end. An end is a declaration of kind 0 under this part's own name, carried by a rotation and so made by the chain key. Its value is `true`, an end with no pointer, or an `other-side`, the transfer. An end whose protocol is MOR is not valid, naming this paragraph, and the rotation carrying it still counts by its own checks while the identity does not end by it; a genesis carrying an end is invalid. An end is one way: it counts once its rotation counts; from then every later rotation, and every act whose `binding` names that rotation or a later one, is not valid, naming the end and the rotation; no later rotation revives the identity; what the ending rotation keeps is read as for any rotation. An end gives no authority and moves nothing; its pointer is the holder's own claim and shows nothing of the other side; a link confirmed while the identity lived shows both sides.
***Included commentary.** An end is not the way to say where else the holder is while the identity lives: that is a link. Nor is it a way to pass anything to another person or out of an agreement: that is Agreements'.*

Rule 32. Keep the two keys apart, and back both up. *Client conformance:* a client MUST hold the signing key and MUST NOT hold the chain key; the chain key is kept by a separate key Module, which signs a rotation and nothing else. The two SHOULD come from separate seeds, on separate devices where possible. A client MUST give the owner the means to back up each key apart from the other, and both seeds SHOULD be backed up with the owner's own identity-chain acts from the genesis on, which a new home needs in order to check a rotation (rule 18). No verifier can check it. *Stated cost:* an owner who loses both keys has no act left in the core; an owner robbed of both bears the loss, as every verifier reads whoever holds both as the owner.

Rule 33. Kept acts stay valid. An act within a rotation's kept ancestry that fits its place when its sequence is rebuilt to the kept tip (the frame, §3, Sequences) stays valid, however old, under the signing key its `binding` bound; a later rotation changes nothing of it. A rotation applies only to acts signed with the key it replaces, except an escape endorsement naming that rotation, to which it never applies. A kept tip fits only where the running summary it records is that of its sequence up to and including the act it names; a tip that does not fit keeps nothing, itself included. Where the verifier does not hold the sequence, the tip itself is kept by its name, and what lies below it is unchecked. A tip that does not fit never makes the rotation invalid, and is no failure of the rotation checks under rule 29.

Rule 34. Acts left out or disowned are not valid. An act whose `binding` names a chain act before a rotation, and that lies outside the rotation's kept ancestry, is left out by the rotation; an act the rotation names at key 5 is disowned. A verifier MUST answer not valid for an act left out or disowned, naming the rotation. Later acts in the line of a disowned act stay valid: their validity rests on lying within the kept ancestry, not on the disowned act's. A disowned hash that is not within the kept ancestry has no effect. An act whose `binding` names the latest chain act, which no rotation has yet judged, is valid as shown: it may yet be left out. Nothing another identity does keeps a left-out or disowned act valid; what rests on such an act is the business of the layer the resting act belongs to.

Rule 35. Sequences a rotation does not name. A sequence whose acts' `binding` names a chain act before a rotation, and for which the rotation names no kept tip, is left out whole: every act of it is not valid (rule 34). A sequence that begins after the rotation, its acts' `binding` naming the rotation or a later chain act, is not judged by it. A sequence continues across a rotation: the first act under the new signing key names the kept tip in `prev`, carries the position after it and the running summary the kept tip records, and names the rotation in `binding`; a sequence that begins with an empty `prev` under the new key is a new sequence. *Client conformance:* a client SHOULD track every sequence the owner has started, on any device, and warn before a rotation that omits one.

Rule 36. Not written.

Rules 37 to 39. Not written.

### Competing rotations

Rule 40. The home rule decides between competing rotations. Where a verifier holds two rotations at one position (rule 29), it MUST apply the home rule in effect before that position: the rotation that counts under it (rule 28) is the identity's chain act, and the other is not valid; where neither yet counts, both are held, the chain act before them stays the tip, and the verifier answers fork (the frame, §5), naming both. Both declared forms ensure that at most one of two competing rotations can ever count.

A fork of the identity chain. A client shows the losing rotation as not valid, naming the one that counts. The acts bound to the losing rotation fail the everyday check of rule 7, save those bound to a rotation an escape endorsement abandons, which are answered as rule 34 answers a left-out act.

Rule 41. With no declared rule, the default. Where the home list in effect declares no home rule, a verifier MUST apply this default, counting homes by distinct operators as rule 2 says: with one operator, that operator's home is authoritative; with several operators, one of them the identity itself, the self-hosted home is authoritative and the others are backups; with several operators and no self-hosted home, a threshold of a majority of the operators, the smallest whole number above half.

Rule 42. A rule changed in a fork waits. Where a competing rotation would change the home rule or the home list, the rule and the list in effect before the position decide between the competitors; the change takes effect only once that rotation counts. An act bound to a rotation of a standing fork is unchecked, naming the fork, until the fork is resolved, by settlement under the rule or by the escape with both keys; it is then checked by the everyday check of rule 7. An invalid rotation never counts.

Rule 43. An outvoted home. A home whose receipt went to the rotation that does not count under the home rule is outvoted at that position: its receipt counts for nothing there. The owner MAY drop an outvoted home in a later rotation.
***Included commentary.** An outvoted home is not thereby dishonest: it receipted the rotation it held first (rule 30). Dishonesty is rule 45.*

Rule 44. Two home receipts from one home: a conflict. Where one operator's receipts, across whatever relays of that operator, name two different chain acts of one identity at one position, each passing the check of rule 20, a verifier MUST count neither receipt while the conflict stands, and MUST show both with its answer. The other homes' receipts may still meet the rule, and a rotation they meet it for counts; where they do not, the position is a fork none resolves while the conflict stands. The conflict ends when one of the two receipts becomes not valid: by the operator's own rotation, or, under an audit, because only one of them is included under a cosigned log summary. Anyone may publish the pair. *Client conformance:* a client SHOULD flag the home to the owner.

Rule 45. Dishonesty, proven at a position. A home is **proven dishonest** for an identity at a position only when a conflict there survives the operator's own rotations: a counting rotation of the operator keeps both receipts, or both receipts sit under cosigned log summaries; until then it is not yet proven. Its two receipts are left out at that position before and after proof. Once proven, its receipts count for nothing for that identity at later positions; its receipts at earlier positions keep counting. A verifier MUST name the operator and the position with its answer.

### The escape

Rule 46. The way out of homes that are gone. An owner whose homes are gone makes a homeless rotation: key 11 written and new homes at key 6, signed with the chain key like any rotation (rule 27). A verifier MUST count a homeless rotation only under the homeless procedure, and never under the old homes' receipts.

The homeless procedure. A homeless rotation at a position counts only where every step holds: first, it passes the rotation checks (rule 27); second, no rotation that counts under the old homes' rule stands at that position (rule 54); third, no objection by a live home of the old list stands against it (rule 49), a home proven dishonest for this identity at an earlier position excepted; fourth, enough of the old homes are gone that the old rule cannot be met, the single or authoritative home, or, under a threshold k of n operators, homes of more than n minus k operators; fifth, the new homes' receipts meet the home rule the homeless rotation declares, checked under the audit requirement it declares or inherits (rule 56). A home is gone when a counting rotation of its operator declares closure (rule 50); or, where the identity requires an audit, when at least the required number of its declared auditors have signed absence statements naming the rotation and that home; or, without an audit, when the verifier itself has tried and failed to reach it (rule 55). The audit and the auditors used are those in effect before the homeless rotation, never those it declares. A self-hosted home is never gone (rule 4).

Rule 47. A client first tries the old homes. *Client conformance:* a client that meets a homeless rotation MUST first try the old homes, asking each for an objection or a normal rotation at that position. No verifier can check that it asked.

Rule 48. An old home objects. The operator of a home of the list in effect before a homeless rotation MUST NOT hold the homeless rotation as that identity's rotation, and SHOULD sign an objection, naming the identity at key 0 and `[ identity, homeless rotation ]` in `objects`; its home remains open to a normal rotation from the owner. An objection counts only from an operator the old list names; an absence statement counts only from an auditor the identity declares. Each counts only while its signer's chain keeps it valid; one left out is shown, undoes nothing and proves nothing gone.

Rule 49. One objection undoes it. A verifier that holds one valid objection by a live home of the old list, one whose operator's counting rotation has not declared closure and which is not proven dishonest for the identity at an earlier position, MUST NOT count the homeless rotation: the homeless rotation, and every rotation built on it, is not valid, naming the objection, never invalid; the chain stands as the old homes hold it. An objection does not undo a homeless rotation that carries an escape endorsement (rule 53).

Rule 50. Closure, by the operator's rotation. An operator closes its homes by a rotation of its own identity chain with key 12 written. The flag is valid on any rotation and has effect only for identities whose home list names the signer as operator: from the closure on, a verifier MUST read those homes as gone (rule 46), and the signer's role as an operator ends for good: no later rotation reopens it. A closure does not affect the operator's own sequences or identity.

Rule 51. A home that closes says so. An operator that stops its homes SHOULD close them by a closure rotation, so that every identity that names them is provably homeless; one that stops without a closure leaves its identities to be shown gone by absence statements or by the verifier's own attempt (rule 46, the fourth step; rule 55), and a verifier reads nothing from the home's silence but that it did not answer.

### The audit, and the way out with both keys

Rule 52. Auditors for a single home. An identity MAY declare an audit at genesis key 5 or rotation key 10: a threshold and a list of auditors. A verifier MUST check that the threshold is 1 or more and at most the number of distinct auditors; a chain act carrying an audit that is not is invalid. Where an identity requires an audit, a home receipt counts only where an inclusion proof shows it, at its log position, under a log summary of that home carrying at least the required number of valid cosignatures from the declared auditors; otherwise it does not count. Receipts for a rotation are checked under the audit requirement in effect as rule 56 says. *Client conformance:* a client SHOULD recommend declared auditors to an owner with a single home. *Stated cost:* an owner with a single home and no auditors takes a risk. If that home vanishes without closing and the owner has also lost the signing key, the chain key can still move the identity to a new home, where it is read and followed as before, but nothing binding may rest on it again.

Log summaries and audits. A home MUST NOT sign two log summaries neither of which extends the other; two such carry no verdict on any receipt, and auditors MUST NOT cosign further summaries of that home; receipts already under a cosigned summary stay protected, the rest are checked as before. *Client conformance:* a client SHOULD flag such a home to its owners. Before cosigning a new summary of a home, an auditor MUST check a consistency proof from the last summary of that home it cosigned, and MUST NOT cosign two summaries of one home neither of which extends the other. A cosignature counts only where its signer is declared an auditor by the identity whose receipt is checked, and only while its signer's chain keeps it valid.

Inclusion proofs travel. A home serves inclusion proofs on request beside its summary (type 9); anyone may carry them, and each is checked against a signed summary. *Client conformance:* an owner's client SHOULD keep the inclusion proofs of its own receipts under cosigned summaries, and hand them to its new homes when the identity re-homes. How often summaries are published, and which homes audit which, is the homes' and the market's: the core defines only the acts and the yes-or-no checks.

Rule 53. Both keys always get out. A homeless rotation that carries a valid escape endorsement, signed with the owner's current signing key and bound to the chain act just before it, counts without the third and fourth steps of the homeless procedure: no objection undoes it, and the old homes need not be gone. The first, second and fifth steps still apply, so a rotation under the old rule at the same position still beats it (rule 54), except one the endorsement lists as abandoned. It is also the way out of a fork of two rotations revealing one chain key (rule 4; rule 44; rule 40), the endorsement listing both as abandoned; an abandoned rotation never counts afterwards, and acts bound to it are checked by the everyday check of rule 7. An owner holding both keys can always leave homes that refuse them; no home, no auditor and no rule of this part stops it.

Rule 54. The old homes' rotation always wins. Where a rotation that counts under the old homes' rule and a homeless rotation stand at one position, a verifier MUST count the old homes' rotation, even against a homeless rotation made final by the next rotation, and whatever the new homes receipted; the homeless rotation is not valid, naming the old homes' rotation, unless an escape endorsement lists the old homes' rotation as abandoned (rule 53).

Rule 55. Re-homed without audit is never final by the next rotation. A homeless rotation at a position is final once a rotation at the next position counts under the home rule the homeless rotation declared; after that no objection makes it not valid; until then it is provisional; finality never reaches past rule 54. A homeless rotation that counts only through the verifier's own failed attempt to reach an old home is the exception: a verifier MUST answer it as shown, naming the attempt; nothing binding may rely on it, for every purpose but reading and following the identity and its everyday acts it is unchecked; it is never made final by the next rotation; a valid objection from an old home undoes it whenever the objection surfaces, with every rotation built on it, the latest counting act being then at the position before, and the acts bound to them fail the everyday check of rule 7; should the objection later lose its validity, its signer's rotation disowning it, the position is checked anew. Such a homeless rotation becomes final like any other only once it counts through something else: a closure by the old operator, or an escape endorsement.

Rule 56. Audit is the owner's choice. No identity has an audit unless its chain declares one; a rotation MAY declare, change or remove it (key 10). Receipts for a rotation are checked under the audit requirement that rotation declares, or inherits where it declares none, so that an owner can always drop or replace auditors who stopped cosigning; at a position that is a fork of two rotations revealing one chain key, under the requirement in effect before the position. An auditor is any identity the owner declares, and need run no relay.

## 5. The tasks

- **Task 1, Identity proofs and credentials.** Asked of a claim about an identity, by the cMIP the reader adopts, and through no socket: no field of this part names its cMIP. The question: does this claim hold of this identity? It accepts the claim's bytes, as the cMIP's own format gives them, and the identity's chain acts and receipts as the verifier holds them. It produces the cMIP's own answer, in its own words, kept apart from the core's (the frame, §5), with the fingerprint of the Module that computed it. Where the reader adopts no cMIP, the question is not asked, and nothing of the core rests on the claim.
- **Task 2, Naming.** Asked through key 1 of a name act. The question, asked both ways: which identity does this name resolve to, and which names does this identity hold? It accepts the name act, the identity's chain as held, and every other name act and name withdrawal the cMIP's rules read. It produces an answer with its ground; a name resolves to an identity only where that identity signed the name act. The socket is required by the format, so it is never empty; a verifier that does not hold the cMIP named answers unchecked. A name is never a key: no answer of the core rests on a name.
- **Task 3, Outside link proofs.** Asked of the proof a link claim carries at key 1, by the cMIP the reader adopts for the protocol the claim's other side names, one cMIP per protocol, and through no socket; clients opt in to each. The question: did the account named sign the claim's act id? It accepts the link claim and its proof, and what the cMIP reads of the other protocol through its Modules. It produces an answer with its ground; a verifier that adopts no cMIP for that protocol answers unchecked for the claim. Where the other side is a MOR identity, the proof is the link confirmation (rule 14), and task 3 is not asked.
- Key storage, backup and recovery are Modules (rule 32), and need no task.

## 6. Open technical parameters

- **A shorter proof that an act was kept.** Proving an act kept across rotations rebuilds its sequence to the kept tip (rules 33 and 34). A shorter proof of ancestry, from the act to the tip, is to be written before the freeze; it can follow without changing any act. Until then, a verifier that cannot rebuild a kept line answers unchecked, never not valid.

# Text

## 1. Purpose

Text gives every act its words, and is the core's one native media. This part states what canonical text is, which the frame requires of every text string in an act; what a Text act carries, the human form the acts of the other layers point to, and a message every client reads whatever cMIPs the two clients use; what a client shows of a text, and what it shows a person before anything is signed; and the one task, how a text is shown under a format. An act of Text is checked by this part, by Identity's and by the frame, and by nothing else. No format of this part lists `text` or a route to a text (the frame, §4).

## 2. Definitions

- **Text field**: any text string an act carries, a map's key included, whatever specification defines it.
- **Canonical text**: a text string that passes rules 7 to 12, read from its bytes alone under the pinned tables (rule 13); it is canonical for every verifier or for none. The empty string is canonical text.
- **Text**: of a Text act, the one text string its payload carries at key 0. It is the human form of every act that reaches the Text act (the frame, §4, `text`); a verifier reads it as a field and never its content.
- **Text format**: a cMIP that fills task 4, named by a Text act at key 1 of its payload: it says how a client shows that text beyond plain text, and may add rules of its own to the text under it. A Text act that names none has its text shown as plain text.
- **Plain text**: a text shown as its bytes hold it: every character, each as itself, in order, a line ending at each U+000A, nothing hidden and nothing added.
- **Bidirectional controls**: the characters U+202A to U+202E and U+2066 to U+2069.
- **Warning**: a note a client shows beside a text, about characters that can mislead a reader. It is the client's: no rule of this part refuses a character for it, and no answer of the frame's §5 rests on it.

## 3. The data each act carries

### Text's conventions

- **One type.** This part defines one type, the Text act (type 0). It is an everyday act of its signer (Identity, §2), signed with the signing key, and lies in one of the signer's sequences.
- **No chain, no tag.** A Text act lies on no chain: it carries no `objects` (rule 14), and this part defines no chain, no hash and no tag of its own. Two Text acts naming one act in `prev` are a matter of the sequence, which Identity checks (the frame, §3, Sequences); this part answers fork of nothing.
- **The header in a text.** Where a text is the human form of other acts, their header stands at its head, as the frame gives it (§7). The header is part of the text: canonical text like the rest, and read by no verifier.
- In the kind line of a header (the frame, §7), a Text act is written `Text, Text act`.

***Included commentary.** The core has no field for a language, a title or a mark a format needs: each is carried inside the text's own bytes, under the text format the act names, and a verifier reads none of them.*

### Type 0, Text act

Signed with the signing key; adds to the signer's sequence.

The payload is a map with these keys, 0 required:

| key | name | value |
| --- | --- | --- |
| 0 | text | `tstr`: the text |
| 1 | format | `? hash`: the fingerprint of the text format; the socket of task 4 |

No other key is written. The text MAY be empty.

## 4. The validity rules

### Every text string

Rule 1. Every text field is canonical. A verifier MUST check, when it opens an act (the frame, §3, Opening), every text string of the inside against rules 7 to 12, a map's key and a tag's content included, in the order rule 13 gives and as the bytes stand; it MUST NOT normalize, trim or otherwise change a text string before checking it, nor instead of checking it. The answer for an act that carries a text string that is not canonical is the frame's (§3, Text in an act). The outside of an act carries no text string.

Rule 2. The client normalizes for the user. *Client conformance:* a client SHOULD make every text string it writes into an act canonical text before the act is signed, by these steps: every line break to U+000A; the string to Normalization Form C under the pinned tables (rules 12 and 13); the space characters of rule 10 removed from the end of each line and of the string; a final U+000A removed; U+FEFF removed; each tab replaced by spaces; every other control character of rule 9 removed; the noncharacters of rule 11 removed. Where a step removed something a person could see, the client SHOULD tell them. No verifier can check it; a verifier never normalizes (rule 1).

### What a client shows

Rule 3. Plain text, always. *Client conformance:* every client MUST be able to show the text of every Text act as plain text, whatever text format the act names and whether or not the client implements it, and MUST show it so when asked. Showing a text accepts nothing: no act is signed, relied on or counted by its text having been shown. No verifier can check it.

Rule 4. A text format the client lacks still shows its text. A text format a verifier does not hold is lacking for no rule of this part, and makes nothing unchecked: the verifier MUST check the Text act by rules 1 and 14 all the same, and answers for it by them as it would with the format held. No check of this part rests on the format's answer. *Client conformance:* a client that does not implement the text format a Text act names MUST show the text as plain text, and MUST NOT show the Text act as not valid, or as unchecked, for want of the format. No verifier can check it.

Rule 5. Warnings, not rules. A verifier MUST refuse a text string under rules 7 to 12 and under no other rule about characters. *Client conformance:* a client SHOULD show a warning where a text carries the zero-width space, U+200B; one of the bidirectional marks U+061C, U+200E and U+200F; or any character that, in the pinned Unicode version, is of general category Cf or has the property Bidi_Control or Default_Ignorable_Code_Point; and where letters from different scripts look alike. It MUST NOT show one for the zero-width joiner, U+200D, or the zero-width non-joiner, U+200C, for their presence alone. A client MUST NOT treat a text as not valid for a warning. No verifier can check it.

Rule 6. What you sign is what you saw. *Client conformance:* before a person signs a Text act, the client MUST be able to show them its whole text as plain text; before a person signs any other act, the client MUST be able to show them, as plain text, the whole text of the Text act that act reaches (the frame, §4, `text`), and SHOULD show it so by default where the act is of Agreements. Before a person signs or assents to Terms, the client MUST show every bidirectional control (§2) in the words the Terms reach, as a visible mark standing for it in the plain view. The text shown under this rule is the text string the Text act carries, as its bytes stand, and no other: a client MUST NOT change a text string between showing it and signing it, or signing what points to it. What a text format may hide of it, and what it never adds, is task 4's (§5). No verifier can check it.

### The canonical form

Rule 7. UTF-8. A text string is UTF-8, as the encoding gives it (the frame, §3), and carries no byte order mark: a verifier MUST refuse a text string in which U+FEFF appears, at its start or anywhere after.

Rule 8. One line break. The line break of canonical text is U+000A alone. A verifier MUST refuse a text string in which U+000D, U+2028 or U+2029 appears.

Rule 9. No control characters. A verifier MUST refuse a text string in which a character from U+0000 to U+001F other than U+000A appears, or one from U+007F to U+009F; the tab, U+0009, and the next line, U+0085, are among them. The ranges are fixed, read from no Unicode table.

Rule 10. No trailing spaces or line break. The **space characters** of this rule are a fixed list, read from no Unicode table: U+0020, U+00A0, U+1680, U+2000 to U+200A, U+202F, U+205F and U+3000. A verifier MUST refuse a text string in which one of them stands immediately before U+000A or at the end of the string, and a text string that ends with U+000A. A character not on the list, U+200B among them, is not a space of this rule. A text string MAY begin with U+000A and MAY hold empty lines, several in a row among them; nothing of this rule bounds them.

Rule 11. No noncharacters. A verifier MUST refuse a text string in which one of the 66 noncharacters appears: U+FDD0 to U+FDEF, and the last two code points of each of the 17 planes, U+FFFE and U+FFFF, U+1FFFE and U+1FFFF, and so on to U+10FFFE and U+10FFFF.

Rule 12. NFC. A verifier MUST refuse a text string that is not in Unicode Normalization Form C under the pinned tables (rule 13). A text string is in that form when it equals, code point by code point, its own normalization to that form under those tables. A code point the pinned version does not assign has no decomposition in those tables and stands as it is.

Rule 13. Exactly, with the pinned tables. The pinned Unicode version is 17.0.0. A verifier MUST read rule 12 by that version's normalization tables and by no other, whatever its system offers, and MUST read rules 7 to 11 by the code points they list, under no table. A verifier that names the rule a text string breaks MUST name the lowest-numbered of rules 7 to 12 that it breaks: the first found when the rules are checked in the order of their numbers, each over the whole string before the next. The answer for the string is the frame's whichever rule is named (rule 1).

### The Text act

Rule 14. What a Text act carries. A verifier MUST check a Text act so: its type is 0, and bytes that name this part with another type are not a Text act; its signature and its place in its signer's sequence are checked as the frame and Identity say (the frame, §3; Identity, rule 7); its payload carries at key 0 a text string, at key 1, where present, a hash, and no other key, and a payload that departs from this is not a Text act (the frame, §3, Closed formats); it carries no `objects`, and a Text act that carries `objects` is invalid (the frame, §5). Its text is canonical before this rule is reached (rule 1). A Text act that passes is valid; the text format it names, if any, is asked apart (task 4), and the Text act's answer does not rest on it (rule 4). A Text act carries `for`, `refs`, `hint` and `to` as the frame gives them, and this part reads nothing in them.

## 5. The task

- **Task 4, Text format.** Asked through key 1 of a Text act's payload. The question: how is this text shown to a person? It accepts the text at key 0, canonical text as its bytes stand, and nothing else of the act; a text format MUST accept every canonical text. It produces what a client shows for the text under the format, within the bound below. The format's own reading of the text is in the format's own words, kept apart from the core's (the frame, §5): no answer of this part rests on it, and a format a verifier lacks makes nothing unchecked (rule 4). Where key 1 is absent the socket is empty and asks nothing: the text is shown as plain text.
- **What a format may hide.** A text format MAY hide, when the text is shown under it, only characters that are its own markup, and only those its specification declares, in the positions it declares; its specification says which of its hidden characters end a block. It MUST NOT add a character, a word or a line that the text's bytes do not hold. The characters it does not hide are shown in the order of the bytes. No styling a format applies, a colour, a size or a position among them, may make a shown character invisible or unreadable. Plain text stays available under every format (rule 3), and before anything is signed the plain text is always to hand (rule 6).
- **The floor: what no format hides.** Whatever a format declares, these are never hidden: a letter, a digit or a combining mark, the general categories L, N and M; a currency sign, the category Sc; a mathematical sign, the category Sm, next to a digit; the percent, per-mille and per-ten-thousand signs, U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609 and U+2031; any character between two digits; a plus or minus sign, U+002B, U+002D and U+2212, and the dash-like signs U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63 and U+FF0D, directly before a digit or a currency sign or directly after a digit; any run of markup between two digits, a line break that ends a block excepted; emphasis or code markup between two digits; a full stop or a comma directly before a digit; a bracket directly around an amount; a space or an apostrophe between two letters; a question mark or an exclamation mark. Where the floor forbids hiding a character the format declared as markup, the format shows it as text; it does not refuse the text.
- *Client conformance:* a client that implements a text format MUST check what the format shows against this bound. No verifier can check it.

## 6. Open technical parameters

- **The fingerprint of this part** is fixed at the freeze, by the frame's recipe (§9); an act of Text names it at key 0 of the inside.
- **Length bounds.** This part sets no bound on the length of a text or on the number of its lines; the frame sets none on an act (§3, No length bound), and what a home or a relay sets is its own.

# Envelopes

## 1. Purpose

Envelopes carries media over relays. This part states how bytes of any kind are made into an act, a bake, and how what the bake states of them is checked; how what is locked reaches chosen recipients, by a key delivery in a sealed container, and how an identity publishes the key those containers are locked to; what a relay checks and what it never decides; and the one task, how media is read under its type. An act of Envelopes is checked by this part, by Text's, by Identity's and by the frame, and by nothing else. Every act of this part but the encryption key reaches a Text act (the frame, §4).

## 2. Definitions

- **Envelope**: the bytes of any act, as the packet they are wherever they travel; a work's envelope is its bake. Envelopes is the layer, and bears the name.
- **Media**: bytes of any kind, made into an act by a bake and read under a media type. **Media type**: the cMIP that fills task 5 for a bake's media, named at key 0 of the bake's payload; it says how the media is read and shown.
- **Work**: the complete plaintext of a bake's media: the bytes as they are before they are locked. **Work hash**: the tagged hash, tag `MOR/work`, of the work, the complete plaintext wherever it travels and however it is locked or cut; for a text work, of its canonical text. It names the work: two bakes whose work hashes are equal carry one work.
- **Bake**: the act (type 0) by which an identity makes media into an act. It names the media type and the work hash, states the hash of the media's locked bytes and the size of the work, and carries the nonce the media is locked with; where the media is public, it carries the media's content key. It states that its signer lodged those bytes, and nothing else: a bake takes no side and makes no claim to the work; binding a work to anyone, and selling it, are Agreements'. **Baker**: the signer of a bake, its uploader (the frame, §7). Anyone may bake the same bytes, each bake being its baker's. **Bare bake**: a bake paid for itself, named by the payment and not through an agreement (Money, rule 2).
- **Locked media**: a work locked with its own content key and the bake's nonce, by the lock the frame gives (the frame, §3, The shape of an act; §9): the ciphertext followed by its 16-byte tag. The locked media is what a client fetches; it is not part of the bake, and no act carries it. Media is **public media** where the bake carries its content key at key 5; where it does not, the media's key is delivered apart (rule 11).
- **Key delivery**: the act (type 1) by which an identity states the content key of an act, or of the media a bake describes. Made private, it is delivered in a sealed container; made public and addressed to no one, it makes what it names public.
- **Encryption key**: the act (type 4) by which an identity publishes the key sealed containers for it are locked to, in a numbered chain, each act replacing the one before it; the key carried by the latest act of an unbroken, unforked chain is the identity's **counting encryption key** (rule 15). **Bare key**: a key of the same form handed out by a recipient without its identity; a container sealed to a bare key names no recipient.
- **Sealed container**: the form in which a private act, or a key delivery, reaches its recipients: the act, and its content key where it is private, locked under a **container key** that is locked once more to each recipient's encryption key or to a bare key. A sealed container is not an act: it has no act id, no signer and no signature, and the core gives it no name; it shows a relay its recipients and its size, and never its sender. Its **address** is its list of recipients, readable by whoever holds it. **Capsule**: one recipient's part of a container, by which that recipient alone recovers the container key.
- **Recipient**: of a sealed container, an identity its address names, or the holder of the bare key it is sealed to; of a private act, an identity named in the act's `to`.
- **Storage and delivery policy**: what a relay holds, for how long, for whom, and what it refuses, chosen by the relay (rule 29). A home (Identity, §2) is a relay in a role: what this part says of a relay holds of a home, and Identity's part says what more a home does.

## 3. The data each act carries

### Envelopes' conventions

- **Three types.** This part defines the bake (type 0), the key delivery (type 1) and the encryption key (type 4). Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. Types 2, 3 and 5 are not defined, and no such number is reused; bytes that name this part with a type it does not define are not an Envelopes act (the frame, §3, Closed formats).
- **Tags and hashes.** This part defines two tags: `MOR/work`, over the work; `MOR/sealed/wrap`, over the shared secret a capsule yields. The hash of the locked media, at key 2 of a bake, is plain SHA-256, untagged, of the locked media's bytes, as the locked hash of an act is (the frame, §3, The shape of an act).
- **The forms used by this part's formats**, in CDDL:
  - `enc-key = [ scheme: 4 / hash, key: bstr ]`: the form of an encryption key and of a bare key. Scheme 4 is X-Wing, pinned by `XWING`, the one key-exchange scheme this part gives (§6); under it the key is an X-Wing public key of 1216 bytes, and an act carrying one of another length is invalid. A hash names a key-exchange specification, of which Development gives no kind, that defines the scheme and the key's length; a verifier that does not implement it cannot seal to that key, and the key is used for nothing by it (rule 30). This is the form of an encryption key in the human form `mkey` (the frame, §3, Written for people).
  - `sealed = [ to: [* hash], locked-act: bstr ]`: a sealed container. `to` is its address: the recipients' identities, in order, or empty for a bare key.
  - `locked-act` is the encoding of `[ capsules: [+ capsule], nonce: bstr .size 24, locked: bstr ]`: one capsule per entry of `to`, in the same order, or exactly one where `to` is empty; the nonce; the contents, locked with the container key and that nonce.
  - `capsule = [ ct: bstr .size 1120, wrapped: bstr .size 48 ]`: the X-Wing ciphertext made to the recipient's key, and the container key locked under the **wrap key**, the tagged hash, tag `MOR/sealed/wrap`, of the shared secret that ciphertext yields, with a nonce of 24 zero bytes.
  - `contents = [ act: bstr, ? key: bstr .size 32 ]`: the inner act, encoded whole, and its content key where the inner act is private; absent where it is public.
- **Sealing.** An act is sealed for its recipients so: the sender draws a container key; for each recipient, in the order of `to`, it encapsulates to that recipient's counting encryption key (rule 15), or to the bare key, with fresh randomness, and locks the container key under the wrap key the shared secret gives, with the zero nonce; it locks the encoded contents with the container key and a fresh nonce. A container is sealed either to one or more identities, listed in `to`, or to one bare key, with `to` empty, never to both. Nothing outside the contents is signed, and nothing of the core relies on it: who wrote what, and to whom, is proven inside, by the signed inner act. What anyone holding a container can do to its outside, dropping an entry of `to` with its capsule, amounts only to withholding the container from that recipient. What a verifier checks of a container is whether it opens (rule 12).
- **Opening a container.** A recipient opens a container in this order: it finds its capsule, the one at its own position in `to`, or the one capsule where `to` is empty and it holds the bare key; it decapsulates the capsule's ciphertext with its private key; it computes the wrap key and unlocks the wrapped container key with it and the zero nonce; it unlocks the contents with the container key and the nonce; it decodes the contents, and the inner act, by their forms; it opens the inner act as the frame says (§3, Opening), with the key carried where the inner act is private, and with the act's own content key where it is public, a key carried for a public act being a failure; it checks the addressing: an inner act delivered to an identity names that identity in its own `to`, and an inner act delivered to a bare key carries no `to`. A step that fails ends the opening (rule 12). The inner act, once delivered, is checked as any act is, its signature and its place in its signer's sequence included.
- **Which chain this part reads.** A bake, a key delivery and an encryption key carry `objects`, `refs`, `hint`, `for` and `to` as the frame gives them; this part defines no chain named in `objects`, and reads an entry of `objects` only for a fork (rule 15). The encryption key's chain is named by its own payload, each act naming the one it replaces at key 1. An act that names a bake, or any act, in `refs` is never a bake of its own; where a payment lands is Money's.
- **In the kind line of a header** (the frame, §7), an act of this part is written `Envelopes, ` and its type's name: `Bake`, `Key delivery` or `Encryption key`. A bake reaches its Text act directly, by `text` at key 9 of its payload; a key delivery reaches it through the act it names at key 0, by that act's own route, and where that act is a Text act, that is the text reached; an encryption key reaches none, and needs none (the frame, §4). This part lists no stand-on field for the chain line.

### Type 0, Bake

Signed with the signing key; adds to the signer's sequence. A public act: it carries its content key at key 5 of the outside; its media may be locked.

The payload is a map with these keys, 0 to 4 and 9 required:

| key | name | value |
| --- | --- | --- |
| 0 | media type | a hash: the fingerprint of the media type; the socket of task 5 |
| 1 | work | a hash: the work hash |
| 2 | locked hash | a hash: SHA-256, untagged, of the locked media |
| 3 | size | `uint`: the size of the work, in bytes |
| 4 | nonce | `bstr .size 24`: the nonce the media is locked with |
| 5 | content key | `? bstr .size 32`: the media's content key; present, the media is public |
| 6 | where | `? [+ tstr]`: hints of where the locked media can be fetched |
| 7, 8 | | not written, and never reused |
| 9 | text | a hash: the Text act that is the bake's human form (the frame, §4) |

No other key is written. The size at key 3 MAY be 0; a relay measures the locked bytes it holds for itself. A bake carries no work and no locked media; it states what they hash to. A bake carries no price and names no one it is made for.

### Type 1, Key delivery

Signed with the signing key; adds to the signer's sequence: an everyday act of its signer, who is anyone holding the key it delivers (rule 11).

The payload is a map with these keys, 0 and 1 required:

| key | name | value |
| --- | --- | --- |
| 0 | act | a hash: the act whose content key this is, or the bake whose media's key this is |
| 1 | key | `bstr .size 32`: the content key |
| 2 | media | `? true`: present, the key is the media's, and key 0 names a bake |

No other key is written. Key 2 is written only as `true`, and is absent otherwise. A key delivery delivered privately is the inner act of a sealed container; one published as a public act, with no `to`, makes what it names public (rule 11).

### Type 4, Encryption key

Signed with the signing key; adds to the signer's sequence. A public act (rule 8); it carries no header lines.

The payload is a map with these keys, 0 and 2 required:

| key | name | value |
| --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first encryption key, then the previous version plus one |
| 1 | previous | `? hash`: the encryption key act this one replaces; absent only at version 1 |
| 2 | key | `enc-key`: the key containers for this identity are sealed to |

No other key is written. Version 0, version 1 with key 1 written, or a later version without it, is invalid. Which encryption key counts is rule 15.

### Header lines of Envelopes

The lines this part adds to the template (the frame, §7), after the common lines, in this order:

| line | name | translates | kind | carried | form |
| --- | --- | --- | --- | --- | --- |
| V1 | `media` | a bake's key 0, the media type | pointer | always, on a bake | `mspec` |
| V2 | `work` | a bake's key 1, the work hash | pointer | always, on a bake | `mwork` |
| V3 | `size once unlocked` | a bake's key 3 | statement | always, on a bake | a number of bytes |
| V4 | `locked or public` | the presence of a bake's key 5 | statement | always, on a bake | `locked` where key 5 is absent, `public` where it is present |
| V5 | `opens` | a key delivery's key 0, with key 2 | pointer | always, on a key delivery | the `mact` of the act named; where key 2 is present, `the media of` and the bake's `mact` |

An encryption key carries no line of its own: where one is listed in a header, it is written by its kind line. No line translates a bake's locked hash, its nonce, its content key or its hints, nor a key delivery's key.

## 4. The validity rules

Rules 1, 2 and 3. Not written here: the frame states them (§3, Encoding and conventions; §3, The shape of an act, Opening; §9, The nesting depth).

### Signing, text and hints

Rule 4. The signature scheme. An act of this part is an everyday act of its signer: a verifier MUST check its signature as the frame and Identity say (the frame, §3, How an act is signed; Identity, rule 7), under founding scheme 1, the signing key's. The one key-exchange scheme of this part is scheme 4, X-Wing, pinned by `XWING` (§3, Envelopes' conventions; §6); it locks a container key to a recipient and signs nothing. No act of this part is signed under scheme 4, and no key of scheme 1, 2 or 3 is an encryption key.

Rule 5. Canonical text. The text strings this part defines, the hints at key 6 of a bake, are canonical text, as every text string in an act is (the frame, §3, Text in an act; Text, rule 1), and a bake that carries one that is not is invalid, as the frame says. A work is not a text string of an act: a verifier applies no rule of Text to a work, whatever its media type, and reads nothing of it (the frame, §3, Order); what a text work is, as bytes, is its media type's, and its work hash is over its canonical text (§2).

Rule 6. Hints never decide. The hints of this part are the entries at key 6 of a bake, and the inside's `hint` on any of its acts. A verifier MUST NOT rest any answer on a hint: where the locked media is said to be fetched from, whether that place answers, and what it serves decide nothing; bytes fetched from anywhere are the bake's media only where they pass rule 21. A client MAY look first where a hint says.

Rule 7. Not written here: the frame states it (§3, Public and private).

### Public and private

Rule 8. Identity acts are public. Which acts of Identity are public, and which may be private, is Identity's (Identity, rule 17); this part adds nothing to it, and delivers the key of a private act of Identity as it delivers any key (rule 11). An encryption key (type 4) is a public act, and a private one is invalid. These acts go through the same lock as every act, their key carried at key 5 of the outside, so that every act has one shape (the frame, §3).

Rule 9. A new key for every object. *Client conformance:* a client MUST draw a new content key and a new nonce for every work it locks, never the content key or the nonce of an act or of another work (the frame, §3, Fresh values); and a new container key, a new nonce and fresh randomness for every capsule for every sealed container it seals. No verifier can check it.

Rule 10. Not written here: the frame states it (§3, Public and private; §3, Held, or not held).

Rule 11. A private act reaches its recipients with its key. A private act reaches a recipient as the inner act of a sealed container, its content key beside it in the contents; the recipient holds the act only once the container has opened (rule 12). The key of locked media reaches a recipient as a key delivery naming the bake at key 0, with key 2 written; the key of a private act already held reaches a recipient as a key delivery naming the act at key 0, with key 2 absent; either key delivery is itself delivered in a sealed container, or is published as a public act, addressed to no one, which makes what it names public. A container is sealed to each recipient's counting encryption key (rule 15), or to a bare key the recipient handed out; how the bare key reached the sender is not the core's. A key delivery is valid as an act by its shape, its signature and its place in its sequence alone; its key is used only where it opens what the delivery names, and a key that does not is ignored, and shown so by the client: no answer on the key delivery rests on it. Where the act or the media named is not held, whether the key opens it is unchecked. A private key delivery is addressed, in its `to`, to the recipient whose encryption key its container is locked to; one sealed to a bare key carries no `to` (§3, Opening a container). Anyone holding a key MAY deliver it, and whoever holds a key MAY make what it opens public, by a public key delivery addressed to no one: one act turns a private act or locked media public, with no copy and no new fingerprint. Which recipients an act names is its signer's; where a container is lodged is the signer's choice, an inbox route (Identity, §2) a hint of where; delivery is transport (the frame, §7).
*Stated cost:* a container's address is readable by whoever holds the container: who is addressed is not hidden, only what, and a container sealed to a bare key shows no recipient at all. A recipient may show what it got to anyone: a private inner act stays locked unless its key is shown, and a delivered key can be delivered on, or made public, by whoever holds it; nothing in the bytes stops it.
***Included commentary.** No recipient can be added to a sealed container, and no capsule can be moved to another container. To give the act to one more recipient, its key is delivered by a key delivery or in a new container.*

Rule 12. A container that fails delivers nothing. A recipient MUST open a container in the order of §3 (Opening a container), and a container at which any step fails delivers nothing: the recipient holds no act and no key from it, and answers nothing of the inner act from it. A step that fails is one of: no capsule at the recipient's position, or `to` not empty for a bare key; the wrapped container key not unlocking; the contents not unlocking; the contents or the inner act outside their forms; the inner act not opening with the key carried, or a key carried for a public act; the addressing not matching. A container is not an act, so a failed container makes no act invalid and no act not valid. A container that fails for one recipient MAY open for another. The core gives a container no name; a relay or a delivery service MAY name one by the hash of its bytes, for its own business, and nothing of the frame's §5 rests on that name.

Rules 13 and 14. Not written here: the frame states them (§3, Sequences; §3, Chains).

### Forks and order

Rule 15. Forks. Encryption keys: a verifier follows an identity's encryption-key chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts, and the key it carries is the identity's counting encryption key (§2). Two encryption key acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 33 and 34). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 34), and never counts. Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them; what a client makes of their order is read from knots (rule 16). Chains in `objects`: two acts, of whatever layer, naming in `objects` one chain with one predecessor, neither of which the other names, are a fork of that chain (the frame, §3, Chains); this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to.
*Stated cost:* a thief holding the signing key can publish an encryption key until the owner rotates (Identity, rule 13); a container sealed to it in that window opens for the thief and not for the owner. The rotation leaves the thief's act not valid (Identity, rule 34), and the sender seals again, to the key that then counts; what was delivered into that window is the business of the layer whose act it served.

Rule 16. Order. Not written here: the frame states it (§3, Chains; §3, Order).

Rules 17, 18 and 19. Not written, and never reused.

Rule 20. Not written here: the frame states it (§4, `refs`).

### The media

Rule 21. Check the media against the work hash. *Client conformance:* a client that holds bytes said to be a bake's locked media checks them in this order: that SHA-256 of the bytes equals key 2; where it holds the media's content key, from key 5 or from a key delivery (rule 11), that the key and the nonce at key 4 open them; and that the tagged hash, tag `MOR/work`, of what they open to equals key 1. A client MUST check the unlocked media against the work hash before it treats the bytes as the work, and before it counts a delivery of the work as made, on which an agreement may rest. Bytes that fail are not the bake's media, wherever they were fetched from and whatever hint named the place. Media that passes is the bake's work, and is read under the media type (task 5). The media is not part of the bake: a bake is checked as an act without it, and no answer of a verifier on the bake rests on the media being held or matching. No verifier can check what a client did with the media.

Rule 22. A size that does not match is shown. *Client conformance:* a client that unlocks media whose size is not key 3 bytes shows so, the size stated and the size found. It cannot be checked without the media's key, so it is no validity rule, and changes no verifier's answer on the bake; nor does what a client shows under rule 11 of a key that does not open. No verifier can check it.

Rule 23. Not written: Money, rule 2.

Rule 24. A bake is never withdrawn. No act of this part withdraws, replaces, corrects or ends a bake: type 3 is not defined, and no field of any type of this part names a bake as withdrawn. A bake stays what it is; a verifier MUST answer for it by this part and Identity's, whatever its signer publishes afterwards, and a later bake of the same work by the same signer or another is another bake (rule 15). Nothing of this part makes a bake stop counting; a bake its signer's rotation left out or disowned is not valid as Identity says (Identity, rule 34). That its baker lodged the bytes stays true whatever follows; each stop lives where its act lives (the frame, §2). What a relay no longer holds, and what a client no longer shows, is theirs (rule 29).

Rule 25. Not written: the frame, §7.

### Relays

Rule 26. Operated by identities. *A relay's.* A relay is named by the identity that operates it and by nothing of its own (the frame, §7, §9); whatever a relay states, about what it holds, what it has seen, in which order, or when, counts only as the signed act of that identity, and this part defines no such act. A home is a relay in a role Identity names (Identity, §2), a keeper one Agreements names; the relay at an inbox route (Identity, §2) is a relay in another role. A relay program states what it does as Development says; a relay's conditions for accepting an act are its own, and its refusal is no answer of the frame's §5 (Identity, rule 24).

Rule 27. What relays check. *A relay's.* A relay reads the outside of an act. It SHOULD check an act's signature, and that the locked bytes hash to the locked hash (the frame, §7); it cannot read a private act, and need not; it needs no key for these, and reads no inside. Where it holds a bake and bytes said to be its media, it MAY check the first step of rule 21. A relay MAY refuse what fails these checks, as its policy says (rule 29). Of two copies of one act id that differ in their signature (the frame, §3, The shape of an act), a relay holding a copy whose signature it could not verify SHOULD replace it with a copy of the same act id whose signature it can verify; a verifier keeps the one whose signature is valid, whichever a relay serves. A relay never decides: what a relay holds is no evidence that an act is valid, what it lacks is no evidence of anything, the order in which it holds acts is no order of the core, and nothing a relay does changes an answer of the frame's §5.

Rule 28. Not written: a relay's statement of what it holds is no act of the core, and how a relay program states what it does is Development's (the frame, §7; Development, §3).

Rule 29. Storage and delivery policy. *A relay's.* What a relay holds, for how long, for whom, at what price, whose deliveries it accepts, whether it passes acts on, and which acts and kinds of act it refuses, is its storage and delivery policy, stated as its relay program's statement says (the frame, §7; Development). No rule of this part requires a relay to hold any act, to deliver any act, or to hold media. Spam control, the privacy of what a container shows, and gossip between relays are cMIPs'; how a client finds what is addressed to it is transport's (§6). *Stated cost:* an act, a key or locked media that nobody holds is unchecked for everyone (the frame, §3, Held, or not held); delivery is the signer's interest, as Identity says of every act. *Client conformance:* a client SHOULD lodge an act, and the containers that carry it to its recipients, where its recipients fetch, an inbox route a hint of where, and SHOULD lodge the locked media where the bake's hints say. No verifier can check it.
***Included commentary.** Content is found per identity and per route: at the outbox routes an identity declares, scope by scope (Identity, §2). The core merges nothing. Whatever gathers acts for a reader is a relay's service or a cMIP's, which can leave acts out and can never fake one.*

### Specifications

Rule 30. Nothing under a specification the client lacks. A verifier that does not implement a specification an act names, in its `spec` or in a socket, MUST answer unchecked for every question that specification answers, and for no other: it runs the checks it can run from the bytes first, and an act those checks find invalid is invalid, whatever it names. In this part: a media type the verifier does not implement makes the reading of the media unchecked and nothing else, the bake being checked by rules 21 and 22 all the same; a key under a key-exchange scheme the client does not implement is used for nothing, a container is not sealed to it by that client, and a capsule made to it does not open for that client (rule 12). An act that names as its specification an act that is no specification is unchecked to every verifier, naming that act. A later format is a new specification with a new name, as Development says; an act under it is unchecked to a client that has not adopted it, never invalid. A client that meets an act of a layer it does not implement does as the frame says (§2, Client conformance).

Rule 31. Adopted by opt-in. A media type counts for a client only where the client has adopted it: a client reads media under the media types it implements, and under no other (rule 30). The media types a client adopts, and the key-exchange schemes published as specifications it adopts, are its own choice, and how a specification is adopted is Development's (Development, rules 10 and 11); this part requires of a client no media type and no key-exchange scheme but scheme 4: what it requires is its three types, scheme 4 and the lock. A relay program MAY refuse sealed containers or locked media, as it may refuse whole kinds of act, and says so in its statement (the frame, §7).

Rule 32. Not written here: Text states it (Text, rules 3 and 4; the frame, §5, unchecked).

No rule of this part is numbered 33 or higher.

The answers of the frame (§5), as this part gives them. Invalid: an act whose own bytes fail a check of this part, as each check says; a hint that is not canonical (rule 5); a private encryption key (rule 8); an encryption key whose version departs from its format's rule (type 4); an X-Wing key of a length other than 1216 bytes (§3). Where a check of this part shows invalid, that is the answer whatever else the verifier cannot read (rule 30). Not valid: an act whose route reaches no Text act (the frame, §4); an encryption key act a rotation left out or disowned (rule 15); whatever Identity's rules 7 and 34 make not valid. Unchecked: a private act not opened; the act or the media a key delivery names, not held, for whether its key opens it (rule 11); the reading of media under a media type the verifier lacks (rule 30); an act naming as its specification an act that is no specification (rule 30); the inner act of a container that failed, which is not held through it (rule 12). Fork: two encryption key acts naming one predecessor, or two of version 1; two acts naming one predecessor of one chain in `objects` (rule 15). Shown: an act carrying `for`, naming the agreement (the frame, §4). As shown: every answer of which encryption key counts, and every answer of whether anything came after an act of this part.

## 5. The task

- **Task 5, Media interpretation.** Asked through key 0 of a bake. The question: how is this media read and shown to a person? It accepts the work, the bytes the locked media opens to once they pass rule 21, or a manifest of parts, and the bake's fields, and nothing else: no media type reads another bake, another act or anything outside the work. It produces what a client shows for the media under the media type, in that cMIP's own words, kept apart from the core's (the frame, §5): no answer of this part rests on it. Segmentation, the fingerprints of chunks, streaming and live media are the media type's: the bake's fields then describe the whole, or a manifest of parts; a live stream has no work hash until it ends, and access to it is sold under an agreement, never by a bake. A media type MAY name the Modules it leans on, the code that plays a kind of media among them (the frame, §6). The socket is required by the format, so it is never empty; a verifier that does not implement the media type answers unchecked for the reading of the media and for nothing else (rule 30). A media type counts only for a client that has adopted it (rule 31), and is given no media that has not passed rule 21.

## 6. Open technical parameters

- **This part's fingerprint** is fixed at the freeze, by the frame's recipe (§9); an act of Envelopes names it at key 0 of the inside.
- **The key-exchange scheme.** Scheme 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as draft-connolly-cfrg-xwing-kem gives it at revision 11; `XWING`, the SHA-256 of that revision as released, is written in at the freeze. No other sealing scheme is specified. The lengths of its public key, 1216 bytes, of its ciphertext, 1120 bytes, and of its shared secret, 32 bytes, are that revision's. Scheme 4 is named in the number space Identity's schemes use, after scheme 3, which is named and not given.
- **The lock for media** is the one lock of the core, XChaCha20-Poly1305, as for an act's inside and a container's contents (the frame, §9).
- **The conformance vectors of this part** pin the lock, the sealed container and what its recipient opens, the opening of an act and the first check that fails, the running summary over 0 to 11 acts, `S(0)` to `S(11)`, and a three-act sequence (the frame, §3, Sequences).
- **The key of `text` on a bake** is 9 in this part, as the bake's data names it; the core library on main has no such field, and refuses a bake that carries it (open: the lead).
- **The baker's rights.** The baker is the bake's signer; a bake makes no claim to the work. Who holds the baker's rights is read by Agreements, through the chain of the work's own agreements that starts with the baker (Agreements); this part defines no act for a transfer, and none is needed.
- **A key delivery for an act that reaches no Text act.** A key delivery reaches its Text act through the act it names; where that act is an act of Identity, a private link among them (Identity, rule 17), the route reaches none, and the frame's §4 answers not valid (open: the lead).
- **How a client finds what is addressed to it**, and how a home or a relay is queried, is transport's, and is not specified: an inbox route is a hint, a relay's way of handing a container to its recipient is its program's, and the core names no container. The core fixes only what a client checks of what it finds: an act, a container and a key delivery, in their forms.
- **Bounds.** This part sets no bound on the size of a work, on the length of locked media, or on the number of recipients of a container; the frame sets none on an act (§3, No length bound), and what a home or a relay sets is its own.

# Money

## 1. Purpose

Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (§2 and rule 31), which key signs what (rules 7 and 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (§3 to §7); of Envelopes, the bare bake (§2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).

## 2. Definitions

- **Payee**: whoever is to be paid: an identity, or an agreement (rule 4). An act of this part names its payee by the identity, or by the agreement's root (the frame, §4, `for`).
- **Payer**: of a payment, the identity the invoice it answers names in `to`. A payment that answers an invoice naming none, or that answers no invoice, has no payer in MOR (rules 11 and 12).
- **Rail**: a network outside MOR on which value moves. **Rail Module**: the Module (the frame, §6) that speaks for one rail: its specification names, in its field 5, the payment cMIP it works under, and states the rail's kind (field 11) and which of the payee, the purpose and the previous hop its proof binds (field 13), as Development gives those fields; the payment cMIP reads them from the specification, never from the Module's code. The **purpose** of a payment is the invoice it answers; a proof that binds the purpose binds the invoice answered. A rail is a **request rail**, a pull rail, where the payer pays what an invoice asks, or a **push rail** where the payer pays unasked; a request rail Module whose field 13 lacks the payee or the purpose is no specification. A rail's **proof** is what a rail Module reads to state that a payment happened; its form is the rail Module's.
- **Payment cMIP**: the cMIP that fills task 6 for a rail Module, named by that Module's specification (rule 6).
- **The rail's four words**: a rail Module's answer on a proof, one of valid, invalid, pending or unknown, in the Module's own words, given with the Module's fingerprint and the trusted party it rests on; they are not the frame's answers; rule 9 says how each is read.
- **Payment**: a transaction on a rail, as a rail Module proves it. A receipt states it in MOR; nothing else of this part does.
- **Unit**: what an amount counts in, named by the act id of its specification, the act of Development that publishes it; its smallest part is the one that specification gives. Two amounts are in one unit only where they name the same act id. **Amount**: a value, counted in a unit's smallest parts, and the unit.
- **Entry**: one place a payee can be paid: in a payee pointer, a rail with what is needed to pay to the payee on it; in a vault, a unit, a rail Module and a source.
- **Payee pointer**: the act (§3) by which a payee states its entries that change with the signing key, in a numbered chain, each act replacing the one before it. The **flow** is the entries the counting payee pointer holds (rule 1).
- **Vault**: an identity's entries declared in its identity chain (Identity, §2, Declaration), so changed only with the chain key, by a rotation. The flow and the vault are the **two pots** (rule 2).
- **Routing declaration**: a declaration of an identity's chain naming the cMIP that fills task 16, with its parameters. **Custody declaration**: one naming the cMIP that fills task 17, with its parameters.
- **Invoice**: the act by which a payee asks for a payment of an amount. It may name the payer it is addressed to and the act of Agreements that makes it due; by itself it binds nobody (rule 8).
- **Receipt**: the act by which an identity states, with a rail's proof, that a payment happened: on which rail, how much, to which entry, and which invoice it answers, if any.
- **Invoice end**: the act by which the payee **closes** an invoice, naming the receipt that settled it or closing it with no transaction (rule 14). **Closed**, of an invoice, is a fact about the acts held, that a valid invoice end closes it; it is no third answer beside settled and not settled.
- **Refund route**: a rail, named in a receipt the payer brings in, where money owed back on that payment is to be paid (rule 16).
- **Trusted party**: a party outside MOR whose signed confirmation a rail Module's rule rests on, where the rail gives no proof anyone can check (rule 10).
- Settled and not settled are the frame's answers of an invoice (§5); rule 15 says when each is given.

## 3. The data each act carries

### Money's conventions

- **Four types.** This part defines the payee pointer, the invoice, the receipt and the invoice end; their type numbers and the keys of their fields are the encoding's (§6). Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).
- **Three declarations.** The vault, the routing declaration and the custody declaration are not acts of this part: each is a declaration (Identity, §3, `declaration`) carried by a genesis or a rotation, under this part's fingerprint `MONEY` and a kind the encoding gives (§6), so each is made and changed by the chain key alone (Identity, rule 31). The vault's value carries `entries`, one or more entries, several of one unit allowed on different rails; the routing declaration's value carries `routing`, and the custody declaration's `custody`: the cMIP by fingerprint and the parameters only that cMIP reads. A declaration carries no `for` (Identity, §3).
- **No tag.** This part defines no hash and no tag of its own.
- **The forms of this part's fields**, in CDDL:
  - `amount = [ unit: hash, value: uint ]`: the unit's act id, and the value in the unit's smallest parts. Wherever a format of the core carries an amount, Terms among them (Agreements), it is this form, and a header writes it as M4 says.
  - `rail = [ module: hash, address: bstr ]`: a rail Module, by fingerprint, and the rail's own data that only that rail Module reads: what a payer needs in order to pay to the payee on that rail.
  - A vault entry: a unit, by act id; a rail Module, by fingerprint; and a source, what the rail Module needs to obtain a fresh receiving address for each payment, a descriptor or an extended key, the key of a node that issues one, or a fixed address for a rail with neither; the source's form is the rail Module's, the entry's the encoding's (§6).
  - `paid`: the entry a payment landed in, as the encoding gives it (§6): a payee pointer act and the rail in it; or a chain act carrying a vault declaration and the entry in it; or, for a payment to a refund route, the receipt refunded (rule 16).
- **The chain this part reads.** An act of this part carries `objects`, `refs`, `hint`, `for` and `to` as the frame gives them; this part defines no chain named in `objects`. The payee pointer's chain is named by its own payload, each act naming the one it replaces in `previous`, and a fork of it is read there (rule 1). An invoice, a receipt and an invoice end name one another by the fields below, and those namings are knots (the frame, §3). A payee pointer made for an agreement carries in `for` the root its `payee` names (rule 4).
- **The kind line** (the frame, §7): an act of this part is written `Money, ` and its type's name: `Payee pointer`, `Invoice`, `Receipt` or `Invoice end`.
- **The route to a text** (the frame, §4). A payee pointer reaches its Text act by `text`. An invoice reaches it through the act its `serves` names, by that act's own route (Agreements), and otherwise by `text`. A receipt reaches it through the invoice its `answers` names, and otherwise by `text`. An invoice end reaches it through the invoice its `closes` names. A declaration reaches none. An act whose fields reach no Text act is not valid; one whose route runs through an act the verifier does not hold, or holds and cannot open (the frame, §3, Held, or not held), is unchecked, as the frame says.
- **The chain line.** The fields of this part written in the common line `chain` (the frame, §7), each as the field's name, a space and the `mact`: `serves` on an invoice; `answers` on a receipt; `closes` and `settled by` on an invoice end. A payee pointer's `previous` is its signer's own line and is not written there; `paid` has its own line (M1).
- **Matched lines** (the frame, §7). The lines of this part are compared as the frame says, with these exceptions: a receipt with no block of its own is compared with the nearest block on its route, its M1 by the identity or agreement it shows, the part after `, through` shown and not compared; the comparison M1 adds, M3, and M4 on a receipt are shown and not compared, and are never written in a text's header.

### Payee pointer

Signed with the signing key; adds to the signer's sequence. A public act.

| field | required | value |
| --- | --- | --- |
| `payee` | yes | a hash: the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root |
| `version` | yes | `uint`: 1 for the payee's first payee pointer, then the previous version plus one |
| `previous` | from version 2 | a hash: the payee pointer this one replaces; absent only at version 1 |
| `rails` | yes | `[+ rail]`: the entries, in order of preference |
| `text` | yes | a hash: the Text act this pointer links to (the frame, §4) |

No other field is written. Which payee pointer counts is rule 1.

### Invoice

Signed with the signing key; adds to the signer's sequence. Private by default.

| field | required | value |
| --- | --- | --- |
| `payee` | yes | a hash: the identity to be paid, whose pointer and vault the payment lands in; or, made for an agreement (rule 4), that agreement's root |
| `amount` | yes | an `amount` |
| `to` | no | a hash: the payer it is addressed to, an identity |
| `serves` | no | a hash: the act of Agreements that makes this invoice due |
| `text` | where `serves` is absent; allowed beside it | a hash: the Text act this invoice links to (the frame, §4) |

No other field is written. An invoice that carries neither `serves` nor `text` reaches no Text act (the frame, §4).

### Receipt

Signed with the signing key; adds to the signer's sequence. Private by default.

| field | required | value |
| --- | --- | --- |
| `rail` | yes | a hash: the rail Module that carried the payment |
| `proof` | yes | the rail's proof, in the form the payment cMIP and that rail Module define |
| `amount` | yes | an `amount`: how much was received, its unit by act id, its value the one the rail Module's answer states (rule 9) |
| `paid` | yes | a `paid`: the entry paid, or the receipt refunded (rule 16) |
| `answers` | no | a hash: the invoice this payment answers |
| `text` | where `answers` is absent; allowed beside it | a hash: the Text act this receipt links to (the frame, §4) |
| `refund route` | no | a `rail`: where money owed back on this payment is to be paid; counted only in a receipt the payer brings in (rule 16) |

No other field is written.

### Invoice end

Signed with the signing key; adds to the signer's sequence. Private by default.

| field | required | value |
| --- | --- | --- |
| `closes` | yes | a hash: the invoice it closes |
| `settled by` | no | a hash: the receipt that settled it; absent, a close without a transaction |

No other field is written.

### Header lines of Money

The lines this part adds to the template (the frame, §7), after the common lines, in this order:

| line | name | translates | kind | carried | form |
| --- | --- | --- | --- | --- | --- |
| M1 | `receiver` | the field that names who is paid: a payee pointer's `payee`; an invoice's `payee`; a receipt's `paid`; an invoice end names none | pointer | wherever present | for `payee`, the identity's `mid`, or, where it names an agreement, `agreement` and its root, `mact`; for a receipt's `paid`, the `payee` of the payee pointer it names, or the identity whose vault declaration it names, written as for `payee`, then `, through` the act `paid` names, `mact`, and `rail` or `entry` and its position in it; where `paid` names a receipt (rule 16), the payer of that receipt, `mid`, then `, through` that receipt's `mact` |
| M2 | `refund route` | a receipt's `refund route` | statement, with a pointer | wherever present | `exists, through` the rail Module's `mspec`; never that a refund will be made; the entry of rule 3 does not bound it, any bound is the routing cMIP's (rule 16), and never a line |
| M3 | `your signature` | an invoice's `serves`, with the signer and the `for` of the act it names, against the reader's own acts, its assents and their `terms` among them (Agreements, §3) | statement | on an invoice a client shows to its reader; never written in a text's header, which is written before any reader is known; shown, not compared | one of: `serves an act you signed`, where the act `serves` names is signed by the reader and carries no `for`, Terms the reader published being an act the reader signed; `serves Terms you assented to`, where it names Terms the reader did not sign and the reader signed an assent, carrying no `for`, that names those Terms (Agreements); `serves an act made for` and `agreement` and its root, `mact`, where the act `serves` names carries `for`, whoever signed it, such an act being made in no one's name and showing a claim; `serves nothing you signed`, where none of these holds, or the invoice carries no `serves` |
| M4 | `amount` | an invoice's `amount`; a receipt's `amount` | statement | wherever present | the value in the unit's smallest parts, a space, then the unit's `mact`, its specification; on a receipt, shown, not compared |

**The comparison.** *Client conformance:* on an invoice whose `serves` names Terms, or an act made within Terms, read through to those Terms as the `text` line's route reads it, a client that shows the invoice writes after M1's value, from the bytes, `; ` and one of: `a signer the Terms name`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer`, where `payee` names those Terms' own act id, the agreement's root (rule 4); or `neither`. It is shown, not compared, and is never written in a text's header. No verifier reads it.

The words of M3 say what the bytes say, and never that the reader agreed to the invoice: `serves` is the invoice's signer's to write. Beside M3's third form a client shows the served act's two answers, this part's and Agreements' (the frame, §5). Whether a refund route counts (rule 16) and whether a receipt settles its invoice (rule 15) are this part's answers, which a client MAY show beside M2 and M4 and never writes in a header. Beyond the frame's list, the payer, or a gift, takes no line: an invoice's `to` takes none (the frame, §7), and no line translates a receipt's `rail` or `proof`, a payee pointer's `rails`, or a vault entry.

## 4. The validity rules

### Who is paid

Rule 1. The pointer that counts. A verifier follows a payee's payee pointer chain from version 1, each act naming the one before it in `previous` and carrying its version plus one, all signed for one `payee`; the latest act of an unbroken, unforked chain counts, and its `rails` are the flow. Two payee pointer acts naming one `previous`, or two of version 1, are a fork: a client uses the last act before the fork and shows the fork to the payee, who resolves it by rotating; a fork behind an act the payee's later rotation kept is resolved by that rotation (Identity, rules 33 and 34). A payee pointer act a rotation left out or disowned never counts, its standing being Identity's (Identity, rule 34); a receipt to it is read by rule 5. Which pointer counts is answered as shown.

Rule 2. The two pots change with different keys. The flow is written with the signing key: a payee pointer act. The vault, the routing declaration and the custody declaration are written with the chain key alone, in a genesis or a counting rotation (Identity, rules 7 and 31). A verifier MUST read the vault from the vault declaration in effect in the payee's counting identity chain (Identity, rule 31), and the flow from the counting payee pointer (rule 1); an identity that declared no vault has one pot, the flow. A payment made through an agreement goes as that agreement's Terms and the cMIPs they name say (rule 4). A bare bake (Envelopes, §2) has no pointer of its own: money sent for it lands where its baker's payments land, by the baker's pointer, vault and routing; money that lands on the baker's entries by routing and answers no invoice serving an agreement is the baker's, unsplit; a bake decides nothing of money.
*Stated cost:* a thief holding the signing key can publish a payee pointer and point the flow elsewhere until the owner rotates (Identity, rule 13): a payment made to its entries in that window went where the thief pointed. A payment to a pointer the owner later disowned is a dispute for people to settle: this part states the facts (rule 5) and decides nothing. The vault is beyond the reach of the signing key.
***Included commentary.** The vault, and a routing declaration written with the chain key, are the protocol's answer to a compromised signing key: a payee whose flow can be pointed elsewhere keeps what matters in the vault, and names by the chain key where payments go. Whoever bakes media, someone else's work included, receives what is sent for its bake; a claim of another's on that work shows only through Agreements.*

Rule 3. Which pot: the receiver's to say. Where a payment is to land, among the payee's entries, is the payee's to say: its routing declaration names the cMIP that answers task 16 and its parameters, which that cMIP alone reads. A verifier MUST take the routing answer as task 16 gives it (§5), one entry of the payee's pointer or vault, from the bytes the payer sees; where the payee's chain holds no routing declaration, the socket is empty and the answer is the flow, by default: the counting payee pointer's `rails`, in their order of preference. A receipt to another entry is read by rule 5. A verifier that does not hold the cMIP the routing declaration names answers unchecked for the entry (§5). *Client conformance:* a payer's client MUST work out the entry before it pays, on a request rail and a push rail alike, from the payee's pointer, vault and routing declaration as the chain stands, and MUST pay there and nowhere else; a client that cannot run the routing cMIP the payee declared MUST say so before paying. No verifier can check where a client meant to pay; it reads the receipt. For an agreement, rule 4.

Rule 4. For an agreement. A payee pointer, an invoice, a receipt and an invoice end MAY be made for an agreement: the act carries `for` naming the agreement, and nothing more of it, and is signed by whoever acts for the agreement; a payee pointer or an invoice so made names in `payee` that agreement's root. Whether the act counts in the agreement's name is Agreements' answer, through the power its Terms give (the frame, §4; task 20); this part answers from its own facts, who signed, the amount, the entry paid and whether a receipt meets an amount, and answers shown for the rest, naming the agreement: settled, closed or invalid in an agreement's name is never this part's alone. An agreement holds a payee pointer only through acts made for it; the three declarations are an identity's (§2), and what stands in their place for an agreement is its Terms'. Where a payment to an agreement lands is set by the rules that agreement designs, through its Terms and the cMIPs they name: this part specifies no single way. Who writes an agreement's first payee pointer, and what resolves a fork of its pointers where no rotation applies, are Agreements'; this part shows such pointers and decides nothing.

Rule 5. The payee accepts its rails. A payee is paid only on a rail it declared. A receipt counts only where all three hold: (a) its `rail` is the rail Module of the entry its `paid` names, and the entry the rail Module's answer states as paid (rule 9) is that entry; (b) the pointer or vault `paid` names is the payee's own, a payee pointer whose `payee` names the payee or a vault declaration in the payee's chain, and counted by rules 1 and 2 as the chain stood for that payment; where the payee is an agreement, this part reads that the pointer names the agreement and is made for it, and answers shown on whether it is the agreement's own (rule 4); (c) the entry is the one rule 3 gives for that payment. A verifier MUST answer invalid of a receipt that fails (a), and not valid of one that fails (b) or (c); either counts for nothing. A payer whose rail the payee did not declare cannot pay on it. Where the acts held do not order the payment against a later payee pointer, or a rotation that changed the vault or left the pointer out, (b) is not shown, the order named as the reason; the rail's proof is what would show it. Which receipt counts after a change of the chain key, for a vault, is task 17's answer, through the custody declaration (§5); where the chain holds none, the socket asks nothing, and this part states both facts (open: the lead); a verifier that does not hold the cMIP the custody declaration names answers unchecked for the receipt. Where `paid` names a payee pointer act, or a vault entry, that a rotation left out or disowned (Identity, rule 34), the receipt states two facts, the payment the rail Module proves and the standing of the pointer or the entry as Identity gives it, and this part states both and no more: it neither counts the receipt toward anything nor answers not valid for the disowning; the invoice it answers stays not settled without the payee's invoice end (rule 15), and what rests on it under an agreement is Agreements'. Where `paid` names an act the verifier does not hold, the receipt is unchecked. An invoice is settled only by an invoice end, the payee's to sign (rules 14 and 15); whether what the invoice serves is met, not met or disputed is Agreements', and this part shows it.

### The payment

Rule 6. The payment cMIP is the rail Module's. Task 6 is asked through no socket of an act of this part: a verifier MUST ask it through the rail Module a receipt's `rail` names, under the payment cMIP that rail Module's specification names in its field 5 (the frame, §6; Development). Nothing else names it: no field of an act of this part, and no field of the Terms an invoice serves. A verifier that does not implement the rail Module, or the payment cMIP it names, MUST answer unchecked for the receipt's proof and for everything that rests on it.

Rule 7. Who signs an invoice. An invoice is signed by its payee: a verifier MUST check that the invoice's `payee` is its signer; an invoice whose `for` names the root its `payee` names is not invalid for its signer, this part showing it and Agreements deciding whether it counts (rule 4); an invoice whose signer is neither the payee nor acting for a payee agreement is invalid. Nobody signs an invoice in a person's name (the frame, §4, `for`).

Rule 8. An invoice binds nobody. A verifier MUST NOT read an invoice as owed by anyone, addressed or not: an invoice may name no payer and roam, or name one in `to`. What makes an invoice due is the act of Agreements its `serves` names, and whether anything is owed under it is Agreements' answer (task 18), or sits in a person's mind and in no act; this part answers shown of `serves`, naming the act, and unchecked where that act is not held. An invoice without `serves` serves nothing this part reads. `to` names the payer the invoice is addressed to (rules 11 and 12), and nothing else of this part rests on it. *Client conformance:* beside an invoice addressed to its user, a client MUST show whether it serves an act the user signed, and which (M3); an invoice serving nothing the user signed is shown so.

Rule 9. Checked by the rail Module's rule. A verifier MUST check a receipt's `proof` by the rule of the rail Module its `rail` names, as that Module's specification gives it under its payment cMIP (rule 6); anyone holding the proof can run the same rule. The answer is the rail's four words (§2), given with the Module's fingerprint and the trusted party it rests on (rule 10), and a verifier MUST keep them apart from the frame's answers (the frame, §5): where the Module answers valid, the proof holds; where it answers invalid, the proof does not hold and the receipt counts for nothing, the answer word for it this part's least (open: the lead); where it answers pending or unknown, the receipt is unchecked, the Module's word named. The Module's answer states the amount moved and the entry reached, and the receipt's `amount` is that amount, the Module's answer deciding where they differ (rule 11); a Module whose proof shows no amount or no entry is no rail Module. A receipt whose `rail` names no rail Module is not valid. A verifier MUST NOT report that value moved except on a receipt whose proof holds, and then only as the Module's answer states (the frame, §5). *Client conformance:* a client MUST NOT treat a receipt as valid unless its proof's answer is valid.

Rule 10. A trusted party, named. Where a rail gives no proof anyone can check, a card rail or a bank rail among them, the rail Module's rule MAY rest on the signed confirmation of a trusted party its specification names; the answer MUST name that party, and a verifier MUST carry the name with every answer that rests on the proof. What such a receipt proves is what that party states, and no more.

Rule 11. Who brings a receipt in. A receipt is signed by whoever brings the proof in, the payee or the payer, a side that is an agreement making it for the agreement (rule 4); a specification never signs one. A receipt is the payee's where its signer is the payee of the invoice it answers, or it is made for the payee agreement; it is the payer's where its signer is the identity that invoice names in `to`. One payment, one count: the rail Module says which payment a proof is; two proofs of one payment are one payment, counted once; receipts are records of it, not shares in it, and the two sides' receipts stand on equal footing. Where a verifier holds two receipts of one payment that disagree, it MUST proceed so: on each of the payee and the purpose that the rail Module's field 13 says the proof binds, the proof decides, and a receipt that states otherwise is not valid; on the purpose where the proof does not bind it, the payer's receipt decides, and the payee's contrary receipt is not valid and is shown beside it; where no receipt is the payer's, the invoice naming no `to`, the purpose is not shown, and no refund route counts (rule 16); where two receipts of the payer's name different purposes, the same; on the payee where the proof does not bind it, the entry the Module's answer states as paid decides; on the amount, the Module's answer decides. Where the payer holds a valid proof and the payee brought in no receipt, the payer's receipt alone shows that the money arrived.
*Stated cost:* a payment on a rail whose proof binds no purpose, answering an invoice addressed to no one, shows that money arrived and not what it was for: the core decides nothing of it.

Rule 12. What a receipt carries of the payer. A receipt carries the proof and nothing more of the payer; a rail's proof names no MOR identity. A verifier MUST read the payer of a payment from the `to` of the invoice its receipt answers (§2), and from nothing in the receipt or the proof; which receipt is the payer's is told by its signer (rule 11). Any further link between a payment and the payer's identity is the payer's own act; the payee adds none. Where a rail's proof cannot be checked without data that identifies the payer, that is a stated cost in the rail Module's specification, and the signer MAY make the receipt a private act, sealed to its recipients (Envelopes, rule 11). Where the invoice names no `to`, or the receipt answers none, the payment has no payer in MOR, and no rule of this part that reads the payer applies (rules 11 and 16).
*Stated cost:* anyone holding a push rail's public proof can bring it in as a receipt; where no invoice names a payer, it names nobody.

Rule 13. A payment names what it answers. A receipt answers an invoice only where its `answers` names it, and through that invoice the act it serves and, where that act is made within Terms, those Terms (Agreements): a verifier MUST NOT count a receipt toward an invoice it does not name, and MUST NOT read a receipt as answering an invoice from its amount, its payee or its order. A receipt answers one invoice at most; one payment for several invoices is a cMIP's, within task 18, and this part keeps only the receipt naming its invoice. A receipt whose `answers` names a held act that is no invoice is not valid; one whose invoice is not held is unchecked for everything that rests on the invoice. A receipt without `answers` states a payment and answers nothing; it is shown so. The tie between this part and Agreements is two knots and no cMIP's answer: the receipt names the invoice in `answers`, and the invoice names the act of Agreements in `serves`.

### The close

Rule 14. Who closes an invoice. An invoice end is signed by the signer of the invoice it closes: a verifier MUST check that the invoice end's signer is that signer; an invoice end made for the invoice's agreement by another signer is shown, Agreements deciding whether it counts (rule 4); an invoice end by anyone else closes nothing. An invoice end whose `closes` names a held act that is no invoice is not valid; one whose invoice is not held is unchecked. An invoice end closes one invoice, whole; whether its signer may close it with no transaction is a condition of the agreement the invoice serves, and this part checks only who signed. An invoice end closes its invoice whatever receipt it names: where that receipt does not settle the invoice (rule 15), the invoice is closed and not settled. Two invoice ends closing one invoice are a fork, shown. No receipt closes an invoice, and no act of another layer does.

Rule 15. Settled or not settled. A verifier MUST answer settled of an invoice, as shown, where it holds an invoice end that closes it (rule 14) and names in `settled by` a receipt that is valid under rules 5, 9 and 11, answers that invoice (rule 13), and moved, in the invoice's unit, at least the invoice's amount. Otherwise it MUST answer not settled, as shown, naming what is lacking: no invoice end held, an invoice end that names no receipt, or a receipt that fails a condition. A receipt never settles an invoice alone. An amount in one unit meets no amount in another. Where the invoice end names a receipt the verifier does not hold, or one whose proof is unchecked (rules 6 and 9), the receipt fails a condition and the invoice is not settled, that named as lacking. This part adds nothing up: an invoice paid in parts is several invoices, each settled by its own invoice end, and what a receipt moved beyond the invoice's amount answers nothing. Where two invoice ends close one invoice (rule 14), a verifier gives this rule's answer for each, beside the fork, and no invoice end wins. For an invoice made for an agreement, settled or not settled is computed from this part's facts, and whether it counts in the agreement's name is shown, naming the agreement (rule 4). No act carries settled or not settled: every verifier computes it from the invoice, the receipt and the invoice end it holds, and answers alike.

Rule 16. The refund route. A receipt the payer brings in (rule 11) MAY name a refund route. A verifier MUST count a refund route only in the payer's receipt: one in any other receipt is shown and counts for nothing, and where the payment has no payer in MOR (rule 12) none counts. Whether money is owed back is never this part's answer: it is Agreements', through the act the invoice serves. A payment to a refund route is read by rule 5 as if the payer had named the route as its own entry: conditions (a) and (b) are met by the route, and (c) does not apply, the routing answer of rule 3 not bounding it; whether anything bounds it is the payer's routing cMIP's (task 16). Such a receipt MAY name the receipt refunded in `paid`, and MAY answer an invoice whose `serves` names the act of Agreements that makes the refund due.

### The client

Rule 17. Client conformance. *Client conformance:* the payee's client SHOULD warn before its user signs an invoice in a unit that no rail of the user's payee pointer, as each rail Module's specification states what it carries, and no entry of the user's vault carries; a payer's client that finds nowhere to pay under rules 3 and 5 SHOULD send the payee an ordinary message to its inbox route (Identity), a Text act and no act of this part, saying what it would pay, in which unit, and why it cannot. No verifier can check either.

The answers of the frame (§5), as this part gives them. Invalid: an act whose own bytes fail a check of this part, as each check says; a receipt whose `rail` is not the rail Module of the entry its `paid` names, or whose entry is not the one the Module's answer states (rule 5); an invoice whose signer is neither the payee nor acting for a payee agreement (rule 7). Not valid: an act whose route reaches no Text act (the frame, §4); a receipt to an entry that is not the payee's own, or did not count as the chain stood for that payment, or is not the one rule 3 gives (rule 5); a receipt whose `rail` names no rail Module (rule 9); a receipt that states what the proof, or the payer's receipt, denies (rule 11); a receipt or an invoice end naming as an invoice a held act that is none (rules 13 and 14); whatever Identity's rules 7 and 34 make not valid, a payee pointer act a rotation left out or disowned among them (rule 1). Unchecked: a private act not opened; the rail Module or the payment cMIP not implemented (rule 6); the routing or the custody cMIP not held (rules 3 and 5); the Module's pending or unknown (rule 9); the invoice, the pointer act or the chain act an act of this part names, not held (rules 5, 13 and 14); the act of Agreements an invoice serves, not held (rule 8); a route through an act held and not opened (§3); whatever rests on any of these. Not shown: the order of a payment against a later pointer or a rotation, where the acts held do not give it (rule 5); a payment's purpose where no receipt is the payer's, or the payer's receipts disagree (rule 11). Shown: `for` and `serves`, naming the agreement or the act (the frame, §4; rules 4 and 8); an invoice end, or an invoice, made for an agreement by another signer (rules 7 and 14); a receipt to a pointer that was left out or disowned (rule 5); the payee's contrary receipt beside the payer's (rule 11); a receipt answering no invoice (rule 13); a refund route that counts for nothing (rule 16); whether an act made for an agreement counts in its name (rules 4 and 15). Fork: two payee pointer acts naming one `previous`, or two of version 1 (rule 1); two invoice ends closing one invoice (rule 14). Settled and not settled: of an invoice, as rule 15 says. As shown: every answer of which payee pointer counts, and every answer of settled and not settled.

## 5. The tasks

- **Task 6, Payment.** Asked through the rail Module a receipt's `rail` names, whose field 5 names the payment cMIP it works under (rule 6), and through no socket of an act of this part. The question: how is a payment on a rail carried and proven? It accepts the invoice answered, if any; an amount; and the entry paid, as `paid` names it. It produces how rail Modules plug in, one per rail; how a payment on a rail carries what its receipt will say, who is paid, how much and for which invoice, the payment commitment among them (§6); how a receipt carries a rail's proof; and how a verifier checks the proof by the named rail Module's rule, in the rail's four words, with the Module's fingerprint and the trusted party it rests on (rules 9 and 10), read into the frame's answers by rule 9. A verifier that lacks the rail Module or its payment cMIP answers unchecked (rule 6). Each rail Module defines how a fresh receiving address is obtained from a vault entry's source; the evidence that a Module carried a payment is a receipt naming it in `rail`, signed by a party and never by a specification (the frame, §6; rule 11).
- **Task 16, Routing.** Asked through the routing declaration of the payee's identity chain. The question: which entry does this payment land in? It accepts the declaration's parameters and the bytes the payer sees: the amount and its unit, the rail, the invoice and what it serves; nothing a payer cannot see. It produces one entry of the payee's pointer or vault. Where the chain holds no routing declaration, the socket is empty and the answer is the flow, by default (rule 3). A verifier that does not hold the cMIP named answers unchecked for the entry.
- **Task 17, Custody.** Asked through the custody declaration of the payee's identity chain. The question: which receipt counts after a change of the chain key, for a vault? It accepts the declaration's parameters; a receipt; the payee's chain as the acts held show it, before the change and after; and the rail's proof, where it orders the payment against the change. It produces which receipt counts after a change of the chain key, for a vault (rule 5). Where the chain holds no custody declaration, the socket asks nothing (rule 5, open: the lead). A verifier that does not hold the cMIP named answers unchecked for the receipt.

## 6. Open technical parameters

- **The fingerprint `MONEY`** is fixed at the freeze, by the frame's recipe (§9); an act of Money names it at key 0 of the inside, and a declaration of this part names it as its specification.
- **The type numbers** of the four types, **the keys** of their fields, `text` among them (the frame, §9), and **the kinds** of the vault, the routing declaration and the custody declaration in the declarations slot: the encoding's, fixed with the chapter.
- **The vault entry's form, and the form of `paid`**: described above as this part reads them; their encoding is the encoding's.
- **The payment commitment**: whether a payment on a rail carries one hash over the payee, the amount, the invoice answered and the entry paid, and how: the payment cMIP's and its rail Modules', as is how a payment on a rail carries what its receipt will say (task 6).
- **Rail proof formats and vault-source formats**: each rail Module's.
- **The unit's name**: the act id of the unit's specification, the act of Development that publishes it (§2; M4). What a unit's text says is Development's.
- **Where the chain holds no custody declaration**, what a verifier answers of a receipt to a vault entry the chain has since replaced: this part states both facts and decides nothing (rule 5; open: the lead).
- **No bound.** This part sets no bound on an amount's value beyond `uint`, on the number of a pointer's rails or a vault's entries, or on the length of a proof; the frame sets none on an act (§3, No length bound), and what a rail Module or a relay sets is its own.
