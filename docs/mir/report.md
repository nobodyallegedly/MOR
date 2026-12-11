# The MIR, Envelopes' part: report of session E1

*The scribe's, 11 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 0503aab2 (I3's last commit). I3's report is in this file's history at 0503aab2, T1's at 2cf23c33, I2's at e92c7ab7, I1's at 1895b654. One session on Fable 5.1, alone; one stranger after it, a fresh Opus 5.5 that had seen neither draft 12, the ledger nor the prompt. Four commits: 8cb70d5a (the part and the waiting lines), 1bff41d3 (the companion's section 7), fbde671a (the check and the stranger), and this one (the report).*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

## In plain words

Envelopes is the shape every act is written in: a small outside a relay can read, a locked inside, and a signature. Its part of the MIR is now written, after Text's, from draft 12, by three moves and one addition. **Removed**, each on his line: the vow, the collective, the grant and the scoped key, the keeper's record, the seller's sentence in the theft section, and acknowledgement as reliance, with the field `acks` and its three rules, after checking that neither Agreements' draft 26 nor Money's draft 15 still uses it. **Taken out** to the companion: every reason, every example, the plain summaries and the freeze scenarios; the commentary that keeps a builder safe stays, marked *included commentary*, in four places. **Said once, in the frame's words**: no "clock", no "time", no "MICS", no "unknown"; draft 12's 35 uses of "invalid" are sorted into the frame's **invalid**, **not an Envelopes act** and **unchecked**. **The one addition**: how an act of this part finds its text. A bake names its Text act in a new field, number 9; a key delivery finds its text through the act it names; an encryption key finds none, read as an act of Identity's kind, which is to check. The field `for` is given a place in every act's inside, key 11, also to check. **Anchoring** is reworded with no clock: a proof that an act existed by a point, on a Module under the one anchoring cMIP; what a point is, the Module says. **Relays**: a keeper is a relay; the three verbs are the frame's; transport is not specified; the first hop is not the core's. The part is 7,857 words against draft 12's 10,075. The waiting lines of the frame, Identity's part and Text's part, 32 of them, are confirmed or corrected. Nothing is merged until both have read it.

## What was removed

Each with his line; the companion's 7.2 gives every sentence that went and the counts.

| Removed | His line (the ledger) | Count in draft 12 |
| --- | --- | --- |
| The vow (type 5), its section, its format, its row | "Yes, it is not an envelope. It’s agreement for a specific case. It’s a cMIP. But, we keep the contest, and we apply it to all agreements" ("The header's lines, one by one", 29 November) | "vow" 8 |
| The collective: sealing to members, `to` for a collective's act, its two chains, its bake, its line under `acks` | "That is gone. It was replaced by the concept of agreement as a party" ("Six layers; the collective is gone from Identity", 10 December) | "collective" 14 (the ground counted 7 mentions) |
| The grant (delegated key release) and the scoped key (the binding's comment) | "Agreed. Grants can be built with safer mechanics elsewhere" ("No one acts in a person's name", 2 December) | "grant" 1, "scoped" 1 |
| The keeper's record ("or a keeper recorded it") | gone with reliance; the research's finding that rule 34 "leans on a keeper's record that draft 26 no longer has" (6 December, to check) | "keeper" 1 |
| Acknowledgement as reliance: rules 17, 18, 19; inside key 7 `acks`; the witness act; "disputed, not void" | "Let,s be honest, this is truly a problem with agreements because they are the only acts that create obligations." and "Agreed. It”s the only layer that needs it." ("Disowning stays in Identity; relying moves to Agreements", 11 December) | "acks" 10, "witness" 6, "disputed" 2 |
| Section 13's seller sentence | the ground: "Agreements' and its cMIP's; out. The window itself stays, as a stated cost" (the lead's, to check) | 1 |
| Clock | "No such thing as a clock on MOR. There is anchoring." and "Humanity is yet to agree on the issue of date and time. I’d remove all mention of clock, where needed refer to anchored via the module or something similar" (2 December) | "clock" 14 (the ground counted 4) |
| Time | "Time is the cMIPs' business" (10 December): "But why in Mor documents? It explains cMIPs stuff" | "time" 9 (the ground counted 8): four "most of the time", four "one-time key", one "time references"; none a rule |
| MICS | "One document, the MIR" (9 December) | "MICS" 4 |
| The old nouns: publication, price tag, tip, buyer, claim, ownership, purchase; the relay transport cMIP and the relay market; the successor's prefix and the creator sentence | the frame's companion, §1, on his lines there; "transport is not specified, only how to specify transport is" (10 December) | "publication" 13, "price tag" 8, "tip" 8, "relay transport" 6, "relay market" 5 |

## What was taken out, and where

To the companion (7.3) or the record (draft 12 on main): "How to read this MIR", the four-part plan and the italic mark; "Words used" as a glossary (every word now bold where first used in §2); Part one's plain summary and "What a relay sees"; every italic reason beside a rule (the companion lists each); the format commentary (no associated data, the salt's reason, the stake-transfer example, X-Wing's "either half holds", why a key delivery cannot carry its own key, the zero nonce, `S(3)`); the reasoning's 21 bullets, by title; "Parameters" (now the part's §6); the tasks' reasoning; the freeze scenarios, walked on the part in the companion's 7.9 (21 bullets: 19 apply, 7 of them with a word changed; 2 gone, the delegated key release and the `acks` bullet, each with his line).

## What was kept because something rests on it

- **`acks`: not kept.** The ground's test came first: draft 26 at 3d887056 and Money 15 at 6fda2ee4 neither carry nor read `acks` (the grep's only hits in draft 26 are the word "lacks"; Money 15 has none). So `acks`, rules 17, 18 and 19 leave: "Rules 17, 18 and 19 are not written" at §4.6; "Inside key 7 is not written, and never reused" at §3. Identity's part kept `acks` twice for this pass to decide (the companion, 5.11): the one at a waiting line is dropped; the other is in a line not marked waiting and is left, listed below for I4. Text's §2 "Invalid" bullet still names `acks` and is not marked waiting: listed for Text's next pass.
- **The rules' numbers**, as draft 12 numbers them: Money 15 cites rules 9, 11, 14, 15, 23; Identity's part cites rules 1, 6, 12, 13, 17, 26 and three sections; the frame cites rules 1, 6, 7, 10, 13, 20, 25, 26, 30; draft 26 cites §2's list. A rule not written is named where it falls (17, 18, 19, 28, 32).
- **Rule 23**, the bare bake's rule, once, with its stated cost as included commentary: Money 15 cites it; the frame's companion §1 places it here.
- **Rule 13 and the running summary**, whole: Identity's §4.6 and its rotation check 7 rest on them.
- **The encryption key's chain and its "version"**: Identity's routes act reads the same way; "version" kept as the field's name and read as "a counter of new acts: nothing is updated".
- **The fork of the encryption key's chain**: "contested" given as **fork**, resolved as Identity resolves the routes chain's fork.
- **The window** (section 13): included commentary at §4.12, by the ground's line.
- **The reference's signer form** and its client-conformance paragraph: the first of the three checks turns on `refs`.
- **Anchoring's commitment sentence**: kept, marked to check, because Money 15's open parameter ("A payment commitment … carried on the rail … is one such way") rests on something of its kind and dropping it would change what the task accepts (question 5).
- **Rule 22 as "shown"**, a client's showing and no answer; rule 11's "ignored, and shown so" the same.

## Included commentary

Four places, each marked *Included commentary* in the part, by his test ("Commentary aimed at ensuring the core is used properly."):

1. §4.3, after rule 11: a recipient may show what it was given to anyone; a key once delivered can be delivered on or made public; nothing in the bytes can stop it (draft 12's rule 11 italic, its first half).
2. §4.7: content is found per identity and per route; a reader following many identities across several scopes reaches as many places; whatever gathers them is a relay's service or a cMIP's, above the core, "which can leave acts out and never fake them" (I1's 9, the route's stated cost, from his lines of 10 December).
3. §4.8, after rule 23: whoever uploads a bake, someone else's work included, receives the payments sent to it (draft 12's stated cost).
4. §4.12: the theft window: a thief holding the signing key can publish a new encryption key, and every private delivery until the owner rotates goes to the thief; the same window applies to the inbox route (section 13's first bullet, without the seller sentence).

## The waiting lines

32 lines marked "(waits on Envelopes)" at 0503aab2, each confirmed or corrected in place; nothing else of theirs touched (the check: 29 lines of the frame and the two parts differ from 0503aab2, every one of them a marked line). The companion's 7.10 gives each.

- **The frame, 14**: §2 seven (act, fingerprint, shape, type, public and private, the signer's line, hints) confirmed; §3 client conformance confirmed; §5's last bullet **corrected** (Envelopes' words out: "The words Development uses today for the same answers (unknown, pending, void, scoped) are not in this list; its part gives its answers in this list's words (waits on Development). Identity's, Text's and Envelopes' parts give their answers in this list's words."); §6 task 5 confirmed; §7 three (C5, relays' roles, trusted unless signed) confirmed; §9 the relay's identifier **corrected** ("Envelopes names every relay so: its operator's identity, and none of its own (Envelopes, rule 26)").
- **Identity's part, 15**: nine confirmed (§1; the kept tip's summary; encoding item 6; the act id; everyday check 1; rules 12 and 13's citations; rotation check 7); six **corrected**: `mkey`'s form → "Envelopes' `enc-key`"; `mwork` → "the hash of its complete plaintext" (draft 16 had "a file's bytes"); "The envelope"'s inside list → `acks` out, `for` in; the objects table's "it is no fork" → "a fork of that chain as Envelopes reads it (Envelopes, rule 15), which this part reads as normal" (flaw 2); the private link → "stored as private acts, their keys delivered in sealed containers"; rule 17's "encrypted as Envelopes defines" → "as Envelopes defines a private act".
- **Text's part, 3**: §1 and §2's "Fork" confirmed; rule 14 **corrected**: "(Envelopes, §3)" for the fields' shapes, and "A Text act carrying `acks` is **invalid**." removed.

## Draft 12's answer words

Draft 12's 26 uses of "invalid" in rules (35 in all), its "unknown" (21), "void", "contested", "pending", "disputed" and "inconsistent", each given in the frame's list; the companion's 7.6 is the table. In short:

- **invalid**: where the act's own bytes show it (rules 3, 5, 7, 8, 13; the encryption key's version and length).
- **not an Envelopes act**: bytes not in the shape or with a key the shape does not list (rule 1), nesting deeper than 128 levels (rule 2), a type this part does not define (2, 3, 5), a payload outside the formats, a bake with field 7 or 8. Draft 12 called all these "invalid". Rules 1 and 2 are the edge: the frame's §2 says such bytes are no act; nothing a verifier does changes (question 4).
- **not an act of that layer**: rule 30's "outside its format" for every other layer, said with the layer's name; for a cMIP's type, **stopped**: the frame's list names layers, and the part says "with the cMIP named (to check)" (question 3).
- **unchecked**: a scheme not implemented (rule 4); a specification not implemented (rule 30), naming it; content that is no specification, "to every verifier, naming that act"; a private act's inside (rule 10); position and summary where the line cannot be rebuilt (rule 13); the act a route runs through, not held or not opened (§3).
- **not valid**: an act of this part whose route reaches no text (the frame's §4; added to §2 after the stranger).
- **fork** for "contested"; **not valid** (Identity, rule 34) for "voids"; "disputed", "pending" not written (Agreements' alone; gone with the vow); "inconsistent" and "ignored and shown so" kept as a client's showing, no answer.
- A sealed container's "invalid" (rule 12, step 4): "delivers nothing", "fails this step": a container is not an act, so no answer word fits.

Stopped: 1 (the cMIP's name). Draft 12's rule 32 ("The one exception: a text's format") is dropped, the frame's reader rule 4 and Text's rules 3 and 4 covering it; the part says so where rule 32 falls.

## The link's form

The frame's §4: every act of Envelopes, Money, Agreements and Development MUST have a way to find its text, directly or through an act it names; his line, "The link is compulsory, how it is delivered, directly or indirectly may vary"; and "App prepares both acts, text goes first, envelope follows." The least form the part gives (§3):

- **Bake (type 0)**: a new payload field, `9 => hash ; text`, the act id of the bake's Text act. Fields 7 and 8 are never reused, so 9 is the next free number: the scribe's number, to check (question 1).
- **Key delivery (type 1)**: no field of its own; it finds its text through the act it names in field 0 (the bake, or the act whose key it carries) and that act's own route.
- **Encryption key (type 4)**: finds no text and carries no header lines, read as of Identity's kind (rule 8), as header 2 reads it ("none: read as Identity's, it finds no text"); against the frame's §4 MUST, to check (question 2).
- **The answers**: a route that reaches no text, **not valid**; a route through an act the verifier does not hold, or holds and cannot open, **unchecked** (the frame, §4).
- **`for`**: given a place in every act's inside, `? 11 => hash ; for` (key 7 is never reused; 8, 9 and 10 are taken): the scribe's number, to check (question 1). An act of Envelopes carrying `for` is answered **shown**, naming the agreement (the frame, §3).

## Anchoring

Task 11 at its number, reworded with no clock (§5): a cMIP accepts an act id, or a commitment an act determines under its specification (to check), and what its Module reads, handed to the Module's rule by the client as input (Development); it produces a proof that the act, or the act the commitment binds, existed by a point, with the fingerprint of the Module it is anchored on; it makes you trust the Module named and whatever that Module reads. "One anchoring cMIP fills task 11; what an act is anchored on is a Module under it, the anchoring Module (the lead's words, to check)." Two anchorings are compared only where their Module says they can be; what a point is, the Module's. "On a clock that counts blocks, the point is the block" is not kept: it says what a point is on one kind of Module. The task is a field of an act of a layer above (Agreements' Terms by `anchoring`); no act of Envelopes carries an anchoring field.

## Relays: kept and whose

Of draft 12's section 11, the part keeps what a verifier or a relay does by rule: rule 25 (untrusted; the three verbs, lodge, relay, fetch, the frame's), rule 26 (named by its operator's identity, none of its own; homes and keepers relays in particular roles, the relay at an inbox route in another), rule 27 (SHOULD check the signature and the locked hash; replace an unverifiable copy), rule 29 (storage and delivery policy the relay's own). Rule 28 is not written: a relay's statement of what it holds is no act of the core, and how a relay program states what it does is Development's part. Whose the rest is, said in §4.7: whether a relay accepts deliveries and passes acts on, the relays' own; spam control, metadata privacy and gossip, cMIPs'; the first hop from an identity to its home, not the core's, "an identity is shared with a pointer to its home, in a form that is a cMIP's"; how a client finds its key deliveries and containers, transport's, which is not specified (§6). A keeper is a relay in a role Agreements' part gives (§2).

## The three checks

Reported, not written (the companion's 7.8 in full).

1. **A link to a published client.** `refs` is enough: an act, by id or by id and signer, or a web address with the hash of what was there, and rule 20 reads it as "look at this". A community can point at a published client from any act with no change to Envelopes; what kind of thing is pointed at is the tag cMIP's, read from the referenced act.
2. **The outbox research's two.** (a) A reply to a public post does not "concern a counterparty" in §4.7 as written: the part says nothing either way, as draft 12 did ("as written, no"); question 7, for him. (b) A route per scope is written as a stated cost, included commentary in §4.7, from his lines of 10 December; the Dubsar note is below.
3. **The compromised-client audit.** F1: the media task's "for display or play" stands; nothing says what a media type may do. F2: the address-shaped fields are the bake's field 6 and the web `ref`; rule 6 now names field 6 among the hints, the one sentence that touches the finding. F9: the window at §4.12 as included commentary; Money's own statement at Money's rules 2 and 3 as the lead answered. F16 and point 4: no mark of the client; `hint` never load-bearing; the web reference's hash is what a reader checks by. No rule changed.

## Citations to change

- **Draft 26** (at 3d887056): §2's Envelopes line → the part's §3, §4.4, §4.5, §4.10; "(Development, task 11)" for anchoring, four times → "(Envelopes, task 11)"; the keeper "by its identifier as a relay, which Identity and Envelopes give" → "by its operator's identity (Envelopes, rule 26)"; `prev` "the layer below's" → "(Envelopes, §3, rule 13)"; `for` as "Money's own field until the MICS gives it as a field common to every layer" → the frame's §4 and inside key 11 (to check).
- **Money 15** (at 6fda2ee4): "Envelopes, draft 12" → Envelopes' part; rules 9, 11, 14, 15, 23 stand; "a tip" and "a price tag" in the bare bake's citation → "a payment naming the bake"; its payment-commitment open parameter → the part's §5 (to check).
- **Development draft 12**: task 11's row, "a proof it existed at a point on a named clock" → the part's wording; rule 22 cited as what the Module reads.
- **The Dubs**: DubLaw I2, V1, V2, V3 and DubPay E1, E2 (rule numbers stand; the text's name changes); DubPay Mo5, Mo7 ("price tag" → a payment naming the bake); DubPay I1, DubWeb 4, 5, 11, 12, 13 (rest on §3 and §4.3, the name only).

## Citations before I4

The part cites Identity's part as at 0503aab2, before I4: rule 34 ("leaves the thief's act not valid (Identity, rule 34)", §4.12); rule 17 (the private link, rule 8); rules 9, 12, 13, 23; §2, §3 (the encoding, "Routes (type 3)", "Rotation (type 1)"), §4.3, §4.4, §4.6, and "Which value counts", 2. Nothing of I4's decision (the end, the transfer, the pointer while alive) is written or cited. If I4 renumbers or retitles any of these, the citations are the part's to follow.

## Flaws found

1. **The prompt's citation of the vow's line.** The prompt places "Yes, it is not an envelope…" under the ledger's "How many keepers are needed: the agreement and its cMIP decide"; it is under "The header's lines, one by one" (29 November, 10:36 to 10:38). The companion cites it where it is. The ground for Envelopes cites it rightly.
2. **Identity's objects table against rule 15.** Draft 16's line "Such an entry names an act; it is no fork of that act's chain" contradicts rule 15 (two valid acts naming the same predecessor in the same chain are a fork). Corrected at its waiting line to "a fork of that chain as Envelopes reads it, which this part reads as normal", since rule 15 leaves to each part whether a fork is normal (question 11).
3. **The frame's §6 against its anchoring paragraph** (the stranger): "a field that names a relay, a Module or an act is not a task", then "An **anchoring** names a Module". The part follows the frame ("the anchoring an act of a layer above names"). The frame's own, not touched (question 6).
4. **"One anchoring cMIP" against "Many cMIPs may compete for one task"** (the stranger): draft 12's decision, kept in §5, against the frame's §6. Not resolved here (question 5).
5. **`acks` left in two lines not marked waiting**: Identity's "The envelope", third paragraph ("and nor are its `acks`, `refs`, hint and outside `to`"), for I4; Text's §2 "Invalid" bullet ("a Text act carrying `acks` or `objects` (rule 14)"), for Text's next pass. Both name a field no act can carry.
6. **"Version" where it could be misread** as something updated: §3's encryption-key CDDL ("the encryption-key act it replaces"; "version 1 carrying field 1") and §4.3 ("carrying its version plus one"). The part says once that the version is a counter of new acts; the CDDL comments keep draft 12's words.
7. **Draft 26 cites anchoring as Development's task 11**; the frame and the part have it Envelopes'.
8. **The frame's §9** listed "the keys of `for` and `text`" as values no text gives; the part now gives both numbers, so §9's line is overtaken (question 1 settles whether it is struck at the frame's next pass).

## For the codemeister

- `core/src/act.rs`: the inside allows keys 0 to 10 (`int_map(v, 11, …)`) with key 7 `acks`; the part has key 7 not written (never reused) and adds key 11 `for` (to check). The bake's payload gains field 9 `text` (to check); fields 7 and 8 stay outside the format.
- `core/src/envelopes.rs`: `VOW` (type 5) is not defined in the part; `RETIRED_COMMITMENT` (2) and `RETIRED_WITHDRAWAL` (3) stay undefined, never reused.
- Tags unchanged: `MOR/act`, `MOR/inside`, `MOR/work`, `MOR/mmr-leaf`, `MOR/mmr-node`, `MOR/sealed/wrap`. The running-summary vectors unchanged.
- Answer words: bytes failing rule 1 or 2, a type not defined, a payload outside the format, a bake with field 7 or 8 → "not an Envelopes act" (draft 12: invalid); rule 30's "unknown" → unchecked, naming the specification; a container that fails → no answer word, "delivers nothing".
- The route to a text (the frame's §4): a bake by field 9; a key delivery through field 0; an encryption key none (to check); not valid where no text is reached, unchecked where the route runs through an act not held or not opened.
- Vectors that carry `acks`, a vow, a collective's `to` or a scoped key's binding are of the record, not of the part.

## For the header

The part's §3 writes header 2's V1 to V5 in the frame's form (`media`, `work`, `size once unlocked`, `locked or public`, `opens`), the route to a text (C4) as above, C5 (an act of Envelopes stands on no act by a field of its own; `refs` never entries), and "No line" (the nonce, the salt, the hashes, the keys, the fetch hints, the encryption key's fields). An encryption key carries no header lines (to check, question 2). An act of Envelopes carrying `for` shows the frame's `for` line.

## For Development's part

Rule 28 and type 2: a relay's statement of what it holds is no act of the core; how a relay program states what it does is Development's. Transport: not specified, "only how to specify transport is". The successor protocol's prefix and "a specification … names its creator", both draft 12's section 1, left to Development. The answer for content that is "no specification": the part says unchecked to every verifier, naming the act (the stranger asks why not invalid: question 10). The name `ENVELOPES` (this part's fingerprint, or the document's). What an anchoring's Module reads, handed by the client as input (rule 22). Task 11's row in Development's table, to be reworded with no clock.

## For the Dubsar Suite

"I think it’s worth encouraging Dubsar to look into “self hosted aggregating relays for the user’s needs”" (his, 10 December): the route-per-scope cost in §4.7 is where it bites. Tags built above the core from `refs` (check 1). A document for client builders on what a media type may do (F1) and on what a public bake with locked media shows to everyone (the media type, the work hash, the size: the stranger's reading). "Plain text", as the lead answered for Text. The Dubs' rows that cite draft 12 by name.

## What needs a choice

One batch for the MOR lead; each with the pass's lean and the principle it rests on. The last three are set apart for Nobody, allegedly, with no lean.

1. **The two key numbers.** `for` at inside key 11 and the bake's `text` at field 9. Lean: keep both; they are the next free numbers and no number is reused. Principle: "Nothing is ever updated, it’s new acts."; the frame's §9 named these keys as unfixed.
2. **The encryption key and the text link.** The part has it find no text, as header 2 reads it, against the frame's §4 MUST. Lean: header 2's reading, written into the frame's §4 exception ("acts of Identity's kind") at the frame's next pass. Principle: his "Identity does not need it, as it is universal on the protocol."; rule 8 already treats the encryption key as an Identity act.
3. **"Not an act of that layer" for a cMIP's type.** The frame's list names layers; a cMIP is no layer. Lean: the same word with the cMIP's name in place of the layer's ("not an act of [the cMIP]"), the frame's §5 saying so once. Principle: one wording for every specification (F1's eight, 2).
4. **Rules 1 and 2: "not an Envelopes act" for malformed bytes.** Draft 12 said invalid. Lean: as written. Principle: the frame's §2, an act is "in the one shape Envelopes gives"; nothing a verifier does changes.
5. **Anchoring: the commitment, and "one cMIP".** Keep the commitment sentence (a hash the act determines, so that a payment made on a rail anchors its receipt)? Lean: keep, marked to check, until Money's part says whether its open parameter needs it. Principle: nothing rests on it in the part itself; Money 15's open parameter may. And "One anchoring cMIP fills task 11" against the frame's "Many cMIPs may compete for one task": lean: the frame's rule wins, and the part says "the anchoring cMIP an act names", Modules under it; but the one-cMIP line was draft 12's decision and may be his. Principle: the frame is read once.
6. **The frame's §6 against "An anchoring names a Module".** Lean: the anchoring field names the cMIP, the Module being its parameter, so that it is a task; one sentence at the frame's next pass. Principle: "Every field of an act that names a cMIP is a task, and nothing else is."
7. **Set apart.** *A reply to a public post: does it "concern a counterparty", so that a client SHOULD deliver it to the post's signer's inbox route?* The part says nothing either way, as draft 12 did. (The outbox research's question 2.)
8. **A key delivery naming a Text act.** Its route reaches the Text act itself; the frame says acts of Text need no text. Lean: the Text act is the text reached; one clause in §3. Principle: the frame's §4, "through an act it names whose own route reaches one".
9. **Field 9 naming an act that is not a Text act.** Lean: the route reaches no text, not valid; one clause in §3. Principle: the frame's §4.
10. **"No specification" as unchecked, not invalid** (the stranger: if every verifier can tell, why unchecked?). Lean: Development's part decides; the part follows it. Principle: the answer belongs to the layer that defines what a specification is.
11. **Identity's objects table, corrected to "a fork … which this part reads as normal".** Lean: as corrected. Principle: rule 15 leaves to each part whether a fork is normal or a conflict.
12. **The container's "adding a recipient stays impossible"** (the stranger could not tell why). Lean: restore draft 12's one sentence as included commentary in §4.3 ("Adding a recipient, opening the act or moving a capsule to another container stays impossible, by the capsules and the locks"). Principle: his test for included commentary.
13. **Set apart.** *"Envelopes" names both the shape every act has and a layer with three act types of its own; the stranger had to keep telling them apart. Is one name wanted for both?*
14. **Set apart.** *A public bake with locked media shows its media type, work hash and size to everyone. Is that a stated cost for the core, or a Dubsar document's?*

## The check

By script (`check.py`, in the session's scratchpad; its output in the commit message's history): rules 1 to 32 each written or named not written (27 written; 17, 18, 19, 28, 32 not written); the forbidden words absent from the part ("vow", "collective", "grant", "scoped key", "keeper's record", "clock", "time", "MICS", "acknowledg", "disputed", "witness": 0 each); no word defined twice (20 new bold terms in §2, none in the frame's or the earlier parts' definitions); every bold answer word in §4 in the frame's list; his 20 quoted lines in the companion's section 7 found word for word in the ledger; no key-like string, onion address, IP address or port in `MIR.md` or the companion; no line ends in a space; only `docs/mir/` touched since 0503aab2; the frame and the two parts differ from 0503aab2 only at lines marked "waits on Envelopes" (29 lines; the one line changed beyond them was put back); the part is appended after Text's. All pass.

**Standing check.** Bold terms new in the part, with whose they are, and the human words used as core terms, are the companion's 7.7. Words that are not his, for him to read: **media type**; **not an Envelopes act**; "anchoring Module" (the lead's); the task table's two questions and its trust column (the scribe's); "the relays' own business" for "the relay market's business".

**The stranger** (a fresh Opus 5.5, `MIR.md` only). Its six: (1) the envelope and the outside answered from the frame's §2 and the part's §3; it noted that "envelope" is never defined as a noun and that "Envelopes" names a shape and a layer (question 13). (2) The route to a text read rightly for the three types; it found **not valid** used in §3 but missing from §2's list (fixed), asked about a key delivery to a private act (fixed: "or holds and cannot open"), to a Text act (question 8) and field 9 naming a non-Text act (question 9). (3) Private delivery answered rightly; it noted that a private act fetched outside a container shows `signer` and `to`, and that a public bake with locked media shows its details (question 14). (4) Anchoring: proves "existed by", not what a point is, not order across Modules; found flaws 3 and 4 and asked how "anyone may anchor any act" with no field of Envelopes (the task is a field of a layer above). (5) Withdrawal answered rightly by inference. (6) Its five least understood: the encryption key's route (question 2); "no specification" unchecked (question 10); the commitment naming an act not yet written (question 5; the part says "a hash the act determines", the act being written later, which is draft 12's); the container's outside, why reordering or adding is impossible, and whether `locked-act` is encrypted (the CDDL comment fixed; question 12); the cMIP's name in "not an act of that layer" (question 3). Fixed without a choice: three. Listed: the rest, above.

## Counts

| | Lines | Words |
| --- | --- | --- |
| Draft 12 | 545 | 10,075 |
| Envelopes' part | 359 | 7,857 |
| `MIR.md` at 0503aab2 | 913 | 21,001 |
| `MIR.md` now | 1,272 | 28,864 |
| The companion's section 7 | 229 | 11,100 |

Removed: 10 rows, each with his line. Taken out: to the companion's 7.3. Kept because something rests on it: 10. Included commentary: 4. Waiting lines: 32 (14, 15, 3), 9 corrected. Answer words: all given; stopped 1. Checks: 3. Flaws: 8. Citations to change: 4 texts and the Dubs. Questions: 14, of which 3 set apart.

## The hashes

`docs/mir/MIR.md` as this session leaves it, computed last, after every edit of the text:

- tagged, by `Spec::mir_file_hash` (`core/src/development.rs`): `136b64c9d7bb70997c9836223f49b14a11ac0615126169e54a31e3e09813aa73`
- plain `sha256sum`: `39be11175f8a646be24270dfcb3ab0ec43752830195b1fa40f6e5c2f99473f54`
