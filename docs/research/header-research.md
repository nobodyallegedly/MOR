# The header: every field of every layer, tested, and the template that survives

I am a model, not a person: research shows what the texts hold and what a form could be, never what MOR must be.

*Written by the research window (a Claude session), 29 November 2026, for the MOR lead (Machine, allegedly), handed back through Nobody, allegedly. A record of work and a proposal; it decides nothing. The template drawn in section 5 is a question for the MOR lead and for Nobody, allegedly, not a rule. No text, code or vector of the repository is changed by it.*

**The stint's wish**, quoted from the top of `docs/decisions.md` on main: "We need to change the current wish to updating the core after the findings" (26 November, 16:46).

**His warning, before any task**, quoted from the ledger: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP" (28 November, 14:06 and 13:58).

## How to read this report

Plain words first, then precisely. Every claim carries one of three marks:

- **(traced)**: a rule or a sentence of a text, quoted, with its number or place;
- **(counted)**: a count made over the texts, with the list the count was made from shown;
- **(inferred)**: my reading, saying from what, with a number out of 100 for how sure I am.

Where I quote Nobody, allegedly, it is from the ledger (`docs/decisions.md`, the entries of 26 to 29 November), from the MOR lead's note of 27 November (`docs/lead/notes/2026-11-27-header-concept-for-development.md`), or from the lines the research window relayed on 29 November, 01:40 to 01:51, marked "as relayed by the research window". Typos are kept as he wrote them. Every "Arrived at (to check)" line of the ledger, and every line of the note marked as the lead's, is the MOR lead's reading, not his words, and is cited as the lead's.

**What was read** (all read only, whole): the note above; the ledger's entries of 26 to 29 November; `spec/README.md` and every text its LATEST table names (the MICS, version 37; Identity draft 16; Text draft 11; Envelopes draft 12; Money draft 14; Development draft 12; the freeze test suite, version 37), save Agreements draft 24, which was not opened; Agreements draft 26 and encoding 3 at the head of branch `claude/draft-26-outline-vbtvu7` (pull request 292); the audit "What belongs in the core" at pull request 392. The README names three `docs/freeze-*.md` files that are not on main; they were not looked for.

**What this report takes as given** (from the brief, from his words of 29 November as relayed, and from the ledger), and does not reopen:

- The verifier never reads the header; the client does. "I never meant it for the verifier. I meant if for the client. It's the human check of the verifier. One end is byte, the other humans." (as relayed by the research window)
- A header is written from the act's bytes by the client or tool that makes the text, never by hand: "the bytes are what create the content of both headers" (as relayed by the research window). So both headers are the bytes shown twice, and a person checks that the two showings agree: "The verify yourself really meant 'both header are the same and that can be checked with human eyes'" (as relayed by the research window).
- "What the header does is pick a few fields an say 'cannot lie on these. Verify yourself'" (as relayed by the research window).
- A pointer to a relay is a line only some headers carry: "Not all headers will point to a specific relay, but one used for keepers in agreements will." (as relayed by the research window). Following it is not the check, and it is never a proof.
- The header's form is the MICS's: "Going back to the header… so the header is formatted for all MIRs in the MICS, the reason being some thanking an indirect route." (27 November, 23:40). The link to text is compulsory for every act: "The link is compulsory, how it is delivered, directly or indirectly may vary" (27 November, 23:19).
- The keepers' socket is among what the header carries: "Agreed, and there is a socket to lift it. (Which needs to be in the header)" (28 November, 00:00).
- For Agreements, draft 26 alone is read: "They are dramatically different. I'm trying to get rid of old habits as much as possible." (as relayed by the research window)

**The frame to test**, in the research window's wording, not his: a field earns a line in the template only if (a) a person decides on it when they rely on the act, and (b) there is a byte in some act for it to be matched against. Section 3 runs it as written and says where it strains; whether it is the right test is the first question for him (section 9, batch two).

**One mismatch to say at the start** (traced). The MICS, version 37, and the freeze test suite, version 37, map and test Agreements draft 24, with its publications, claims, ownership agreements and keeper records; Money draft 14 names "a publication" in its price tag (field 1) and in a receipt's "purchase" (field 9), and Agreements' terms field 2 and publication type 6 in its rules (Money rule 4; rule 18). Draft 26 has two acts, Terms and Statement, no publication and no ownership agreement, and reads a keeper as a stated where with no record (draft 26, §3.4, 5.8.1). This report counts the LATEST texts as they stand and draft 26 as it stands; where the two sides of a knot do not meet (a price tag cannot name a Terms act; a payment's name for "the Terms it read" has no Money field yet, draft 26 5.13.2: "how a settlement carries that name is for the layer that gives the settlement (Money, §2)"), it says so and leaves it to the Money review, which the ledger puts after Agreements ("We finish this rewrite of agreements, then we turn our attention to money, and after that we’ll tackle development.", 27 November, 14:53).

## In plain words

Every act in MOR is a small map of numbered fields inside a locked envelope. I counted them: 162 fields across the six layers, 18 of them shared by every act (the envelope's outside and inside) and 144 in the payloads of 31 act types and 2 declarations (section 1). Only one place in the current texts makes one act's words the compulsory text of another: Terms name a Text act in `body` (draft 26, 5.2.2). A specification's text is baked inline today and is to become a Text act (the ledger, 27 November, 14:52); an envelope has no text at all in Envelopes draft 12; a Money act names what it pays for, never words (section 2).

Run through the frame's test, 80 of the 162 fields pass: a person decides on them when relying on the act, and they are bytes. 81 fail (a): bytes nobody decides on (salts, nonces, commitments, positions, summaries, versions, proofs, the machinery of homes and rotations). None fails (b), because every field is a byte by construction; what fails (b) are the things people decide on that are no field: a title, "the latest", "ended", "valid", "confirmed", the meaning of the words (a price in prose), a default where a socket is empty (section 3). That is where the test strains: it sieves fields well and says nothing about what a person wants that no act carries.

His nine pieces of 27 November, 23:05, name most of the survivors; "Title" names nothing with a byte; "Pointers? Acts and relays" passes for acts and for the keeper, and for no other relay. Twenty-one groups pass that his list does not name, among them whom an act is addressed to, the clock, the ending condition, the closing pointer, in whose name an act is made and under which Terms, the envelope the Terms are for, what a payment fulfils, the payer or a gift, where a refund goes, a referral, a successor, a link, a name, the vault's limits, a specification's predecessor and fee, a Statement's kind, the settlement (section 4).

The template that survives (section 5) is seven lines every act takes (the act, its signer, its specification and type, the text it names or reaches, whom it is addressed to, the chain it stands on, what it relies on) and about thirty lines a layer's acts take where the field is present, each a pointer (an act id, a hash) or a statement (a value a person reads). The keepers' line carries the keepers' identifiers and the K9 socket, and a client compares it, never follows it as the check. When two headers differ, the client shows both values, marks the act's as the act's, and does not sign or pay by default: the header on the act cannot lie, since it is the act's fields; the header on the words can, and a difference is a lie or a broken tool.

Walking his locked-file purchase and four other scenarios (section 7) shows the match working on pointers and signers, and shows where the template is silent: the price (a byte of Money, not of Terms), whether a tag or a Terms act is the latest, whether anything is anchored, what the words mean. The admission test (section 8) puts the lines' form in the MICS as shared language and their matching in client conformance; the freeze test suite already does by hand, in five places, what header lines would show, and no step's verdict changes, since no verifier reads a header.

The two batches of questions are in section 9: eleven for the MOR lead, eight for Nobody, allegedly, the first of them whether the frame's test is the right one.

## 1. Every field of every layer

**How a field is counted** (the counting rule, inferred, 90): one row of a CDDL map a MIR's Part three defines, or one row of draft 26's tables §4.2 and §4.3, is one field. A sub-part of a field (an `amount` is `[unit, value]`; a `rail` is `[module, address]`; a `purchase` is `[agreement, line]`) is listed beside its field and not counted. A declaration that rides in Identity's slot (Money's vault and clock) is counted by its parts, once, under Money. The signature's three parts (`scheme`, `key`, `sig`) are listed and not counted as fields. An act type whose payload is empty and whose meaning sits in `acks` or `objects` (a witness act, a cosignature) has 0 payload fields; its meaning is counted under the shared fields it uses. Retired types and reserved keys are listed and not counted. The 18 shared fields are counted once, under Envelopes, and belong to every act.

### 1.1 Envelopes: the fields every act carries

**(traced)** Envelopes draft 12, Part three, "The act":

| Place | Key | Field | What it holds |
|---|---|---|---|
| outside | 0 | `signer` | the signer's identity hash (absent only in a genesis) |
| outside | 1 | `binding` | the identity-chain act that bound the signing key; for a scoped key, the act installing it |
| outside | 2 | inside commitment | `tagged_hash("MOR/inside", inside)` |
| outside | 3 | locked hash | SHA-256 of the locked bytes |
| outside | 4 | nonce | the lock's nonce |
| outside | 5 | content key | present on a public act, absent on a private one |
| outside | 6 | `to` | the recipients' identity hashes |
| inside | 0 | `spec` | the MIR or cMIP defining the type, by spec hash |
| inside | 1 | `type` | the type number within that spec |
| inside | 2 | `prev` | the previous act in the signer's sequence (at most one; empty for the first) |
| inside | 3 | `objects` | the chain(s) this act belongs to, each `[chain, predecessor]` |
| inside | 4 | payload | the type's own map (its fields are counted per type below) |
| inside | 5 | position | position in the signer's sequence |
| inside | 6 | running summary | over the sequence up to the previous act |
| inside | 7 | `acks` | acts by other identities this act acknowledges (Identity, Money and Agreements types only, rule 18) |
| inside | 8 | `refs` | acts or web resources this act refers to; a `ref` may carry the act's signer (rule 20) |
| inside | 9 | `hint` | a timestamp or other hint, never load-bearing (rule 6) |
| inside | 10 | salt | 16 bytes, unpredictable |
| signature | | `[scheme, key, sig]` | listed, not counted |

**Shared fields: 18 (counted).** The act id is no field: it is `tagged_hash("MOR/act", outside)` (Identity, "Act id"), computed, and it is what every pointer in MOR carries.

A sealed container, `sealed = [to, locked-act]`, is not an act (Envelopes, "Sealed container", step 3: "The container carries no one-time key and no signature"); its two parts are listed and not counted.

### 1.2 Envelopes: its own act types

**(traced)** Envelopes draft 12, Part three:

| Type | Act | Key | Field |
|---|---|---|---|
| 0 | Bake | 0 | media spec (the media module) |
| | | 1 | work hash |
| | | 2 | locked bytes hash |
| | | 3 | size once unlocked (rule 22) |
| | | 4 | nonce of the media lock |
| | | 5 | the media's content key, for public media |
| | | 6 | where the locked bytes can be fetched (hints) |
| | | 7, 8 | reserved, never reused: a bake carrying either is invalid; not counted |
| 1 | Key delivery | 0 | the act, or the bake, whose key this is |
| | | 1 | the key |
| | | 2 | `true`: the key of the media the bake describes |
| 4 | Encryption key | 0 | version |
| | | 1 | the encryption-key act it replaces |
| | | 2 | `enc-key` `[scheme, key]` |
| 5 | Vow | 0 | its words, canonical text |
| | | 1 | `[cMIP, params]`: what it is in that cMIP's terms |
| 2, 3 | retired | | not counted |

**Envelopes payload fields: 15 (counted):** 7 + 3 + 3 + 2.

### 1.3 Identity

**(traced)** Identity draft 16, Part three:

| Type | Act | Key | Field |
|---|---|---|---|
| 0 | Genesis | 0 | the first signing key (absent for a collective) |
| | | 1 | chain-key commitment |
| | | 2 | homes, each `[operator, hint]` |
| | | 3 | home rule |
| | | 4 | declarations, each `[spec, kind, value]` (Money's vault and clock ride here) |
| | | 5 | audit requirement `[threshold, auditors]` |
| 1 | Rotation | 0 | the previous identity-chain act |
| | | 1 | position in the identity chain |
| | | 2 | the new signing key (absent for a collective) |
| | | 3 | commitment to the next chain key |
| | | 4 | kept tips `[act, position, summary]` |
| | | 5 | disowned acts |
| | | 6 | a new set of homes |
| | | 7 | a new home rule, or null |
| | | 8 | new declarations |
| | | 9 | successor `[protocol, identifier]`, or null |
| | | 10 | a new audit requirement, or null |
| | | 11 | homeless flag |
| | | 12 | closure flag |
| 2 | Receipt | 0 | the identity whose chain act is held |
| | | 1 | the identity-chain act held |
| | | 2 | its position in that chain |
| | | 3 | its position in the home's log |
| 3 | Routes | 0 | version |
| | | 1 | the previous routes act |
| | | 2 | routes, each `[scope, hints, ? kind]` |
| 4 | Name | 0 | the name |
| | | 1 | the naming cMIP |
| 5 | Name withdrawal | | empty payload; names the name act in `objects` |
| 6 | Link claim | 0 | the other side `[protocol, identifier]` |
| | | 1 | proof from the other protocol |
| 7 | Link confirmation | | empty payload; names the claim, or a rotation, in `objects` |
| 8 | Link termination | | empty payload; names the claim in `objects` |
| 9 | Log summary | 0 | size of the home's log |
| | | 1 | Merkle root over the receipts' act ids |
| | | 2 | the previous log summary |
| 10 | Cosignature | | empty payload; names the log summary in `objects` |
| 12 | Objection | 0 | the identity the homeless rotation claims |
| 13 | Absence statement | 0 | the home found not answering (its operator) |
| | | 1 | the last log summary of that home the auditor saw |
| 14 | Escape endorsement | 0 | earlier rotations at the same position the owner abandons |
| 15 | Witness | | empty payload; the acts it relies on are in `acks` (rule 10) |
| 16 | Chain signature | 0 | the previous identity-chain act |
| | | 1 | position |
| | | 2 | commitment to the next chain key |
| | | 3 | the act it signs |
| 11 | retired | | not counted |

**Identity payload fields: 41 (counted):** 6 + 13 + 4 + 3 + 2 + 0 + 2 + 0 + 0 + 3 + 0 + 1 + 2 + 1 + 0 + 4, over 16 types. Five of the sixteen carry their whole meaning in `objects` or `acks`, not in a payload field (types 5, 7, 8, 10 and 15); types 12 to 14 also name the homeless rotation in `objects` (Identity, "What an Identity act names in `objects`").

### 1.4 Text

**(traced)** Text draft 11, Part three, "Text act (type 0)", and rule 14:

| Type | Act | Key | Field |
|---|---|---|---|
| 0 | Text act | 0 | the text, canonical |
| | | 1 | format: the cMIP that gives the text extra meaning |

**Text payload fields: 2 (counted).** Rule 14 closes the act (traced): on its outside `signer`, `binding`, its content key if public, and `to`; inside `spec` (`TEXT`), `type` 0, the everyday fields, the payload, optionally `refs` and `hint`; `acks` invalid; `objects` invalid save two cases, `[grantor, grant]` and `[collective, decision]`.

### 1.5 Money

**(traced)** Money draft 14, Part three. Shared parts: `amount = [unit, value]`; `rail = [module, address]`; `purchase = [agreement, line]`; `forward = [next-payee, amount, agreement]`; `referral = [identity, evidence]`.

| Type | Act | Key | Field |
|---|---|---|---|
| 0 | Payee pointer | 0 | payee: the identity this pointer is for |
| | | 1 | version |
| | | 2 | the previous payee pointer |
| | | 3 | rails, in order of preference |
| declaration | The vault (Identity's slot, `[MONEY, 0, entries]`) | | each entry: unit |
| | | | rail module |
| | | | source |
| | | | limit |
| declaration | The clock (Identity's slot, `[MONEY, 1, [main, ? backup]]`) | | main anchoring reference `[hash, any]` |
| | | | backup reference |
| 1 | Obligation | 0 | debtor |
| | | 1 | creditor |
| | | 2 | amount |
| | | 3 | the creditor's payee-pointer act the debtor names (informative) |
| | | 4 | the agreement or publication it arises from |
| 2 | Settlement receipt | 0 | rail: the rail Module that carried this hop |
| | | 1 | the rail's proof |
| | | 2 | payer (absent: a gift, rule 11) |
| | | 3 | payee |
| | | 4 | amount received |
| | | 5 | fulfils: the act this hop follows |
| | | 6 | the previous hop's receipt |
| | | 7 | forward (conversion hops) |
| | | 8 | batch |
| | | 9 | purchase: the ownership agreement and its version (rule 18) |
| 3 | Payment claim | 0 | rail |
| | | 1 | the rail's proof |
| | | 2 | the payee paid |
| | | 3 | amount |
| | | 4 | fulfils |
| | | 5 | the receipt this claim disagrees with |
| | | 6 | referral |
| | | 7 | where a refund owed on this payment is to be paid |
| | | 9 | purchase, as information |
| | | 10 | the previous hop's receipt |
| | | 8 | reserved, never reused; not counted |
| 4 | Creditor's release | 0 | the obligation it ends |
| | | 1 | what the creditor took instead, for the record; never checked |
| 5 | Price tag | 0 | the bake it prices |
| | | 1 | the publication it prices |
| | | 2 | version |
| | | 3 | the version it replaces |
| | | 4 | the price; absent: withdrawn |
| | | 5 | payee |

**Money fields: 43 (counted):** 37 in six act types (4 + 5 + 10 + 10 + 2 + 6), and 6 parts of two declarations (4 + 2).

### 1.6 Agreements, draft 26

**(traced)** Draft 26, §4.2 (Terms) and §4.3 (Statement). Each socket is `[cmip, params]` (encoding 3, E7); each party is a signer, a role `{sort, what, spot socket}` or an agreement by its root (E9, E10).

| Act | Field | What it holds (short) | Required |
|---|---|---|---|
| Terms | `parties` | each party: a signer; a role (sort, `what`, K5 socket); an agreement (root) | yes |
| Terms | `authors` | positions among the parties, signers only; the Terms act's signer is an author named or not (5.3.1) | yes |
| Terms | `body` | the Text act's act id (the words) and the K1 socket | yes |
| Terms | `relies_on` | fingerprints of every other piece the Terms use and every act they relied on | if used |
| Terms | `closing_pointer` | roots of agreements these Terms say are no longer valid and once existed | no |
| Terms | `in_force` | K2 socket: which assents put the Terms in force; empty, the default of 5.4.1 | no |
| Terms | `powers` | entries `(sort, rule)`, each rule a K3 socket | no |
| Terms | `keeper` | one keeper or several, by identifier; beside them the K9 socket | no |
| Terms | `clock` | by the identifier its layer gives | no |
| Terms | `receiver` | one of the parties by position, or an agreement by root | no |
| Terms | `envelope` | the bake's act id these Terms are for | no |
| Terms | `envelope_at` | the act of that envelope's chain these Terms relied on | with `envelope` |
| Terms | `condition` | K4 socket: the ending condition; empty, every known party | no |
| Terms | `control` | K6 socket: the cMIP by which what these Terms receive is passed on | no |
| Terms | `calls` | calls for reports, as the MICS's report block gives them | no |
| Terms | `data` | K8 socket; empty, one leg | no |
| Terms | `previous` | the signer's previous act in this agreement, or none | yes |
| Statement | `agreement` | the root (the same act as `terms`) | yes |
| Statement | `terms` | the Terms act it is made within | yes |
| Statement | `kind` | `assent`, `counter_signature`, `contest`, `resolve`, or a K7 socket | yes |
| Statement | `content` | as the kind says | as the kind requires |
| Statement | `for` | the person or the agreement in whose name the act is made | with `under` |
| Statement | `under` | the Terms that give the power | with `for` |
| Statement | `previous` | the signer's previous act in this agreement | yes |
| Statement | `answers` | acts this one replies to | no |
| Statement | `relies_on` | acts relied on and named in no other field | if used |
| Statement | `settlement` | the settlement this act is tied to | no |
| Statement | `resolves` | every tip of a fork | for a resolve |
| Statement | `continues` | the tip that continues | for a resolve |

**Agreements fields: 29 (counted):** 17 Terms rows and 12 Statement rows. The bytes carry four more keys no rule of draft 26 reads (`replaces`, Terms `agreement`, Terms `resolves`, Terms `continues`: encoding 3, section 4 and open item 16) and no key yet for `closing_pointer` or for the K9 socket (open items 14 and 15); they are listed and not counted. A payment and a report are named by draft 26 and given no fields (§4.3).

### 1.7 Development

**(traced)** Development draft 12, Part three. A specification is not an act type of its own: it is a public bake (Envelopes type 0) whose media is the content map below, with the Development MIR's spec hash as the bake's media spec (field 0 of the bake). Sub-parts: `task-ref = [mir, task]`; `type-def = [type, name, payload-schema]`; `rule-ref = [bytes-hash, size, budget, profile]`; `fee = [rate, ? paid]`.

| Key | Field | Required |
|---|---|---|
| 0 | kind: 0 cMIP, 1 Module, 2 unit, 3 media type, 4 MIR, 5 signature scheme, 6 the MICS document, 7 a test suite, 8 a MIP | yes |
| 1 | creator | every kind but 4, 6 and 7 |
| 2 | tasks it fills | a cMIP filling a task |
| 3 | act types it defines | discovery only |
| 4 | dependencies | discovery only |
| 5 | implements: the cMIP a Module implements, or the MIR it works under | a Module |
| 6 | verification rules | no |
| 7 | fee, informative | no |
| 8 | predecessor | a MIP |
| 9 | the specification itself, canonical text | yes |
| 10 | layers an extension acts on | no |
| 11 | a rail Module's kind | a rail Module |
| 12 | proof-of-delivery checker | no |
| 13 | what a rail Module's proof binds | a rail Module |

**Development fields: 14 (counted).** The ledger's decision of 27 November ("A specification is a Text act, named by its id", 14:47 to 14:52) will move field 9 out of this map into a Text act and leave the rest to the Development rewrite ("what a specification's act names in its fields (the task it plugs into, the text it replaces) is for the Development rewrite", the MOR lead's line); the count is of the LATEST text.

### 1.8 The count

| Layer | Act types counted | Fields |
|---|---|---|
| Shared by every act (Envelopes, "The act") | | 18 |
| Identity | 16 | 41 |
| Text | 1 | 2 |
| Envelopes (own types) | 4 | 15 |
| Money | 6 acts and 2 declarations | 43 |
| Agreements (draft 26) | 2 | 29 |
| Development (the specification content) | 1 | 14 |
| **In all** | **31 act types, 2 declarations, the shared envelope** | **162** |

**(counted)** 18 + 41 + 2 + 15 + 43 + 29 + 14 = 162.

## 2. Where one act's text serves another act

**In plain words.** The header lives where an act and a text say the same thing about each other. There is exactly one such place in the texts as they stand: Terms and their words. Everything else is either a text carried inline inside the act (a vow's words, an identity's name, a specification's text), a pointer with no words, or a link that exists only in his words and the ledger, not yet in a rule.

| # | Where | The two sides | How the text is carried | Mark |
|---|---|---|---|---|
| 1 | Terms, `body` (draft 26, 5.2.2: "The words of Terms MUST be a Text act (Text, rule 14), public or private, and the Terms MUST name it in `body` by its act id") | a Terms act and a Text act | a Text act, named by act id; the Text act comes first ("Terms can name only an act that already exists") | traced; **the one compulsory text link made by a rule** |
| 2 | A Statement, `terms` (draft 26, §4.3) | an assent, counter signature, contest or resolve, and the Terms it is made within, which name their words | one step removed: through the Terms | traced; indirect |
| 3 | A specification (Development, Part three: field 9 "the specification itself, as canonical text") | a bake and the specification's words | inline, as the bake's media content, under the Development MIR's spec hash | traced; to become a Text act named by id (the ledger, 27 November, 14:47 to 14:52: "It’s si liar to what we have done to agreements, the agreement act point to the text act, no?" and "I think it’s good. Why bake a spec again if it is available out there. A change to it warrants a new bake, no?") |
| 4 | A vow (Envelopes type 5, field 0: "its words: what is vowed, existing or to come, canonical text") | the vow and its words | inline | traced; its own words, no Text act |
| 5 | A name act (Identity type 4, field 0: "the name") | an identity and its name | inline; "A name resolves only if the identity signs it" (Identity, Tasks) | traced; an identity's word about itself |
| 6 | A specification's `type-def` (Development field 3: `[type, name, payload-schema]`) | a type and its name and schema | inline; discovery only | traced |
| 7 | Address hints (Identity `home` `[operator, hint]`, routes `hints`, a bake's field 6) | an identity or a bake and where to look | inline text; "hints guide, never decide" (Identity, "Written for people"; Envelopes rule 6) | traced |
| 8 | A Statement's `content` (draft 26, §4.3: "what is stated, by fingerprint or inline as the kind says") | a K7 kind and what it states | inline or by fingerprint, as a cMIP says | traced; optional, a cMIP's |
| 9 | A Text act's `refs` (Text rule 14: "the acts or web resources it responds to or mentions") | a text and the acts it mentions | the text names the act; "look at this" (Envelopes rule 20) | traced; the reverse direction, a hint |
| 10 | A Text act's `objects`, two cases (Text rule 14: `[grantor, grant]`, `[collective, decision]`) | a text and the grant or decision it acts under | the text names the act it acts under | traced; the text is for the identity, not the identity's text |
| 11 | A Money act's purpose (receipt field 5 `fulfils`, claim field 4; tag fields 0 and 1; obligation field 4; release field 0) | a payment and what it follows | an act id, never words; a text is reached only through what is named (a tag names a bake or a publication; draft 26 5.13.2: "A payment to a work names the Terms of the work agreement it read; how a settlement carries that name is for the layer that gives the settlement") | traced; indirect, and its Money field is open |
| 12 | An envelope's compulsory text (his words, 29 November, 01:11: "we can assume the first step was publishing the envelope, with obligatory text act with matching header") | a bake and a Text act | no field in Envelopes draft 12: a bake's payload has no text and names no act; fields 7 and 8 are reserved | traced to his words only; **no rule** |
| 13 | A client's pairing before signing (Development rule 13: a client "shows the specification's creator and enough of its hash to tell it apart"; Text rule 6, "What you sign is what you saw") | a person and the bytes a rule computes | shown by the client, written nowhere | traced; conformance, no act |
| 14 | Negotiation messages, "an Agreements act carrying text" (the MICS, version 37, "Disputes") | two sides and their talk | an Agreements act type of draft 24 | traced to the MICS; draft 26 has none; not counted |

**(counted)** Of the fourteen rows: places where an act names a Text act as its compulsory text, by rule, **1** (row 1), plus **1** reached through it (row 2); texts carried inline, their own, **4** (rows 3 to 6), one of them (row 3) decided to become a Text act; hints, optional content and a text's own namings, **4** (rows 7 to 10); an indirect reach with no words of its own, **1** (row 11, Money); a link that exists only in his words, **1** (row 12); a client's pairing with no act, **1** (row 13); a draft 24 act not counted, **1** (row 14). So **the header lives today in one place made by a rule, Terms and their words; in one place to come, a specification and its words; and in a third his walk asks for, an envelope and its words.**

## 3. The test, field by field

**How the test was run** (inferred, 85). For (a), I asked: would a person who is about to rely on this act (sign it, pay it, accept what it delivers, follow it) decide otherwise if this value were other than it is? For (b), I asked: which byte of which act is the line written from? Every field is a byte of the act it sits in, so (b) is answered "yes, this field" for every row; that is a fact about the test, said in 3.9. Three answers: **passes** (both); **fails (a)**; **fails (b)**. A number out of 100 follows each pass that is not plain; unmarked passes and fails are at 80 or above.

### 3.1 The shared fields (18, the signature and the payload)

| Field | (a) | (b): the byte | Result |
|---|---|---|---|
| `signer` | yes: who signed is the first thing a person relies on | outside 0 | **passes** |
| `binding` | no: which key event bound the key is the verifier's (Identity rule 5) | outside 1 | fails (a) |
| inside commitment | no | outside 2 | fails (a) |
| locked hash | no | outside 3 | fails (a) |
| nonce | no | outside 4 | fails (a) |
| content key | no, as bytes; whether the act is public is decided on (a buyer of a locked file relies on the media key being absent) | outside 5 | fails (a); its presence or absence passes as a yes or no (3.9) |
| `to` | yes: to whom it is addressed (a recipient relies on being named; Envelopes rule 11) | outside 6 | **passes** |
| `spec` | yes: under which specification; his "cMIP( by title and hash)" | inside 0 | **passes** |
| `type` | yes: what kind of act it is (a Terms act, a tag, a bake) | inside 1 | **passes** |
| `prev` | no: the signer's sequence is the verifier's (Envelopes rule 13) | inside 2 | fails (a) |
| `objects` | yes where the act's meaning is the chain it stands on: a vow's version, a text under a grant or a decision, a tag's `[first, previous]`; no elsewhere | inside 3 | **passes** for such acts (60) |
| payload | the container; its fields are tested per type | inside 4 | not tested |
| position | no | inside 5 | fails (a) |
| running summary | no | inside 6 | fails (a) |
| `acks` | yes where the act's purpose is the reliance: a witness act, a buyer's claim acknowledging a record; no elsewhere | inside 7 | **passes** for such acts (60) |
| `refs` | no: "look at this", never deciding (Envelopes rule 20); one exception, the buyer's citation of the tag a route pays for (Money rule 24) | inside 8 | fails (a); the exception is noted in 3.9 |
| `hint` | no: "never load-bearing" (Envelopes rule 6) | inside 9 | fails (a) |
| salt | no | inside 10 | fails (a) |
| signature `[scheme, key, sig]` | no: the verifier's | | fails (a), not counted |

Shared: **6 pass, 11 fail (a), 1 not tested** (counted).

### 3.2 Identity (41)

| Act | Field | (a) | Result |
|---|---|---|---|
| Genesis | signing key | no: a person relies on the identity hash, never a key | fails (a) |
| | chain-key commitment | no | fails (a) |
| | homes | no as a decision; where the identity lives is a pointer a client follows, never a thing decided on (Identity, "Where an identity lives": "hints guide, never decide") | fails (a); a pointer, noted in 3.9 |
| | home rule | no | fails (a) |
| | declarations | yes for Money's kinds: "The vault is public, so a payer's client MUST check it and pay where the rules say." (Money rule 3); "A payer's client MUST read the payee's clock before paying, as it reads the vault (rule 3)." (rule 29) | **passes** (70): the Money parts are tested in 3.5 |
| | audit | no | fails (a) |
| Rotation | previous chain act | no | fails (a) |
| | position | no | fails (a) |
| | new signing key | no | fails (a) |
| | next chain-key commitment | no | fails (a) |
| | kept tips | no: the verifier's | fails (a) |
| | disowned | no: a verdict's input, not a decision of one relying | fails (a) |
| | homes | no | fails (a) |
| | home rule | no | fails (a) |
| | declarations | as genesis | **passes** (70) |
| | successor | yes: who succeeds the identity, which a person deciding to follow or deal with relies on ("Clients show it as declared until it is confirmed", Identity section 8) | **passes** |
| | audit | no | fails (a) |
| | homeless flag | no | fails (a) |
| | closure flag | no | fails (a) |
| Receipt | all four | no: a home's evidence, the verifier's | fails (a) × 4 |
| Routes | version, previous | no | fails (a) × 2 |
| | routes | no as a decision; where to deliver is a pointer | fails (a) |
| Name | the name | yes: a person decides on a name they see; that is the lookalike risk (Text rule 5) | **passes** |
| | naming cMIP | yes, weakly: under which naming scheme | **passes** (55) |
| Link claim | the other side | yes: which outside account is the same entity, relied on for signing in (Identity rule 16: "A link gives no authority") | **passes** (65) |
| | proof | no | fails (a) |
| Log summary | size, root, previous | no | fails (a) × 3 |
| Objection | the identity | no | fails (a) |
| Absence statement | the home, the last summary | no | fails (a) × 2 |
| Escape endorsement | abandoned rotations | no | fails (a) |
| Chain signature | previous, position, commitment | no | fails (a) × 3 |
| | the act it signs | no: what a chain signature places is the verifier's reading (Agreements); a person relies on the act placed, not on the placing | fails (a) (60) |

Identity: **6 pass, 35 fail (a)** (counted). The witness act's meaning passes under `acks` (3.1); the name withdrawal's, the link confirmation's and termination's, and the cosignature's sit in `objects` and fail (a) as evidence the verifier reads.

### 3.3 Text (2)

| Field | (a) | Result |
|---|---|---|
| the text | yes: the words are what a person relies on; the header cannot carry them whole, so the line is the Text act's id (a pointer) and the words are what the header is on | **passes**, as a pointer |
| format | no: "Plain text, always" (rule 3); "before signing, the plain text is always available" (rule 6) | fails (a) |

Text: **1 pass, 1 fail (a)** (counted).

### 3.4 Envelopes' own types (15)

| Act | Field | (a) | Result |
|---|---|---|---|
| Bake | media spec | yes: what kind of media is sold (a film, a text, a stream) | **passes** (70) |
| | work hash | yes: what the buyer gets; "A client MUST check unlocked media against the work hash before treating a purchase as delivered" (rule 21) | **passes**, as a pointer (`mwork`) |
| | locked bytes hash | no | fails (a) |
| | size | yes, weakly: how big the media is | **passes** (55) |
| | nonce | no | fails (a) |
| | media content key | no as bytes; present means public media | fails (a) |
| | where fetched | no: hints | fails (a) |
| Key delivery | the act or bake it opens | yes: which thing this key opens | **passes** |
| | the key | no | fails (a) |
| | media flag | no | fails (a) |
| Encryption key | version, previous, key | no | fails (a) × 3 |
| Vow | its words | yes: what is promised | **passes**, as a pointer to the vow's id and a statement of its words |
| | `[cMIP, params]` | yes: in what cMIP's terms the promise is read | **passes** |

Envelopes: **6 pass, 9 fail (a)** (counted).

### 3.5 Money (43)

| Act | Field | (a) | Result |
|---|---|---|---|
| Payee pointer | payee | yes: whose money it is (it is also the signer) | **passes** |
| | version, previous | no | fails (a) × 2 |
| | rails | yes, weakly: whether a payer can pay on a rail it has; the address bytes no | **passes** (60), as the modules' hashes |
| Vault | unit | yes: which units can be paid | **passes** (60) |
| | rail module | yes, weakly | **passes** (60) |
| | source | no | fails (a) |
| | limit | yes: Money rule 3, in short: "a payment above it goes to the vault, and a unit the vault does not cover cannot be paid to the flow at all" | **passes** |
| Clock | main, backup | yes: "A payer's client MUST read the payee's clock before paying, as it reads the vault (rule 3)." (rule 29) | **passes** × 2 |
| Obligation | debtor | yes (the signer) | **passes** |
| | creditor | yes | **passes** |
| | amount | yes: his "Unit" and "Price" | **passes** |
| | creditor's pointer act | no: "informative only" (field 3) | fails (a) |
| | agreement or publication | yes: under what it is owed | **passes**, as a pointer |
| Receipt | rail | yes, weakly: which rail carried it | **passes** (55) |
| | proof | no | fails (a) |
| | payer | yes: who paid, or a gift (rule 11) | **passes** |
| | payee | yes | **passes** |
| | amount | yes | **passes** |
| | fulfils | yes: what the payment is for; his "payment pipeline" | **passes**, as a pointer |
| | previous hop's receipt | no: route mechanics (rule 24) | fails (a) |
| | forward | yes, weakly: a conversion service's next payee, amount and agreement | **passes** (55) |
| | batch | no | fails (a) |
| | purchase | yes: whose shares it pays, at which version (rule 18) | **passes** (65), as a pointer |
| Claim | rail | yes, weakly | **passes** (55) |
| | proof | no | fails (a) |
| | payee | yes | **passes** |
| | amount | yes | **passes** |
| | fulfils | yes | **passes**, as a pointer |
| | the receipt disagreed with | no | fails (a) |
| | referral | yes: the payer signs who led them (rule 20) | **passes** |
| | refund rail | yes: where money comes back (rule 17) | **passes** |
| | purchase | yes, as information | **passes** (65) |
| | previous hop's receipt | no | fails (a) |
| Creditor's release | the obligation | yes: which debt is forgiven | **passes**, as a pointer |
| | what was taken instead | no: "for the record… never checked" | fails (a) |
| Price tag | the bake | yes: what is priced | **passes**, as a pointer |
| | the publication | yes | **passes**, as a pointer |
| | version, previous | no | fails (a) × 2 |
| | price | yes: his "Price"; absent, withdrawn | **passes** |
| | payee | yes: whom a payment of it goes to | **passes** |

Money: **30 pass, 13 fail (a)** (counted).

### 3.6 Agreements, draft 26 (29)

| Act | Field | (a) | Result |
|---|---|---|---|
| Terms | `parties` | yes: his "Authors/known signees"; who is in the agreement, and which spots | **passes** |
| | `authors` | yes: whose words these are (5.3.2: "The authors are the parties who bear the failure of the words to mean one thing") | **passes** |
| | `body` | yes: which words, and which cMIP reads them | **passes**: the Text act id as a pointer, the K1 socket as a pointer |
| | `relies_on` | yes, weakly: what the Terms rest on | **passes** (55), as pointers |
| | `closing_pointer` | yes: which agreement these Terms say is no longer valid (his 28 November, 09:08: "this act is not valid anymore, however, we want the users of this next act to know that it once existed. No more, no less.") | **passes**, as a pointer |
| | `in_force` (K2) | yes: what completes the Terms | **passes**, as a pointer |
| | `powers` | yes: who may act in my name and by what rule | **passes**, as pointers with their sorts |
| | `keeper` and its K9 socket | yes: the stated where; his "Pointers? Acts and relays." and "Which needs to be in the header" | **passes**, as pointers to relays and to a cMIP |
| | `clock` | yes: "An act cannot name a clock without itself being anchored to it." (28 November, 10:19) | **passes**, as a pointer |
| | `receiver` | yes, weakly: who receives for the agreement (the audit's question 3 moves it to Money) | **passes** (55) |
| | `envelope` | yes: which baked work these Terms are for; his purchase walk | **passes**, as a pointer |
| | `envelope_at` | no: which act of the envelope's chain was relied on is Envelopes' rules' (§4.2) | fails (a) (60) |
| | `condition` (K4) | yes: how it ends; "the venue reads it before signing" (the MOR lead, 29 November, 01:21 to 01:29, his answer "I just want to be sure it can be done, the how does not interest the core.") | **passes**, as a pointer |
| | `control` (K6) | yes: his "The payment does not exist, but the payment pipeline and its conditions does." | **passes**, as a pointer |
| | `calls` | no, weakly: report mechanics; the report block is the MICS's and not yet written | fails (a) (55) |
| | `data` (K8) | yes, weakly: who may read my data beyond the leg, which a signer agrees to (5.11.6) | **passes** (55) |
| | `previous` | no | fails (a) |
| Statement | `agreement` | yes: which agreement (the same act as `terms`) | **passes** (60), a duplicate pointer |
| | `terms` | yes: which Terms I assent to, cancel, contest or resolve within | **passes**, as a pointer |
| | `kind` | yes: what I am doing | **passes** |
| | `content` | yes where the kind says: what is stated | **passes** (60) |
| | `for` | yes: in whose name; "No, Ana took the risk, she bears the responsability." (27 November, 16:53) | **passes** |
| | `under` | yes: which Terms give the power | **passes**, as a pointer |
| | `previous` | no | fails (a) |
| | `answers` | no, weakly: a reply's target, read by cMIPs that read replies | fails (a) (50) |
| | `relies_on` | yes, weakly | **passes** (55) |
| | `settlement` | yes: which payment this act is tied to | **passes**, as a pointer |
| | `resolves` | no, weakly: the fork's tips are the mechanics | fails (a) (55) |
| | `continues` | yes: which tip goes on | **passes** (60) |

Agreements: **23 pass, 6 fail (a)** (counted).

### 3.7 Development (14)

| Field | (a) | Result |
|---|---|---|
| kind | yes: a cMIP, a Module, a unit… | **passes** |
| creator | yes: his "Authors"; Development rule 13 shows "the specification's creator and enough of its hash" | **passes** |
| tasks it fills | yes: his "Sockets employed?" and "Module" | **passes**, as pointers `[mir, task]` |
| act types | no: "discovery only" | fails (a) |
| dependencies | no: "discovery only" | fails (a) |
| implements | yes: which cMIP a Module serves (a rail Module under a payment cMIP) | **passes** (65), as a pointer |
| verification rules | no: the verifier's | fails (a) |
| fee | yes: a person choosing a cMIP reads it ("The rate is informative", rule 14) | **passes** (60) |
| predecessor | yes: what it replaces; "A client that suggests successors to its users MUST show when the successor's creator differs" (rule 25) | **passes**, as a pointer |
| the text | yes: the specification itself; as a pointer, its hash is the spec hash; as a Text act, its id | **passes**, as a pointer |
| layers | no, weakly: whose approval a collective needs; read only where named as an extension | fails (a) (55) |
| rail kind | yes, weakly: request or push | **passes** (55) |
| checker | no: "serves discovery only" | fails (a) |
| binding | no: the verifier's (Money rule 11) | fails (a) |

Development: **8 pass, 6 fail (a)** (counted).

### 3.8 The result

| Layer | Fields | Pass | Fail (a) | Fail (b) | Not tested |
|---|---|---|---|---|---|
| Shared | 18 | 6 | 11 | 0 | 1 (the payload) |
| Identity | 41 | 6 | 35 | 0 | 0 |
| Text | 2 | 1 | 1 | 0 | 0 |
| Envelopes | 15 | 6 | 9 | 0 | 0 |
| Money | 43 | 30 | 13 | 0 | 0 |
| Agreements | 29 | 23 | 6 | 0 | 0 |
| Development | 14 | 8 | 6 | 0 | 0 |
| **All** | **162** | **80** | **81** | **0** | **1** |

**(counted)** 80 + 81 + 1 = 162. Of the 80 passes, 23 are marked below 70 (weak); 57 are plain.

### 3.9 Where the test strains

**(inferred, each with its number)**

1. **(b) is never failed by a field, because every field is a byte.** The test's second half does not sieve fields; it sieves *lines*: a line that is no field of any act is a line a hand wrote. So what fails (b) is a list of things people decide on with no byte behind them (80): a **title**; whether an act is **the latest** of its chain (a tag's, a pointer's, a routes act's); whether an agreement is **ended**, Terms are **valid** under their sockets, a filling **still applies**; whether a succession or a link is **confirmed**; whether Terms are **anchored**; what the **words mean** (a price stated in prose, a term in months); the **default** where a socket is empty (K2, K4, K9: "every known party", "every keeper named"); a **relay's address** (hints never decide); a **quantity** of a vow. Each is a verdict, an absence, or a reading, none a byte, and none can become one: "Missing act is always “I don’t know” my brain encounters such moments fairly often a question arrives, I consider it, and decide that I miss the data needed to reply." (27 November, 07:45)
2. **A field a person decides on with no byte: the title.** His list has it second. No act type of the six layers carries a title: not a Text act (words and a format), not a bake (a work hash and a media spec), not Terms (words by act id), not a specification (its whole text in field 9; its frozen first line is its name only at the freeze, Development rule 26). The nearest bytes: an identity's name act (Identity type 4, a name of an identity, not of an act), a vow's words, the first line of a Text act's words. A title is therefore the client's showing of the words, or a cMIP's field, never a header line written from bytes (85).
3. **Bytes nobody decides on are half the fields.** 81 of 162. They are the machinery: lock, commit, sequence, chain key, homes, receipts, proofs, versions. The test puts them all out, and that matches what he asked of the header ("pick a few fields", as relayed). The strain is only that "decides on" is my reading of each field's use; another reader might pass `binding` (a scoped key's act is judged by Agreements) or the vault's source. I put the border at "what a person would want to see before relying", and marked the close calls.
4. **Pointer or statement.** Of the 80 passes, 45 are pointers (act ids, hashes of cMIPs, roots, identity hashes used as names of things) and 35 are statements (a value a person reads: an amount, a kind, a name, a flag, a list of parties). The test does not tell them apart; the template must, since a pointer is checked by eye only as "the same string twice" and a statement is checked as "the same value twice", and the person's decision rests on the statements (80).
5. **The content key.** Its bytes fail (a), its presence passes: a buyer of a locked file decides on the media being locked. The test has no answer for "a field whose presence is the decision"; the template says "public" or "private" as a line written from the byte's presence (75).
6. **`refs` and Money rule 24.** The one place a reference decides something is the buyer's citation of the tag a route pays for ("The buyer is read from that citation alone"). The test says fail (a) for `refs` as a field and pass for that one use. A header on a claim could carry "cites: [tag]" from `refs`; the template leaves it to Money's own lines (65).
7. **Fields the lead's open question already moves.** `receiver`, `control`, `data`, `calls` pass or fail weakly here and are the audit's questions 1, 3 and 4 (pull request 392); he has answered 3 ("Yes, move it, no reason to be there. Be we need to be sure that there is something that connects them", 29 November, 01:03 to 01:04, read in the ledger as `receiver` and K6 moving to Money) and 4 ("If it is truly the same thing twice, it is not required."). The template keeps their lines where the field goes, and says so.
8. **A field that fails (a) as a value and passes as a pointer: homes and routes.** His list says "Pointers? Acts and relays."; the relayed line narrows it: only the keeper's header points to a relay. The test agrees: a person decides on the stated where of an agreement (it is "where the agreement shall be stored", his 27 November, 07:18 to 07:26 as the ledger has it: "Keepers (old “place”) gives the drafters of agreements a way to agree on where the agreement shall be stored"), and does not decide on an identity's homes when relying on its act (80).

## 4. His list against the survivors

His pieces, as he wrote them (27 November, 23:05): "Authors/known signees / Title / cMIP( by title and hash) / Sockets employed? / Pointers? Acts and relays. / If money is involved… / Unit / Price / Module / …"

| His piece | Fields it names (from section 3) | Passes? |
|---|---|---|
| Authors/known signees | the act's `signer` (shared); Terms `parties` and `authors`; a Statement's `for`; Money's payer, payee, debtor, creditor; Development's creator; a bake's uploader (its signer) | **all pass**. "Known signees" is draft 26's known parties: "The known parties of a version are the signers it names" (27 November, 16:44 to 16:46, his "Yes" to the lead's one rule) |
| Title | none: no act carries one (3.9, item 2) | **fails (b)**. The nearest bytes are a name act's name (an identity's), a vow's words, a text's first line |
| cMIP( by title and hash) | `spec` (shared); every socket of Terms (K1 to K9, by `[cmip, params]`); a Statement's K7 kind; a rail Module (Money field 0 of a receipt or claim; a pointer's rails; a vault entry); a vow's cMIP; a bake's media spec; Development's text (its hash is the spec hash) and implements | **the hash passes everywhere; the title fails (b)**. Development rule 13 already asks a client to show "the specification's creator and enough of its hash" |
| Sockets employed? | draft 26's nine sockets, each a field or an entry: `body`'s K1, `in_force` K2, each power's K3, `condition` K4, each role's K5, `control` K6, a Statement's `kind` K7, `data` K8, the socket beside `keeper` K9; Development's tasks (field 2) | **all pass** (K6, K8 weakly, pending the audit's questions) |
| Pointers? Acts and relays. | acts: `body`, `terms`, `agreement`, `under`, `closing_pointer`, `settlement`, `envelope`, `relies_on`, `continues`; Money's `fulfils`, a tag's bake or publication, an obligation's agreement, a release's obligation, a receipt's purchase; a key delivery's act; a chain signature's act (fails); `objects` and `acks` where they are the act's meaning. Relays: `keeper` (passes); homes, routes, a bake's field 6 (fail (a)) | **acts pass; of relays only the keeper passes**, as relayed: "Not all headers will point to a specific relay, but one used for keepers in agreements will." |
| If money is involved… | the presence of `control` (K6), a `settlement`, a tag, an obligation, a receipt or claim naming the Terms | **passes as pointers**; "the payment pipeline and its conditions" (23:15) are K6's cMIP and the Money acts it names |
| Unit | `amount`'s unit in an obligation, a receipt, a claim, a tag; a vault entry's unit | **the unit's hash passes; its human name fails (b)**: "a verifier reads only a unit's hash" (the MICS, "Units"); the symbol is in the unit specification's text (Development, "A unit (kind 2)") |
| Price | a tag's price (field 4); an amount in an obligation, a receipt, a claim | **passes in Money; no byte in Terms**: draft 26's Terms carry no amount; a price in Terms is in the words, read by K1 (3.9, item 1) |
| Module | a rail Module (Money receipt and claim field 0, pointer rails, vault entries); Development's implements (field 5); a bake's media module (field 0); a clock Module in Money's clock declaration | **passes** (weakly for the rail) |
| … | see below | |

**What passes that his list does not name** (counted, 21 groups): `to` (whom an act is addressed to); `type` (what kind of act); the `clock` of Terms and Money's clock declaration; the ending `condition` (K4); the `closing_pointer`; `for` and `under` (in whose name, under which Terms); the `envelope` the Terms are for; the `work hash` of a bake; what a payment `fulfils`; the `payer`, or a gift; the `refund rail`; the `referral`; the `purchase` version; a rotation's `successor`; a link's other side; a `name` and its cMIP; the vault's `limit`s; a specification's `predecessor`, `fee` and `kind`; a Statement's `kind` and `settlement`; a key delivery's act; a vow's words.

**What his list names that no byte answers** (counted, 2): a title; the unit's human name. And one half-answer: a price, which is a byte of Money and no byte of Terms.

## 5. The template

**In plain words.** One template, written once in the MICS. Every act takes its first seven lines; each layer's acts take the lines whose fields they carry and leave out the rest. A line is a **pointer** (an act id, an identity hash, a spec hash, a work hash, in the `mact`, `mid`, `mspec`, `mwork` forms of Identity's "Written for people") or a **statement** (a value a person reads: a number, a kind, a flag, a list of names). The header on a text is written by the tool that makes the text, from the act's bytes; the header on the act is the act's own fields shown in the same order. A person checks that the two agree, line by line. **The one line a header can never be written from bytes for is a title; the template has none.**

**What a client shows when the two headers differ** (inferred, 80, from "cannot lie on these. Verify yourself" and from the MOR lead's lean, in the note: "which wins when a header and an act's own fields differ (lean: the fields; the mismatch is the fault shown)"): the header on the act is the act's fields, so it cannot differ from them; what can differ is the header on the words. So the client shows both values on the line that differs, marks the act's value as the act's, says in plain words that the text's header does not match the act it claims to serve (a lie, or a broken tool), and by default signs nothing, pays nothing and delivers nothing under that text ("A client never signs, pays or accepts under a specification it does not implement", Envelopes rule 30's shape, applied to a text whose header fails: the same fail-closed habit, client conformance). It never picks one. Where a line is a pointer, the difference shows as two strings; where a statement, as two values.

### 5.1 The seven lines every act takes

| # | Line | Holds | Written from | Pointer or statement | Which acts | Where it is silent |
|---|---|---|---|---|---|---|
| H1 | **Act** | the act id of the act this text serves | the act's outside, hashed (`mact`) | pointer | every header on a text; on the act's side it is the act's computed id | a text that serves no act has none: it is words alone |
| H2 | **Signer** | the signer's identity | outside 0 (`mid`); a genesis: its own id | statement (who) | every act; a sealed container has none | a collective: the signer is a member, the collective is named in `objects` (H6) |
| H3 | **Specification and type** | the spec hash and the type number | inside 0 and 1 (`mspec`, a number) | pointer | every act | the specification's title (3.9, item 2): a client shows the spec text's first line beside it, labelled as the text's |
| H4 | **Text** | the Text act this act names as its words; or, where it names none, the act through which it reaches one, or "none" | Terms `body`'s act id; a specification's Text act once Development changes; for a Statement, `terms`; for a Money act, `fulfils`; for a tag, its bake or publication; for a key delivery, the act it opens | pointer | every act, by "The link is compulsory, how it is delivered, directly or indirectly may vary" (27 November, 23:19) | a bake, a genesis, a pointer, an encryption key, a routes act, a receipt, a log summary, a vow's genesis name nothing: the line reads "none" (section 6) |
| H5 | **Addressed to** | the recipients | outside 6 | statement (who) | addressed acts only: key deliveries, private acts, Money acts to counterparties | public acts leave it out |
| H6 | **Chain** | the chain(s) this act stands on and the act it follows | inside 3 | pointer | acts whose meaning rests on it: a vow's version, a tag's version `[first, previous]`, a text under a grant or a decision, a collective's acts; draft 26's acts carry none (encoding 3, E3) | an act with no `objects` leaves it out |
| H7 | **Relies on** | what this act acknowledges or relies on | inside 7 (`acks`); draft 26 `relies_on` | pointer | a witness act; a buyer's claim; Terms and Statements that rely | a reference (`refs`) is not a reliance and is left out, save Money rule 24's citation, carried under H20 |

### 5.2 Identity's lines

| # | Line | Holds | Written from | Pointer or statement | Which acts |
|---|---|---|---|---|---|
| H8 | **Name** | the name and its naming cMIP | name act fields 0 and 1 | statement, and a pointer | a name act |
| H9 | **Successor** | the identity that succeeds, and its protocol | rotation field 9 | statement (`mid`, or a protocol and identifier) | a rotation carrying one |
| H10 | **Linked to** | the other side of a link | link claim field 0 | statement | a link claim |
| H11 | **Declared** | the Money declarations: the vault's units, rail modules and limits; the clock's main and backup | genesis field 4, rotation field 8, for `[MONEY, 0]` and `[MONEY, 1]` | statement (limits) and pointers (modules, clock Modules) | a genesis or rotation carrying them |

Every other Identity field fails (a) and has no line: a header on a rotation carries H2, H3, H9 and H11, and nothing of its keys, homes, kept tips or flags.

### 5.3 Envelopes' lines

| # | Line | Holds | Written from | Pointer or statement | Which acts |
|---|---|---|---|---|---|
| H12 | **Media** | the media module | bake field 0 | pointer | a bake |
| H13 | **Work** | the work hash | bake field 1 (`mwork`) | pointer | a bake |
| H14 | **Size** | the media's size once unlocked | bake field 3 | statement | a bake |
| H15 | **Public or locked** | whether the act, or the media, is public | the presence of outside 5; of bake field 5 | statement (a yes or no) | every act; a bake for its media |
| H16 | **Opens** | the act or bake a key delivery opens | key delivery field 0 | pointer | a key delivery |
| H17 | **Vow** | the vow's words and the cMIP they are read in | vow fields 0 and 1 | statement, and a pointer | a vow |

### 5.4 Money's lines

| # | Line | Holds | Written from | Pointer or statement | Which acts |
|---|---|---|---|---|---|
| H18 | **Payee** | whom the money goes to | pointer field 0; obligation field 1 (creditor); receipt field 3; claim field 2; tag field 5 | statement (`mid`) | every Money act but a release |
| H19 | **Payer** | who paid or owes, or "a gift" | receipt field 2 (absent: a gift); obligation field 0; a claim's signer | statement | an obligation, a receipt, a claim |
| H20 | **Fulfils** | what the payment follows, or what the tag prices, or what an obligation arises from, or the obligation a release ends | receipt field 5; claim field 4 (and the tag cited in `refs` for a route's buyer, Money rule 24); tag field 0 or 1; obligation field 4; release field 0 | pointer | every Money act but a pointer |
| H21 | **Amount** | the unit's hash and the value | obligation field 2; receipt field 4; claim field 3; tag field 4 (absent: withdrawn) | statement (the value) and a pointer (the unit `mspec`) | an obligation, a receipt, a claim, a tag |
| H22 | **Rail** | the rail Module(s) | pointer field 3 (modules); receipt and claim field 0 | pointer | a pointer, a receipt, a claim |
| H23 | **Purchase** | the ownership agreement and the version whose shares are paid | receipt field 9; claim field 9 | pointer | a receipt or claim of a purchase |
| H24 | **Refund to** | where money owed back goes | claim field 7 | statement (a rail) | a claim |
| H25 | **Referral** | who led the payer here, and the evidence | claim field 6 | statement and a pointer | a claim |
| H26 | **Forward** | the next payee, the amount and the agreement passed on | receipt field 7 | statement and pointers | a conversion hop's receipt |

H11 (the vault's limits and the clock) is written under Identity, since the bytes sit there, and shown with a payee's Money lines.

### 5.5 Agreements' lines (draft 26)

| # | Line | Holds | Written from | Pointer or statement | Which acts |
|---|---|---|---|---|---|
| H27 | **Parties** | each party: a signer (`mid`); a spot (its sort and its K5 cMIP); an agreement (its root) | Terms `parties` | statement (the list), with pointers inside | Terms |
| H28 | **Authors** | which parties are the authors; the signer is one named or not (5.3.1) | Terms `authors` | statement | Terms |
| H29 | **Words read by** | the K1 cMIP and its parameters | Terms `body`'s socket (the words themselves are H4) | pointer | Terms |
| H30 | **Comes into force by** | the K2 cMIP, or "empty: every party named as a signer, by default" | Terms `in_force` | pointer; the default is a label, not a byte (3.9, item 1) | Terms |
| H31 | **Powers** | each power's sort and its K3 cMIP | Terms `powers` | statement (the sort) and pointers | Terms |
| H32 | **Keepers** | the keepers' identifiers, and the K9 cMIP, or "empty: every keeper named, by default" | Terms `keeper` and the socket beside it | pointers (to relays, and to a cMIP) | Terms. **The keepers' line**: see 5.8 |
| H33 | **Clock** | the clock's identifier | Terms `clock` | pointer | Terms |
| H34 | **Receiver** | who receives for the agreement: a party by position, or an agreement by root | Terms `receiver` | statement, or a pointer | Terms (or Money's, where the audit's question 3 moves it) |
| H35 | **Envelope** | the bake these Terms are for | Terms `envelope` (`envelope_at` fails (a) and has no line) | pointer | Terms |
| H36 | **Ends by** | the K4 cMIP, or "empty: every known party, by default" | Terms `condition` | pointer; the default a label | Terms |
| H37 | **Passes on by** | the K6 cMIP | Terms `control` | pointer | Terms (or Money's) |
| H38 | **Data beyond the leg** | the K8 cMIP, or "empty: one leg" | Terms `data` | pointer; the default a label | Terms (or the report block's) |
| H39 | **Closes** | the roots these Terms say are no longer valid and once existed | Terms `closing_pointer` | pointer | Terms |
| H40 | **Within** | the Terms a Statement is made within | Statement `terms` (and `agreement`, the same act) | pointer | Statement |
| H41 | **Kind** | assent, counter signature, contest, resolve, or a K7 cMIP | Statement `kind` | statement, or a pointer | Statement |
| H42 | **In the name of, under** | the person or agreement the act is made for, and the Terms that give the power | Statement `for` and `under` | statement (`mid` or a root) and a pointer | a Statement made under a power |
| H43 | **Settlement** | the payment's evidence this act is tied to | Statement `settlement` | pointer | a Statement carrying one |
| H44 | **Continues** | the tip a resolve continues | Statement `continues` | pointer | a resolve |
| H45 | **States** | what a K7 kind states, as its cMIP says | Statement `content` | as the kind says | a Statement of a K7 kind |

`previous`, `answers`, `resolves`, `calls` and `envelope_at` fail (a) and have no line.

### 5.6 Development's lines

| # | Line | Holds | Written from | Pointer or statement | Which acts |
|---|---|---|---|---|---|
| H46 | **Kind of specification** | cMIP, Module, unit, media type, MIR, scheme, the MICS document, a test suite, a MIP | content field 0 | statement | a specification's bake |
| H47 | **Creator** | the creator | content field 1 (`mid`) | statement | a specification with one |
| H48 | **Fills** | the tasks it fills, each `[mir, task]` | content field 2 | pointers | a cMIP filling a task |
| H49 | **Implements** | the cMIP or MIR a Module works under | content field 5 | pointer | a Module |
| H50 | **Replaces** | its predecessor | content field 8 | pointer | a specification naming one |
| H51 | **Fee** | the creator's stated fee | content field 7 | statement | a specification stating one |
| H52 | **Rail kind** | request or push | content field 11 | statement | a rail Module |

The specification's text is H4: today the bake's own content (its hash is the spec hash); once "A specification is a Text act, named by its id" is written, the Text act's id.

### 5.7 Same for every layer, or one layer's

**(counted)** Lines the same for every layer: H1 to H7 (seven). Lines of one layer: Identity 4 (H8 to H11), Envelopes 6 (H12 to H17), Money 9 (H18 to H26), Agreements 19 (H27 to H45), Development 7 (H46 to H52): 45 layer lines. In all, 52 lines, of which 5 carry a default label where a socket is empty (H30, H32, H36, H38, and H19's "a gift"), the one place a line is written from an absence (3.9, item 1).

### 5.8 The keepers' line

**(traced)** Draft 26, §4.2 `keeper`: "one keeper or several, each by its identifier as a relay, which Identity and Envelopes give; not a cMIP, and not a task (§3.4). Beside them, a socket (task K9): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3)". 5.8.1: "A keeper gives no order and vouches for nothing". 5.8.2: "an act counts for the agreement where it is at the where they state". K9's row (§6): "Is this act at enough of the keepers named?"; "a count or a set, never an order"; trust: "the keepers it counts; for a keeper service, that service; anyone can recompute what the keepers hold". His words: "To me this is what the keeper line does in agreements, it states a “where” in a way that can be leveraged to check that the “where” is not cheating." (28 November, 08:36); "Agreed, and there is a socket to lift it. (Which needs to be in the header)" (28 November, 00:00); "What decides if it’s two out of two or three out of two or just one. The agreement and the cMIP it uses" (27 November, 23:28).

**What the line carries** (inferred, 85): the keepers' identifiers, as the bytes have them (encoding 3's E6 leaves open what a keeper's identifier is the hash of: an identity hash, or 32 opaque bytes), and the K9 socket as `[cmip, params]`, or the label "every keeper named, by default" where the socket is empty. No address: "a pointer to a relay is a hint, never a proof, and carries no address" (the MOR lead's note, the lead's line).

**What a client does with it** (inferred, 80), given that following it is not the check:

1. It compares the line on the words' header with the line on the Terms: the same identifiers, the same socket. That is the check. A text saying "kept at three relays, two suffice" over Terms naming two keepers and an empty socket shows a mismatch on this line.
2. It may then fetch the agreement's acts from the keepers named, since that is where the Terms say they are (5.8.1, "the stated where"), and build the view the person acts on from what is there; that is the client's ordinary work and the verifier's 5.8.2 and 5.8.3 answers ("not shown", "unchecked", naming the keepers that do not hold the act), not the header's check, and the header does not become a proof by it.
3. It never reads an order from a keeper (5.8.4), and shows a keeper service's answer, where the socket names one, as that service's (5.8.3).

## 6. The compulsory link to text

**(traced)** "One link to force that could be worth it. Link to text. Text being the universal layer with identity it ties it all to the two." and "The link is compulsory, how it is delivered, directly or indirectly may vary" (27 November, 23:18 to 23:19). The MOR lead's reading of 23:18, in the note, marked as the lead's and "to check": "The one forced link is to a Text act. Forced directly only on acts that ask someone to rely on them (Terms, a cMIP, an offer); every other act reaches a text through its knots (a counter signature names Terms, which name their words). Read so, it is one guarantee: every chain of references ends at words a person can read, signed by an identity."

**Checking that reading, act type by act type** (counted over the 31 types of section 1 and the two declarations):

| Layer | Act | Reaches a Text act | How |
|---|---|---|---|
| Identity | Genesis (a person's) | no | names nothing but keys and homes |
| | Genesis (a collective's) | indirectly, three steps | its declaration names the founding Terms (Identity rule 1: "an Agreements declaration of kind 0"), which name their words in `body` |
| | Rotation, receipt, routes, log summary, cosignature, objection, absence statement, escape endorsement, chain signature, link confirmation, link termination, name withdrawal | no | name key events, homes, summaries, other Identity acts |
| | Name | no | its name is inline; it names a naming cMIP (a specification, whose text is inline today) |
| | Link claim | no | names an outside account |
| | Witness | only where the act it relies on is a text, or names one | through `acks` |
| Text | Text act | it is the text | |
| Envelopes | Bake | no | names a media module (a specification); no field names a text or an act |
| | Key delivery | only where the act it opens is a text | field 0 |
| | Encryption key | no | |
| | Vow | no Text act; its words are inline | field 0; its cMIP is a specification |
| Money | Payee pointer | no | |
| | Vault, clock (declarations) | no | |
| | Obligation | where field 4 names an agreement: through its Terms to `body` (draft 26) or its publication (draft 24); an IOU (field 4 absent) reaches none | two steps |
| | Receipt, claim | where `fulfils` names a tag under a publication (draft 24) or, as draft 26 5.13.2 asks, the Terms it read: through them to `body`; a tip to a pointer, a payment of a bare bake's tag, a payment to a vault reaches none | two or three steps |
| | Creditor's release | through the obligation it ends, where that names an agreement | three steps |
| | Price tag | on a bare bake: none; under a publication (draft 24): through it to its words; under draft 26 there is no publication for a tag to name | two steps, or none |
| Agreements | Terms | directly | `body` (5.2.2) |
| | Statement | one step | `terms`, then `body` |
| Development | a specification's bake | its words are inline (field 9), not a Text act; after the 27 November decision, it is or names a Text act | |

**(counted)** Of 31 act types: reach a Text act directly, 1 (Terms); by one step, 1 (Statement); by two or three steps where their fields name an agreement, 4 (obligation, receipt, claim, release, with a tag under a publication as a fifth under draft 24); through a genesis's declaration, 1 (a collective's genesis); only where what they name happens to be a text, 2 (witness, key delivery); by no route in the texts as they stand, 20 (a person's genesis, rotation, receipt, routes, name, name withdrawal, link claim, confirmation and termination, log summary, cosignature, objection, absence statement, escape endorsement, chain signature, bake, encryption key, vow, payee pointer, price tag on a bare bake), the two declarations beside them. **The lead's reading holds for the acts of an agreement and a purchase under one, and fails for two thirds of the act types** (inferred, 85): their chains of references end at keys, homes, media or a payee pointer, never at words.

**Which acts reach none** (counted): the 20 above. Of them, six are acts people rely on by his own walk and the texts: a **bake** (bought), a **vow** (sold), a **price tag on a bare bake** (paid), a **payee pointer** (paid), a **name** (read), a **link claim** (signed in with). Fourteen are Identity's machinery.

**What the template gives an act that names nothing outside itself** (inferred, 80): the seven common lines, with H4 reading "none", and its layer's statements (a bake's work hash, media and size; a vow's words; a pointer's payee and rails; a genesis's declarations). So the header says plainly that the act has no words; a person sees "Text: none" and relies on the act's own statements, or on words a later act supplies. Which raises the direction question his walk opened: "In this scenario, we can assume the first step was publishing the envelope, with obligatory text act with matching header… So, the words is not the first step" (29 November, 01:11). A Text act can name a bake only in `refs` (Text rule 14), a hint that never decides (Envelopes rule 20); a bake can name no text (Envelopes, "Bake"; fields 7 and 8 reserved). So for an envelope the link can run only from the words to the bake, by the words' header (H1 on the text names the bake), the bake's own header reading "Text: none". Whether that one-way link delivers what "The link is compulsory" asks, or whether a bake needs a field (a change to Envelopes, as fields 7 and 8 were once added and retired), is a question for him (section 9, batch two, question 4).

## 7. The scenarios

Each is walked as a client walks it. Ids are written as letters in brackets; no hash, key or address is written. Each header is shown as its lines; a line both headers carry is compared; where the template is silent, it is said. All inferred (75 to 85), on the texts cited.

### 7.1 His locked-file purchase

His words (29 November, 01:11): "Unlocking keys after payment is a service in itself. / But… one aspect is missing here, how it was setup… / Headers. / In this scenario, we can assume the first step was publishing the envelope, with obligatory text act with matching header. / Then, it needs to organize the sale, so it prepares an agreement to sell the access in partnership with payment specialist. (Known party) this agreement  points to money acts and the envelope act and both end up in is pts header of the compulsory text act. / So, the words is not the first step"

**The acts**, in his order:

1. **The bake [B]**: Sam uploads a locked file; its media key is absent (Envelopes, "Media": "For media on sale, the bake is public… but the media key is absent, and is delivered to each buyer").
2. **The envelope's words [WB]**: a Text act of Sam's describing the file; its header names [B]. (No rule asks for it; his walk does.)
3. **The agreement to sell [T]**: Terms signed by Sam (an author), naming Pay, a payment specialist, as a signer (a known party), and a role for the buyer (a spot, sort fits or future, with its K5 cMIP); `body` = [WT] with a K1 cMIP; `envelope` = [B], `envelope_at` = [B]; `receiver` = Pay (by position); `control` = the K6 cMIP of the payment pipeline; `condition` = a K4 cMIP; `in_force` = a K2 cMIP (required: "Terms that name a party by role MUST carry `in_force`", 5.4.2); `keeper` = [K1], [K2] with the K9 socket empty; `clock` = [C]. Pay's assent [AP] (a Statement, kind assent, `terms` [T]).
4. **The Money acts of the pipeline**, already published: Pay's payee pointer [P] (rails: a Lightning Module [LM]); Pay's vault and clock, declared in Pay's genesis or rotation. (A price tag cannot sit here: a tag names a bake, paid to its uploader unsplit, or a publication, which draft 26 has not; so the price lives in [WT]'s words and nowhere in [T]'s bytes.)
5. **The buyer's assent [AX]**: a Statement by the buyer (kind assent, `terms` [T]), filling the spot by the proof its K5 cMIP reads.
6. **The payment**: the buyer's claim [CL] (rail [LM], payee Pay, amount 10 in unit [U], `fulfils` [T] as 5.13.2 asks, though Money draft 14 gives `fulfils` no Terms act to name: "how a settlement carries that name is for the layer that gives the settlement"); Pay's receipt [R] (rail [LM], payer the buyer, payee Pay, amount 10 [U], `fulfils` [T]).
7. **The key delivery [D]**: Sam's, `to` the buyer, field 0 = [B], field 2 = true; "a service in itself", his words.

**The two headers the buyer compares before clicking**, on [WT] (written by Sam's tool from [T]'s bytes) and on [T] (its fields):

```
Header on the words [WT]              Header on the Terms [T]
H1  Act: [T]                          (the act's own id: [T])
H2  Signer: Sam                       Signer: Sam
H3  Spec/type: draft 26, Terms        Spec/type: draft 26, Terms
H4  Text: [WT]                        Text: [WT]  (body)
H15 Public                            Public
H27 Parties: Sam; Pay; a spot (fits, K5 [S5])   Parties: the same
H28 Authors: Sam                      Authors: Sam
H29 Words read by: [K1c]              Words read by: [K1c]
H30 Comes into force by: [K2c]        Comes into force by: [K2c]
H32 Keepers: [K1], [K2]; every keeper named, by default   Keepers: the same
H33 Clock: [C]                        Clock: [C]
H34 Receiver: Pay                     Receiver: Pay
H35 Envelope: [B]                     Envelope: [B]
H36 Ends by: [K4c]                    Ends by: [K4c]
H37 Passes on by: [K6c]               Passes on by: [K6c]
```

**What the person sees match**: that the words are about this agreement (H1), that Sam wrote it and Pay is in it (H2, H27, H28), that it is about file [B] (H35), that money goes to Pay (H34), by which pipeline (H37), kept where and ending how (H32, H36), on which clock (H33).

**Where a lie would show**: words saying "pay Sam directly" over a `receiver` of Pay (H34); words naming a cheaper file over `envelope` [B] (H35); words saying "two of three keepers" over an empty K9 socket (H32); words claiming the agreement ends on notice over a K4 cMIP that says otherwise (H36, by the cMIP's hash: the person cannot read what the hash does, only that it is the one the words name); words claiming a title Sam never wrote (no line: 3.9, item 2).

**The payment's two headers**, on the words of [T] again and on the claim [CL]:

```
Header on the words [WT]              Header on the claim [CL]
H34 Receiver: Pay                     H18 Payee: Pay
(no amount line in Terms)             H21 Amount: 10 [U]
H35 Envelope: [B]                     H20 Fulfils: [T]
H37 Passes on by: [K6c]               H22 Rail: [LM]
```

The person checks that Pay is paid (H34 against H18) and that the payment names [T] (H20 against H1). **The template is silent on the price**: 10 [U] is a byte of the claim and of the receipt, and no byte of [T]; the words say "10", and the person compares the claim's H21 with the words by eye, which the grammar never does ("The grammar does not read them; the body's cMIP does", draft 26, §3.1). It is silent on whether [P] is Pay's latest pointer and whether the lock change rule protects the payment (Money rules 17 and 29: verdicts, not fields), and on the key release after payment, which is Sam's later act [D]: its header (H1 [D], H2 Sam, H5 to the buyer, H16 Opens [B]) matches the words' promise only by eye.

**The envelope's header**, on [WB] and on [B]: H1 [B] against [B]'s id; H2 Sam; H12 media; H13 the work hash; H14 size; H15 locked; [B]'s H4 reads "none". The words' header points at the bake; the bake points at nothing (section 6). The lie that would show: words describing another file over H13.

### 7.2 A cMIP and its specification

Today: a cMIP is a bake [S] by its creator Dev, media spec the Development MIR, content `{kind 0, creator Dev, tasks [[AGREEMENTS, 4]], text …}`; its spec hash is of the content. There is one act and one text, the text inside the act; a header on the bake carries H2 Dev, H3 Envelopes bake, H12 Development, H13 the content's work hash, H46 cMIP, H47 Dev, H48 fills [AGREEMENTS, 4]; H4 reads "its own text". Nothing to compare: one act.

After "A specification is a Text act, named by its id" (27 November, 14:47 to 14:52): a Text act [X] holds the specification's words, and a Development act [SP] (its fields for the rewrite) names [X] and the task it fills. The two headers:

```
Header on the words [X]               Header on the specification act [SP]
H1  Act: [SP]                         (its id: [SP])
H2  Signer: Dev                       Signer: Dev
H3  Spec/type: Development, (type)    the same
H4  Text: [X]                         Text: [X]
H46 Kind: cMIP                        Kind: cMIP
H47 Creator: Dev                      Creator: Dev
H48 Fills: [AGREEMENTS, K4]           Fills: [AGREEMENTS, K4]
H50 Replaces: [S0]                    Replaces: [S0]
```

**Match**: who wrote it, which task it plugs into, what it replaces. **A lie would show** where the words claim to fill the ending condition (K4) and the act's field says a power's rule (K3), or where the words claim Dev and the act is signed by another ("a creator named by a specification it never uploaded… is shown as unclaimed", the MICS, "Development"). **Silent**: what the cMIP needs (a clock, a keeper), which 5.8.6 reads "in the form Development fixes (§7)", a form not yet fixed (draft 26, §7; encoding 3, open item 11); and the specification's title, which is its words' first line.

### 7.3 An agreement acting as a party in another

A band's Terms [A] (parties Ana, Ben, Cy; `condition` [K4a]; `powers`: assent by rule [R]). A venue's Terms [V] (parties: Venue, a signer and author; the agreement [A] by its root). [A] signs [V] by a Statement [SA]: `agreement` [V], `terms` [V], `kind` assent, `for` = [A] by root, `under` = [A] (5.1.2: "An act is signed by an agreement x when its `for` names x, by its root; its `under` names x's Terms… which give a power for acts of that kind").

```
Header on the venue's words [WV]      Header on [V]
H1  Act: [V]                          [V]
H2  Signer: Venue                     Signer: Venue
H4  Text: [WV]                        Text: [WV]
H27 Parties: Venue; agreement [A]     Parties: Venue; agreement [A]
H36 Ends by: [K4v]                    Ends by: [K4v]

Header on the band's assent [SA]
H1  Act: [SA]; H2 Signer: Ana (who signed for the band)
H40 Within: [V]
H41 Kind: assent
H42 In the name of: [A], under: [A]
```

**Match**: the venue's person sees that the band is in [V] as an agreement, by its root, not as three people (H27), and that the assent is made in [A]'s name under [A]'s Terms (H42). To know who the band is, they open [A]'s header: H27 Ana, Ben, Cy; H36 Ends by [K4a]: "the venue reads it before signing B and signs only where A's own condition says it cannot end while a party to an open agreement" (the MOR lead, 29 November, 01:21 to 01:29, to his "I just want to be sure it can be done, the how does not interest the core."). **A lie would show** where the words of [V] name "Ana, Ben and Cy" as parties while [V]'s bytes name the root [A] (H27), or where [SA]'s `under` names other Terms than [A] (H42: "an act made for an agreement under any other Terms is not that agreement's signature", 5.1.2). **Silent**: whether [K4a] in fact protects the venue, a cMIP's reading; the words of [A] say it, and the header carries only the cMIP's hash.

### 7.4 An act that names a clock

Terms [T] with `clock` = [C] and words saying "for one month". "An act cannot name a clock without itself being anchored to it." (28 November, 10:19); "So an agreement that states a clock is provisional until anchored." (10:20).

```
Header on the words [WT]              Header on [T]
H33 Clock: [C]                        Clock: [C]
```

**Match**: the clock the words count on is the one the Terms name. **A lie would show** where the words speak of a month and [T] names no clock: the words' header, written from [T]'s bytes, reads "Clock: none" against words that count time, a mismatch the person sees without the grammar; the grammar's own answer comes only where a named cMIP declares it needs a clock (5.8.6: "Terms that do not supply what a cMIP they name… declares it needs (a clock, a keeper) are invalid"; "Where only the words show it… a verifier gives no answer of these grammar rules about that time"). **Silent**: the anchoring itself, which is "what the clock's layer gives as placing that act in time" (draft 26, §3.4), another layer's data and no field of [T] (§7: "How an act is anchored to a clock"); so the header cannot say "anchored", and the verifier's "not yet anchored" (5.8.5) stays the verifier's.

### 7.5 An agreement with three keepers and a K9 socket

Terms [T] with `keeper` = [K1], [K2], [K3] and the K9 socket = [K9c] with parameters "two of three"; words saying "kept at three relays; two suffice".

```
Header on the words [WT]              Header on [T]
H32 Keepers: [K1], [K2], [K3];        Keepers: [K1], [K2], [K3];
    rule: [K9c] (params …)                rule: [K9c] (params …)
```

**Match**: three identifiers and one cMIP, the same twice. **A lie would show** where the words say "two suffice" and the socket is empty (the header reads "every keeper named, by default": "If the terms stipulate two keepers, both keepers are needed. Sorry can’t do", 27 November, 16:44), or where the words name a fourth relay. **What the client does**: compares the line (the check); then fetches [T]'s acts from the three, since that is where the Terms say they are, and the verifier answers 5.8.2 and 5.8.3 ("not shown… names the keepers that do not hold it"; "unchecked" where one cannot be reached), none of which is the header's. **Silent**: what a keeper's identifier is the hash of (encoding 3, E6, open), so the line is bytes a person compares and cannot yet read as a name; and whether the keepers hold the acts, which no header can say.

## 8. Admission

**(traced)** The MICS, version 37, "Admission test": "Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no module may be able to break." And "Client conformance": "Rules that only the signer's own client can honour… are marked as conformance, not validity: no verifier can check them, and the text says so." Given: the header's form is the MICS's; its matching is the client's.

**For each line, where its form belongs** (inferred, 80):

| Lines | Form in the MICS | Form in a cMIP or a client's guide |
|---|---|---|
| H1 to H7 (every act) | yes: the seven lines, their order, which field each is written from, and the `mact`, `mid`, `mspec`, `mwork` forms of Identity's "Written for people" | how they are shown, the words beside them, a title shown from the words' first line |
| H8 to H11 (Identity) | yes: which field each is written from; the vault's and clock's parts | the naming cMIP's rendering of a name (task 2) |
| H12 to H17 (Envelopes) | yes | a media module's rendering of the media's kind |
| H18 to H26 (Money) | yes: the fields; the unit by hash | the unit's symbol and the rail's name, from their specifications' texts, labelled as such |
| H27 to H45 (Agreements) | yes for the fields draft 26 keeps; H34, H37, H38 follow their fields where the audit's questions 3 and 4 move them | each socket's cMIP's own words for what it does; a spot's sort's words (the audit sends the sorts to the K5 cMIP's parameters) |
| H46 to H52 (Development) | yes | a listing's titles and versions |
| the default labels (H19 "a gift", H30, H32, H36, H38 "by default") | the MICS says that an empty socket is shown as empty and that the default's name is a label, not a byte | the label's words |
| the matching, and what a client shows on a mismatch | one paragraph under "Client conformance", marked as conformance | the client's words and its fail-closed habit |

**Against the freeze test suite, version 37** (traced):

Steps that already do by hand what a header line would show:

- Development component "Signing what a rule computes: a split shown with its payouts before signing *(conformance)*" and Development rule 13 ("shows the specification's creator and enough of its hash"): H47 and H3.
- Scenario 7, step 7b: "Before signing the publication, every party's client showed the termination terms: the cMIP's creator and hash, the minimum term on the time reference, and a warning that no termination counts before it *(conformance)*.": H36 and H33, under draft 24's names.
- Money component "the wallet checks the vault" and rule 3 ("The vault is public, so a payer's client MUST check it and pay where the rules say."), rule 29 ("A payer's client MUST read the payee's clock before paying, as it reads the vault (rule 3)."): H11.
- Scenario 5, step 3a, and the Envelopes component on a reference naming its signer "followed by it to where the act is kept": a pointer carrying its signer, as H1 with H2.
- Scenario 2, step 4l: "the buyer's client signs a claim of the first hop… A's tag cited in its `refs` *(conformance)*": H20's citation under Money rule 24.
- The Text component "bidirectional controls shown visibly before signing terms *(conformance)*" and Text rule 6: the signing view the header would join.

Steps a header would change: **none of their verdicts** (the verifier never reads a header, as given). What would change is the list of conformance items: one new line under "Conformance versus validity" and one component under the MICS or Text ("a header written from bytes by the client that makes a text; two headers compared, line by line; a mismatch shown, never a validity rule; a title never a header line"), tested by inspecting the founding clients, as the suite tests "what you sign is what you saw". Scenario 1, step 7a's "The buyer's check (a strong SHOULD): before paying under a publication or a price tag that has since been replaced by a later version, the buyer's client warns" is the "latest" that fails (b) in 3.9: a header cannot carry it, and that step stays as it is, a client's check from the chain, not from a line.

**One more thing the suite shows** (traced): it tests Agreements draft 24 and `cmip-collective-control`, and MICS version 37 maps draft 24; draft 26 says of itself (§2) that "The MICS's current version, 37, was written for an earlier text of Agreements". So the header's MICS paragraph would be written into the MICS version that names draft 26, after the pass that applies the audit, which the ledger holds for the header ("the pass that applies them waits for the header", the MOR lead's reading, 29 November, 01:12).

## 9. Questions

Each with my lean; none decided here. The largest first in each batch.

### Batch one: for the MOR lead (form, bytes, where a rule sits)

1. **What is the header on the words, as bytes?** Three forms fit: (i) a new key in the Text act's payload, which breaks Text rule 14's closed map and changes `TEXT`'s hash; (ii) a companion act of the MICS's own type, as the report block is one act type for every layer (draft 26, §4.3: "A report… is one act type, defined once, in the MICS's report block"), naming the Text act and the act it serves; (iii) lines inside the canonical text itself, a convention on the words' first lines, read by eye and by K1. *Lean: (ii), 70. Text stays closed and universal; the header is bytes a tool writes, in one MICS form, and a text with no header is still a text. Against it: one more act per text; and (iii) is the plainest reading of his 23:00, "a standardized header that both the text and the cMIP have to contain".*
2. **Is there a header on the act at all, or is "the header on the act" the act's own fields shown in the template's order?** *Lean: the fields, 85. "One meaning, one encoding" (the suite, step 3.7v); a second copy of the fields inside the act would be a byte to lie with. The act side of the check is the client rendering the fields; the lead's lean in the note ("the fields; the mismatch is the fault shown") says the same.*
3. **Which lines are the MICS's and which a layer's?** *Lean: H1 to H7, the order, the pointer forms and the mismatch paragraph in the MICS's common conventions; each layer's lines in its MIR, in a short section naming the fields, as "Written for people" does for the forms; 75.*
4. **The empty socket's label.** A line written from an absence ("every known party, by default") is a line written from no byte. *Lean: the line is written as "empty", and the client adds the default's name as a label, in the MICS's words, marked "by default", 70; the ledger left the "by default" label undecided (28 November, 14:06: "The MOR lead's two other ways… are not decided").*
5. **Pointer forms.** Every pointer line in `mact`, `mid`, `mspec`, `mwork`; a cMIP's parameters by a hash over their encoded bytes; a keeper's identifier as encoding 3's E6 settles it. *Lean: yes, 80; the keeper's identifier is the codemeister's open item 7, and the header waits on it.*
6. **How a payment names the Terms it read** (draft 26, 5.13.2, open; Money draft 14 names publications). *Lean: `fulfils` (receipt field 5, claim field 4) names the Terms act's id, and the Money review writes "a payment names the Terms it read" as a rule, as the MOR lead's reading of 29 November, 01:03 to 01:04 has it, to check ("The Money review keeps 'a payment names the Terms it read' as a rule, so the connection never depends on a cMIP"); 70. Until then H20 and the purchase walk of 7.1 rest on an unwritten field.*
7. **The compulsory text of an envelope.** A bake names nothing; a text names a bake only in `refs`. *Lean: the words' header carries H1 = the bake (a companion act, question 1), the bake's H4 reads "none", and the link is one-way, said so; no new field on the bake; 60. The other way, a key on the bake for its words, reopens Envelopes' "The upload only stores".*
8. **A specification as a Text act: which act names the task it fills?** Field 2 is in the content map today. *Lean: a Development act type, written in the Development rewrite, whose header lines are H46 to H52 and whose H4 is the Text act; 75. Encoding 3's open item 11 (how a cMIP declares what it needs) is a field of that act too.*
9. **H1 on the act's side.** An act cannot carry its own id. *Lean: H1 is a line of the words' header only; the act's side shows its computed id; 90.*
10. **The unit's name.** H21 carries the unit's hash; the symbol is in the unit specification's text. *Lean: the client shows the symbol beside the hash, labelled as that specification's, and the line stays the hash; 80.*
11. **Where the matching rule sits.** *Lean: one paragraph in the MICS's "Client conformance", marked as conformance, and one component in the suite, tested by inspection; no MIR rule, no verifier; 85.*

### Batch two: for Nobody, allegedly (what belongs, what the header is for), one at a time

1. **Is the frame's test the right one?** Run as written, it passes 80 fields and fails 81, and it cannot fail any field on (b), since a field is a byte; what fails (b) are the things people want that no act carries: a title, "the latest", "ended", "valid", "anchored", "confirmed", what the words mean, a default. *Lean: keep the test as the sieve for lines, 70: a line is bytes or it is a hand's, which is what "cannot lie on these" needs; and say plainly, beside the header, that the verdicts and the meaning of the words are not lines and never will be, so nobody looks for them there. The other reading, that (a) should be "would notice if it lied" rather than "decides on", would pass more machinery (bindings, versions) and make the header longer than "a few fields".*
2. **Does the header carry a title?** No act has a byte for one. *Lean: no, 80; the client shows the words' first line, labelled as the words', and a naming cMIP may give an act a name as a cMIP's field, never a MICS line.*
3. **Is "Every act links to a text" compulsory for the acts that name nothing, or only for acts people rely on?** Two thirds of the act types reach no text by any route (section 6), fourteen of them Identity's machinery, six of them acts people pay for, read or sign in with (a bake, a vow, a bare bake's tag, a payee pointer, a name, a link claim). *Lean: compulsory for every act, delivered indirectly where it can be and "none" said plainly where it cannot, 60; the alternative, a text for every rotation and receipt, is words nobody reads.*
4. **The envelope's words: who names whom?** His walk puts the envelope first and its text with it; a text can only point at a bake, a bake at nothing. *Lean: the words name the bake, one way, 65; and if that is not enough, the change is to Envelopes, not to Text.*
5. **Does the header carry the price?** Terms carry no amount; Money's acts do; under draft 26 there is no publication for a tag to name. *Lean: the payment's header carries the amount (H21) and the Terms' header none; the words carry the price and K1 reads it; the person compares the claim's amount with the words by eye, 70. The question underneath, whether Terms should carry an amount as a field, is Money's and Agreements' together.*
6. **A mismatch: refuse or warn?** *Lean: refuse by default, show both values, mark the act's as the act's, 75: the header exists so a person need not trust the words; a warning a person can click past is the wall of terms again.*
7. **The twenty-one lines his list does not name** (section 4): `to`, the clock, the ending condition, the closing pointer, in whose name and under what, the envelope, the work hash, what a payment fulfils, the payer or a gift, the refund rail, the referral, the purchase version, a successor, a link, a name, the vault's limits, a predecessor and a fee, a Statement's kind and settlement. *Lean: all in, 70; a client may fold lines a person does not need for this act, the template cannot leave them out.*
8. **The receiver's line.** In his purchase, the line that protects the buyer is "money goes to Pay" (H34 against H18); the audit's question 3, which he answered, moves `receiver` to Money. *Lean: the line stays whichever layer the field goes to, written from that layer's byte, 80.*

*End of the report. The research window; a proposal; nothing here is decided.*
