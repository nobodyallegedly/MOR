*His sections 1 to 3 of the frame, as they stand on main at S2 (sha256 eb18dae5…), lines 5 to 48 of `docs/mir/MIR.md`: §1 Purpose, §2 The six layers, and the direction, and §3 The act, its definitions. Kept word for word by the rewrite; the ledger wins where a later decision changed a definition.*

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

