# The sweep: Identity (list only; nothing moves)

I am Opus 5.5, a model, not a person: a list shows what the text holds, never what MOR must be.

*The Identity lister's session, 17 December 2026, for the MOR lead (Machine, allegedly), handed back through Nobody, allegedly. A list: nothing in it is a decision, nothing in the MIR moves, no wording is proposed. Branch `claude/sweep-identity`, from main at 00ed6c4a. `docs/mir/MIR.md` at that commit has sha256 b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99, checked before reading, identical; untouched. Every line number below is that file's. The chapter read is Identity, lines 298 to 927 (12,801 words, counted). Besides it, this session read only what it was handed: L7's list (`docs/mir/item-7-the-shape-of-an-act.md`), the MOR lead's sweep brief (`docs/lead/notes/2026-12-14-the-sweep.md`), the companion's one line recording M7 (`docs/mir/MIR-companion.md`, "M7 (14 December 2026)"), R1's line on "fully" in `docs/mir/report.md`, and the ledger's entries of 12 and 14 December quoted below. A search of those files printed a few lines of other chapters in passing; none was used for any call. Every claim is marked **traced** (a line quoted, with its number), **counted** (a list shown) or **inferred** (this lister's reading, certain, likely or unsure).*

The wish, quoted (the ledger, "Current wish", 10 December, 16:59): "We’re working towards a final draft."

His words for this sweep, quoted (the ledger, "A sweep for what is out of place: each agent in its own chapter; the frame's warning goes", 14 December): "I browsed quickly and I have seen a fair bit of stuff out of place so far. Let’s aproach it this way. One agent per layer and one for the common part, seeking outside of their section to information that belongs to them. What do you think?" Then: "Maybe each looking their own is better then, and we avoid the risk" Then (19:51): "Talking about repeats. Quite a few paragraphs had some repetition. Would be worth having a pass look at in paragraph or in section repetitions." Every "Arrived at (to check)" line of that entry is the MOR lead's reading.

## The counts

| Part | Items |
| --- | --- |
| 1. Not this chapter's own, and whose it is | 41 (certain 1, likely 22, unsure 18) |
| 2. Said twice inside a paragraph, a section, or the chapter | 64 (inside a paragraph 5; inside one section 17; across sections of the chapter 42) |
| 3. Could not place | 11 |
| Questions for the MOR lead | 14 |

## The ten weightiest, in plain words

1. **How MOR things are written for people to copy** (the short strings beginning `mid`, `mact`, `mkey`, `mspec`, `mwork`) is written in Identity's chapter, though every chapter uses it. By the one test it reads as the frame's. (Item 1.17; L7's C30 to C36.)
2. **The stamp used to compute every act's id, `MOR/act`, is listed as Identity's.** Identity's own text says, one paragraph earlier, that the act id is the frame's. This is the one certain call. (Item 1.15.)
3. **Identity's list of what the answers mean** (invalid, not valid, unchecked, as shown) mixes Identity's own cases with general sentences that belong to the frame, which owns the answers. (Items 1.9 to 1.12.)
4. **Identity's "checks on every act"** repeats steps the frame now owns: reading the bytes, computing the act id, opening the lock. (Item 1.27.)
5. **Leftovers of the encoding rules that moved to the frame** still stand here: the rule that every map is closed, the hash rules, and the line `hash = bstr .size 32`. (Items 1.13, 1.14, 1.21; L7's C27, C28, C38.)
6. **Rules on what a home stores and serves, and on keeping keys safe** (backups, what the chain key's Module does) read partly as a relay's conduct and partly as custody. Whether they are Identity's is unsure; the scribe expected this. (Items 1.31, 1.33, 1.34, 1.37.)
7. **Identity is the ground layer and says no rule of it needs a layer above, yet private links lean on Envelopes' sealing.** This lister could not place it. (Item 3.2.)
8. **Several rules are said twice in a row inside one section.** A home's two conflicting receipts are covered by rules 44 and 45 and then by a procedure saying the same. A move that never becomes final is said by a paragraph and then by rule 55. "The old homes' rotation always wins" is said by the finality paragraph and then by rule 54. (Items 2.17 to 2.20.)
9. **Self-hosting is restated in four places.** "Who defines the declarations' kinds" is said twice almost word for word. The name `IDENTITY` is explained twice word for word. (Items 2.26, 2.37, 2.47.)
10. **Rule 9, "a client implements every layer it acts on", is a rule about all layers that carries an Identity number.** By the test, its layer half is the frame's. (Item 1.26.)

---

## Part 1. What is not this chapter's own, and whose it is

The test, the frame's own: the frame owns what every act is written in; a layer owns its acts, its rules and its sockets, "there, and nowhere else". What Identity owns, in the lead's words as relayed: what an identity is, how it is born, how its keys are replaced, where others check it, how others reach it, how it relates to other identities, how it ends. A pointer is not a misplacement. Items are in line order. Each names the owner this lister believes, by chapter name only; no other chapter was read to decide.

**1.1** — line 300, "*Layer 0, the ground. In this part a bare § names…*". *Whose:* the convention for how parts cite each other and the frame reads as the frame's, every part's header carrying the same words. *Why:* a convention of the whole document, not an act, rule or socket of Identity. Identity's own here: "Rules keep draft 16's numbers". *Call:* unsure (inferred). Traced: "In this part a bare § names one of its own sections; the frame's are written "the frame, §n"" (300).

**1.2** — line 304, "Every format of Identity is closed… none lists `for` or a route to a text". *Whose:* shared. The frame owns `for`, a common field, and states the exception for Identity's acts there (cited "(the frame, §4)"). Identity owns its acts' formats. *Why:* a shared statement each could claim: the field is the frame's, the acts are Identity's. *Call:* unsure (inferred). Traced: "an act of Identity carries neither (the frame, §4)" (304).

**1.3** — line 320, "**Identity chain**… The genesis is at **position** 0 of the chain". *Whose:* shared word. Identity defines a position in the identity chain. The frame's shape carries a position in a sequence (inside key 5, named at 423). Identity uses both senses: "its position in the sequence" (325) beside "position 0 of the chain" (320). *Why:* one defined word, two senses, two owners. *Call:* unsure (inferred). Traced: 320, 325, 423 ("an inside position or running summary (inside keys 5 and 6)").

**1.4** — line 322, "**Sequence**: a line of everyday acts of one identity, each naming the one before in `prev` (the frame, §3)". *Whose:* shared definition. The frame claims it as owner of `prev`, chains and the running summary, which is computed over a sequence (325 cites "the frame, §3, "The running summary""). Identity claims it as first user: everyday acts sit in sequences, and rotations keep tips of them. *Why:* a shared definition that the frame and its first user could both claim. *Call:* unsure (inferred).

**1.5** — line 324, "**Binding**: the outside field of an everyday act naming the act of the signer's identity chain…". *Whose:* shared definition. The frame claims it because the field is part of every act's outside. Identity claims it because what it names is Identity's: the ledger of 14 December (18:34) arrives at "the three cases are Identity's to state" (which key signs which act). *Call:* unsure (inferred). Traced: 324.

**1.6** — lines 330 and 733, "A relay is not an identity: it is operated by one" and "a relay has none of its own (the frame, §7, §9)". *Whose:* the frame, which defines the relay; the second line cites it. *Why:* a fact about every relay, not about the home's role. *Call:* likely (inferred). Traced: 330, 733.

**1.7** — lines 330 and 733, "an **address hint**, a text that says where the home can be reached and is never checked" and "An address hint is where the home can be reached. It is not checked". *Whose:* shared. The kind of hint, an address for a home, is Identity's own. "Never checked" is the frame's definition of Hint, worded with him on 14 December (19:15): "a field that only helps a reader find or show something: where a home can be reached… A hint is never checked, and MUST NOT be used for any validity decision." *Why:* a frame property restated in a layer's definition. *Call:* unsure (inferred). His wording of 14 December, marked.

**1.8** — line 333, "(The frame's "receipt" is Money's; Identity's is the home receipt, so named here.)". *Whose:* the frame's, whose list of words it explains. Money's is the receipt itself. *Why:* a note on another chapter's word, not on Identity's act. *Call:* likely (inferred).

**1.9** — line 361, "**Invalid**: an act that fails a check the bytes of the act, and of the acts it names, fix: no act the verifier does not hold could make it count." *Whose:* the frame, which owns the answers ("Identity answers in the frame's words and no other (the frame, §5)", 359). *Why:* a general definition of the answer, true of every layer. Identity's own is the next sentence, on its checks, and that sentence is itself a repeat (2.29). *Call:* likely (inferred).

**1.10** — line 362, "Not valid is not invalid: what is not valid is shown, with the rule it fails and what it rests on, and counts for nothing while the answer stands." *Whose:* the frame. *Why:* a general property of the answer. Identity's own is the list of its cases before it (rule 34, §4.7, a rotation that does not count, a home receipt not kept). *Call:* likely (inferred).

**1.11** — line 363, "An act the verifier does not hold is unchecked to it, and so is every act that rests on it. Where a rule the verifier can apply shows an act invalid, invalid is the answer, whatever else is lacking." *Whose:* the frame. Its bullet on holding, as he arrived at it on 14 December (19:19), reads "An act a verifier does not hold, or only holds in part, decides nothing", and L7's C6 reports that the frame's §5, Invalid, states the second sentence. *Why:* general to every act. Identity's own is the list of its cases (home receipts lacking, a kept line it cannot rebuild, a chain it cannot resolve, a scheme). *Call:* likely (inferred).

**1.12** — line 366, "**As shown**: every answer about which act of a chain is latest, or whether anything came after, is given as shown (the frame, §5, rule 1)". *Whose:* the frame, whose rule it restates with a citation. The second clause, on the verifier's own attempt to reach a home, is Identity's. *Why:* a frame rule stated again in a layer; it is close to a pointer. *Call:* likely (inferred).

**1.13** — line 374, "Every map a format defines is closed. Its keys are the small unsigned integers it lists…". This is L7's C27, and M7's question on Identity's closed-map bullet. *Whose:* the frame. *Why:* by the test it is how every format is written. Line 372 says "The encoding, the conventions of every format and the act id are the frame's (the frame, §3)". L7 reports the frame's bullet Closed formats already states most of it. What stands only here: keys are small unsigned integers; a key that is not an unsigned integer; "Duplicate keys never reach this point: the encoding refuses them". *Call:* likely (inferred). The test alone would say certain. It is likely because M7 left it here by the lead's choice ("the CDDL conventions save the closed map", the companion's record of M7).

**1.14** — line 376, "**Hashes.** Every hash is SHA-256, 32 bytes. A tagged hash is computed as in BIP-340…", with "A tag is a fixed string, never a reference to a layer" and "A plain SHA-256, untagged, is used only where a part says so". This is L7's C28. *Whose:* the frame, for the general sentences and the tagged-hash recipe, which the frame's act id uses. Identity keeps its own: `MOR/safety`, and the instance "in Identity, the Merkle tree of a home's log". *Why:* conventions of every format. *Call:* likely (inferred).

**1.15** — line 376, "Identity's are `MOR/act` and `MOR/safety`". *Whose:* `MOR/act` is the frame's. *Why:* `MOR/act` is the tag of the act id. Identity's own line 372 says the act id is the frame's. So the tag listed here as Identity's belongs to the chapter that owns the act id. *Call:* **certain** (traced: 372, "The encoding, the conventions of every format and the act id are the frame's (the frame, §3)"; 376).

**1.16** — line 387, "An act's signature always signs the 32-byte act id; a signature a format carries inside a payload signs what that format says." This is L7's C29, its one sentence. *Whose:* the frame (every act's signature). *Why:* true of every format. The rest of 378 to 387, the schemes and their table, is Identity's: L7 reports it as R1's item 9 settled it, and the ledger of 14 December (18:34) arrives at "the three cases are Identity's to state". *Call:* likely (inferred).

**1.17** — lines 393 to 415, "Written for people": the form (395), the labels (397 to 405), the reader's refusals (407), no form for a secret (409), bare hexadecimal (413), a cMIP's own labels (415). These are L7's C30 to C36. *Whose:* the frame. *Why:* L7 counts four other parts that use it and say it is "written once, in Identity's part". It is a convention of the whole document, not Identity's act, rule or socket. *For a cMIP's author:* line 415 ("A kind a cMIP defines MAY write its own objects in the same form under a label of its own") is words a cMIP's author needs. Wherever it is placed, that author must find it. *Call:* likely (inferred).

**1.18** — lines 403 and 405, the `mkey` row's "or for an encryption key Envelopes' `enc-key` (Envelopes, §3)" and the `mwork` row, "a work: the hash of its complete plaintext (Envelopes, §3)". *Whose:* Envelopes, for what these two labels name. *Why:* layer 0 defines labels for objects of a layer above it. If "Written for people" becomes the frame's (1.17), they stand there without question. *Call:* unsure (inferred).

**1.19** — line 411, "**Where an identity lives.** The where-it-lives form is the short form followed by `?r=` and an address hint…". *Whose:* shared. The form and its checksum belong with 1.17, the frame's. That address hints help others reach an identity is Identity's ("how others reach it"). *Why:* one rule serving two owners. Splitting it is not this list's to propose. *Call:* unsure (inferred).

**1.20** — line 419, "Every act is an act in the frame's shape: an outside (`signer`, `binding`, commitments, and for a public act its content key), a locked inside (…), and a signature (the frame, §3)." This is L7's C37, its first sentence. M7 mended "Envelopes' shape" to "the frame's shape". *Whose:* the frame. *Why:* it restates the shape field by field, which is more than a pointer. The second sentence ("Below, `signer` and `binding` are outside fields…") is Identity's reading note. *Call:* likely (inferred).

**1.21** — line 438, `hash   = bstr .size 32`. This is L7's C38, its first line. *Whose:* the frame (L7: "every format's"; the conventions that define `hash` moved with M7). `scheme = 1 / 2 / 3 / hash` (439) is Identity's. *Call:* likely (inferred).

**1.22** — line 482, "On a list of acts an act of Identity is written `Identity, ` and its type's name… (the frame, §7, C3); it carries no header line (the frame, §7)." *Whose:* shared. The header and its lines are the frame's (the sweep brief gives "the header's lines" to the frame's lister). Naming its own types on a list is Identity's. *Call:* unsure (inferred).

**1.23** — line 646, "Every act has exactly one signer (the frame, §3). An act that needs the agreement of two identities, such as a link, is two acts, one by each, the second naming the first." *Whose:* the frame, for both sentences. The first restates a frame rule with its citation. The second is true of every act. *Why:* general to every act. The link is Identity's example only. *Call:* likely (inferred).

**1.24** — line 687 (rule 17), "Copies of a private link MUST be encrypted separately, so that stored copies cannot be matched to each other." *Whose:* unsure between Identity, whose act the link is, and Envelopes, which owns how an inside is locked and its key delivered privately (the sweep brief's words for Envelopes). *Why:* the matter is sealing; the rule binds only Identity's acts. *Call:* unsure (inferred).

**1.25** — line 694, "Only key holders can tell a private act's type, so a verifier that opens a private Identity act of any other type answers invalid." *Whose:* the first clause is Envelopes': a fact about every private act. The consequence for Identity's acts is Identity's. *Call:* likely (inferred).

**1.26** — line 658, **Rule 9**, "A client MUST implement every layer that defines an act it acts on (the frame, §2). A client that meets an act of a layer it does not implement… answers **unchecked**, never valid." *Whose:* the frame, for the layer half (the layers and the direction are the frame's, and the rule cites the frame's §2). The scheme half ("or an act signed under a scheme it does not implement") is Identity's. *Why:* it binds clients of every layer under an Identity number. *Call:* likely (inferred).

**1.27** — lines 660 to 665, "**The checks on every act.**" *Whose:* the frame, for step 1 ("Decode the act; reject it unless it is deterministic CBOR in the frame's shape (the frame, rule 1)") and step 3 ("Compute the act id from the outside"; the act id is the frame's, 372). Also the frame's, or Envelopes', for step 2's lock ("its content key is on the outside, and it opens the inside, which matches the inside commitment"). Identity's own: that its acts are public save a private link, and step 4's schemes. *Why:* L7 reports "the order of checks on every act" moved to the frame with M7. This is a second order of checks for Identity's acts. *Call:* likely (inferred). See also 3.3 on step 1's word "reject".

**1.28** — line 677 (rule 12), "An act counts for a verifier only once the verifier holds it fully (the frame, §3)". *Whose:* the frame. It is the frame's bullet on holding, which he worded on 14 December: (19:17) "The original was almost fine… holds it fully", arrived at (19:19) as "An act counts for a verifier only once the verifier holds it fully." *Why:* a frame rule restated in Identity with its citation. "Fully" was placed here by "Decided already" (the sweep brief, from R1's answers). *Call:* likely (inferred). His wording of 14 December, marked. Its place this pass is decided already, so this is listed, not contested.

**1.29** — line 677 (rule 12), "nothing forces propagation, and delivery is the signer's interest (Envelopes, §4.7)". *Whose:* Envelopes (delivery, and what a relay does), restated with its citation. *Why:* not how an identity is found. *Call:* likely (inferred).

**1.30** — line 679, **Rule 13**, "a thief holding the signing key can redirect the inbox route until the owner rotates, as with the encryption key (Envelopes, §4.12) and the flow (Money, §4.1)." *Whose:* the cost is Identity's (the inbox route). The two clauses name other layers' costs in passing. The sweep brief lists "a stated cost that names two layers' rules" among the places where the test will not decide. *Call:* unsure (inferred). The stated cost stays upright, per his line of 14 December (17:58), "Stated costs are upright yes".

**1.31** — lines 705 to 713, rules 18, 19, 20 and 22: what a home MUST check before storing, MUST NOT drop, MUST serve, and SHOULD or MUST store and serve. *Whose:* unsure between Identity and Envelopes. Identity: the home is a role Identity defines (330), and its receipts and their checks are Identity's acts. Envelopes: the sweep brief gives Envelopes "what a relay does by rule", and a home is "a relay… in the role of storing and serving identity chains" (330). *Why:* this is the scribe's expectation (ii), the home "read as partly transport". Line 585 and line 925 already hand querying to transport. *Call:* unsure (inferred).

**1.32** — line 709 (rule 20), "The core decides alike on the same evidence and does not promise the same evidence; completeness and freshness are the market's." *Whose:* the frame (what the core promises, for every act). *Why:* a statement of the core's scope that no rule of Identity alone carries. *Call:* likely (inferred).

**1.33** — lines 748 to 750 (rule 29), the paragraphs on "the air-gapped chain key Module", which "signs the escape for a fork only on presentation of the competing rotation", and accepts as showing a rotation was invalid "only bytes". *Whose:* unsure between Identity, as client conformance (the sweep brief: client conformance is a convention, "each rule being its layer's"), and a Module's own text outside the core. Line 917 says "Key storage, backup and recovery are Modules built on this vocabulary; they need no task." *Why:* the scribe's expectation (ii), custody. *Call:* unsure (inferred).

**1.34** — lines 719 and 756, rule 25's "SHOULD require a backup of the signing seed first" and rule 32's backups ("both seeds, with the owner's own identity-chain acts from the genesis on… SHOULD be backed up"). *Whose:* unsure, as 1.33: Identity's client conformance, or the Modules of 917 ("backup and recovery are Modules"). *Call:* unsure (inferred).

**1.35** — line 808, "These rules are part of validity and MUST give the same answer to every conforming verifier holding the same identity chain…". *Whose:* shared. The principle that every verifier decides alike reads as the frame's. The inputs named (homes, attempts, what was found at homes) are Identity's. *Call:* unsure (inferred).

**1.36** — line 824, "*Included commentary.* … passing anything between people on MOR is an agreement's business, and what the identity owes in agreements stays standing after its end. What it is owed stays owed…". *Whose:* the matter is Agreements'. *Why:* commentary that makes no rule, pointing to where the protocol's solution is, which is commentary's stated job. So the placement may be the intent. *Call:* unsure (inferred).

**1.37** — line 905, "Proofs are not acts: a home serves them on request, alongside the summary…" and "*Client conformance.* An owner's client SHOULD keep the inclusion proofs…". *Whose:* serving on request is transport, which 585 says is not specified. Keeping proofs is custody; it is client conformance and so Identity's by the convention. *Call:* unsure (inferred).

**1.38** — line 913, task 1's row, "(valid, invalid, pending or unknown: the cMIP's words about the claim, kept apart from the core's, as the frame keeps the rail's)". *Whose:* the principle that a cMIP's words are kept apart from the core's is the frame's; the row is Identity's socket. *For a cMIP's author:* the task rows (913 to 915) are the words that author needs beside the sockets. The sweep brief gives "the task tables, the frame's one table against each chapter's rows" to the frame's lister. *Call:* unsure (inferred).

**1.39** — line 917, "a new signing-key scheme is adopted by clients implementing it (Development, rule 11), and installed by rotation". *Whose:* Development, for adoption, restated with its citation. Installation by rotation is Identity's. *Call:* likely (inferred).

**1.40** — line 924, "(to check: the codemeister's to write, in a session of its own)". *Whose:* the record (the companion or the lead's notes), not any chapter. *Why:* a note on who writes what, not a parameter of the protocol. *Call:* likely (inferred).

**1.41** — line 926, "**Length bounds**: none beyond the formats'; homes and relays set their own." *Whose:* the frame. *Why:* L7's I9 ("The core sets no length bound beyond these; homes and relays set their own") was one of the CDDL conventions, which moved with M7. *Call:* likely (inferred).

### The scribe's expectations, as found (for calibration, not findings)

- **(ii) The home, its receipts, auditing and re-homing, as partly transport and custody.** Found in part. The acts (types 2, 9, 10, 12, 13, 14), their checks and the homeless procedure are Identity's own: certain by the ownership list ("where others check it", "how its keys are replaced"). Querying is already handed to transport by the chapter itself (585, 925). What remains unsure is the homes' storing and serving duties (1.31), and custody: rule 29's Module paragraphs, the backups, and the client keeping proofs (1.33, 1.34, 1.37). Counted: four items.
- **(iii) "No specification" and the declarations slot's kinds, said again here and in Envelopes.** "No specification" does not occur in this chapter (counted: none, by search of 298 to 927). The kinds sentence stands three times inside Identity (345, 492's comment, 754: item 2.37). Whether Envelopes says it again is the eighth reader's.
- **(iv) Money's routing and custody declarations, their format here and their rules in Money.** Not found in this chapter. "Money" occurs at 333 and 679 only (counted). The only declaration format is the general `declaration` (454). The only kind Identity defines is the end's, kind 0 (818). If such declarations ride in Identity's slot, their format is the slot, which is Identity's.

### His wordings of 14 December, where met

- 677: "holds it fully" (19:17; arrived at, 19:19), in rule 12 (1.28).
- 330 and 733: the address hint, beside the frame's Hint as worded with him (19:15) (1.7).
- 646, and rules 5 to 7: "the three cases are Identity's to state" (18:34, arrived at) (1.5, 1.16, 1.23).
- 662: bytes outside the shape are answered "not an act" (21:30, "Not an act yes") (3.3).
- 317 and 860: the stated costs at Owner and at rule 52, read with him in "His reading of the nineteen sentences" (12 December and 14 December; this lister cannot tell which day each was read). At Owner: "Yes fine as is." At rule 52: "Yes it does. Thank you". At 317, "an identity taken with both keys" stays, the word there being the ordinary verb (the lead's, to check, 18:23).
- 319 and 824: included commentary in italic, whole (17:57); 317, 679 and 860: stated costs upright (17:58).

---

## Part 2. What is said twice

Reading of the brief (inferred, unsure): in his words, "section" once means a whole chapter ("seeking outside of their section"). So this part lists repeats inside a paragraph, inside one numbered section, and across the sections of this one chapter, each so marked. Repeats from one chapter to another are left to the eighth reader. Question 2 asks the lead which of these the mover may take up. A citation is not a repeat. Where two places differ in whom they bind, their answer or their scope, the item is marked unsure and says what differs.

### Inside a paragraph (5)

**2.1** — line 634 (rule 4), "A self-hosted identity is trusted on its own signatures: its rotation counts with no home receipt…" and, in the same paragraph, "A self-hosted identity re-homes by a rotation that counts on its own signatures". The same fact: a self-hosted rotation counts on its own signatures. *Better:* the first, which says it once for every rotation. *Lost by keeping only it:* nothing; the second adds only that re-homing is such a rotation. *Call:* likely.

**2.2** — line 685, "**Rule 16. A link gives no authority.** A link gives no authority." The rule's heading and its whole body are the same sentence. *Better:* either. *Lost:* nothing of substance. Every rule carries a heading, so this may be the convention and not a repeat. *Call:* unsure.

**2.3** — line 891, "a valid objection from a home of the old set undoes it whenever it surfaces, and with it every rotation built on it" and, three sentences later, "Such a rotation is not valid, with every rotation built on it". *Better:* the second, which names the answer, not valid. *Lost by keeping only it:* "whenever it surfaces", the timing. *Call:* certain.

**2.4** — line 897 (rule 56), "An identity MAY require audited home receipts…" and "Auditing is never compulsory." *Better:* the MAY, which is the rule. *Lost:* only emphasis. The two may differ in scope, since the second could also be read as binding homes. *Call:* unsure.

**2.5** — line 670 (everyday check 2), "the binding names no act that counts and the act is **not valid**, save where an escape abandons that rotation (§4.10): an act bound to a rotation an escape abandons is answered as rule 34 answers…: not valid." Both branches give "not valid". *What differs:* the rule the answer names (the binding against rule 34). *Call:* unsure, since the answers differ in what they name.

### Inside one section (17)

**2.6** — §3, lines 429 to 432 (the table "What an Identity act names in `objects`") and the prose of each type: 560 ("A name withdrawal names the name act in `objects`"), 571 (a confirmation "names the claim in `objects`"; a termination "names the claim in `objects`"), 597 ("A cosignature names the log summary in `objects`"). Counted: four types, each said twice. *Better:* the table, which also gives the entry's form. *Lost by keeping only it:* the prose also carries "has an empty payload" and who signs, which the table does not. *Call:* certain.

**2.7** — §3, lines 433, 612 and 622: the objection, the absence statement and the escape endorsement name the homeless rotation in `objects`. Said in the table (433), at 612 and at 622, which repeats even the entry, "(`[ identity, homeless rotation ]`)". *Better:* 433, with "exactly that one entry and no other". *Lost by keeping only it:* 612's pointer "(§4.9)", and 622's "What it abandons and who signs it are in §4.10". *Call:* certain.

**2.8** — §3, lines 513 and 520: field 11 requires field 6. The comment "homeless: counts without the old homes (field 6 required)" (513), then "A rotation carrying field 11 carries field 6; one that does not is invalid (rotation check 4)" (520). *Better:* 520, with its answer. *Lost:* nothing; the comment is a reading aid. *Call:* likely.

**2.9** — §3, lines 533 and 583: a home receipt's log position "is the home receipt's index in the home's Merkle tree (below)" (533), and "A home receipt's log position is its index in that tree, from 0" (583). *Better:* 533, which says how the counter runs. *Lost by keeping only it:* "from 0" is also at 533 ("starting at 0"), so nothing. *Call:* certain.

**2.10** — §3, lines 539 to 540 (the comments "version: 1 for the first routes act, then the previous version plus one"; "absent only for version 1") and 549 ("Version 0 is no version… Routes acts form their own chain: each names the one before it, and its version is exactly one more."). *Better:* 549, which gives the answers. *Lost:* nothing. *Call:* likely.

**2.11** — §4.1, rule 1 (628), "MUST be signed by the signing key it declares, and MUST declare at least one home", and genesis checks 2 and 3 (639, 640). *Better:* the rule, which carries the MUSTs. *Lost by keeping only it:* the place in the ordered procedure. These differ in kind (rule against procedure) but state one requirement. *Call:* likely.

**2.12** — §4.1, rule 2 (630), "a threshold greater than half the distinct operators… with a single operator's homes counted as one", and genesis check 4 (641), "a threshold is greater than half the number of distinct operators and no greater than that number. Homes are counted per operator: several homes run by one operator count as one." *Better:* check 4, which adds the upper bound. *Lost by keeping only it:* the default's formula ("n divided by 2, rounded down, plus 1"). *Call:* likely.

**2.13** — §4.2, rule 5 (650), "it MUST check that the signature is valid for the key it names, and, for an everyday act, that its binding names an act of the signer's identity chain that bound that key and counts", against step 4 of the checks on every act (665) and everyday check 2 (670). *Better:* the checks, which give the answers. *Lost by keeping only them:* the MUST, and rule 5 is the one the frame's signing bullet points to ("(Identity, rules 1, 5 and 27)"). *Call:* likely.

**2.14** — §4.2, rule 9 (658) and step 4 of the checks on every act (665): a scheme the verifier does not implement makes the act unchecked. This is the Identity half of L7's C13 (item 7's repeats). *Better:* 665, inside the procedure. *Lost by keeping only it:* the rule's "never valid", and the client half of rule 9. *Call:* certain. See also 2.27 for line 387.

**2.15** — §4.3, rules 14 and 15 (681, 683), and "Which value counts", 4 (701), "a link counts when a valid claim and a valid confirmation by the identity it names both exist, and no valid termination by either side names the claim". *What differs:* 701 names a confirmation "by the identity it names", while rule 14 also admits "a proof from the other protocol". *Better:* the rules. *Call:* unsure (scope differs).

**2.16** — §4.5, rule 27 (739) and rotation checks 2, 3 and 4 (761 to 763): the predecessor at position minus one; the revealed key hashing to the commitment; a next commitment. *Better:* the checks, which give the formula. *Lost by keeping only them:* the rule's number, which the frame's signing bullet cites. *Call:* likely.

**2.17** — §4.8, rule 44 (836) and "Conflicting home receipts" (840 to 842). A conflict is defined twice: "Two home receipts that pass home receipt check 1, from the same home, for different acts at the same position" against "from the same operator, for the same identity and chain position but different acts". Both say the pair is left out, and "the position is a fork none resolves while the conflict stands" against "the position is a fork none resolves meanwhile". *Better:* the procedure (840), which adds "even if they come from different relays of that operator". *Lost by keeping only it:* rule 44's "Anyone may publish the pair, and clients SHOULD flag the home to the owner". *Call:* certain.

**2.18** — §4.8, rule 45 (838) and step 3 of "Conflicting home receipts" (844). "Its home receipts then count for nothing for that identity at later positions" against "From then on, its home receipts count for nothing for that identity at positions after that one". Also rule 45's "Its two home receipts are left out at that position before proof and after it (rule 44)" against step 1 (842). *Better:* rule 45, which says when proof holds. *Lost by keeping only it:* step 3's "Its home receipts at earlier positions keep counting". Unsure in part: step 2 (843, when a conflict ends) and rule 45's "A conflict survives once…" state one condition from two sides. *Call:* certain for the first pair; unsure for 843.

**2.19** — §4.11, "Finality" (887), "Finality never reaches past step 2 of the homeless procedure: a rotation that counts under the old home rule at the same position beats the homeless rotation, final or not (rule 54)", and rule 54 (889), "A rotation that counts under the old home rule always beats a homeless rotation at the same position, even one made final by the next rotation." *Better:* rule 54. *Lost by keeping only it:* nothing; 887 already cites it. *Call:* certain.

**2.20** — §4.11, "Re-homed without audit" (891), "It is never made final by the next rotation: steps 2 and 3 keep applying, so a valid objection… undoes it whenever it surfaces, and with it every rotation built on it", and rule 55 (893), "is never made final by the next rotation: a valid objection makes it not valid, and every rotation built on it, whenever the objection surfaces". *Better:* rule 55, shorter, with the answer. *Lost by keeping only it:* 891's reason ("steps 2 and 3 keep applying") and its tail (the position checked anew; when it becomes final). *Call:* certain.

**2.21** — §4.10, rule 53 (879), "A homeless rotation endorsed with the owner's current signing key cannot be made not valid by an objection", and "Escape with both keys" (881), "objections do not undo it". *Better:* 881, which names the steps that do and do not apply. *Lost by keeping only it:* the rule's number and "An owner holding both keys can always leave homes that refuse them." *Call:* likely.

**2.22** — §4.7, "An end gives no authority… a link confirmed while the identity was alive is what shows both sides (rule 14)" (822), and the commentary (824), "An end is not the way to say where else the holder is while the identity lives: that is a link (rule 14)." *What differs:* 822 is the text's own statement; 824 is commentary, which makes no rule. *Call:* unsure.

### Across sections of this chapter (42)

**2.23** — 306 (§1), "An identity is the act id of its genesis (the frame, §3), and never changes"; 316 (§2), "The identity is its act id (the frame, §3)"; 497 (§3), "The identity is the act id of the genesis." *Better:* 316, the definition. *Lost by keeping only it:* "and never changes" (306). *Call:* certain.

**2.24** — 304 (§1), "Every format of Identity is closed (the frame, §3)", and 374 (§3), the closed-map bullet (L7's C27, inside Identity). *Better:* 374, which says what closed means. *Lost by keeping only it:* the purpose's statement about Identity's own formats. *Call:* likely.

**2.25** — 318 (§2), "It never adds to the identity chain", and 320 (§2), "Only the chain key adds to it", against rule 6 (652) and rule 7 (654). *Better:* the rules, which carry the MUST and the answer. *Lost by keeping only them:* the definitions read whole without them. *Call:* likely.

**2.26** — Self-hosting, said in five places. 332 (§2), "trusted on its own signatures". Rule 4 (634, §4.1), whose last sentence is "Two rotations served at one position of a self-hosted identity are a fork nothing resolves: no rotation counts there, and the owner leaves it by the escape". 729 (§4.4), "A self-hosted home signs no home receipts: the rotation the identity itself serves stands in for one". 741 (§4.5, rule 28), "A self-hosted identity's rotation counts on the rotation alone". Step 2 of "Which rotation counts" (771, §4.5), "two different rotations served at one position are a fork nothing resolves: no rotation counts there, and the owner leaves it by the escape (rule 4)", nearly word for word rule 4's. Inside §4.5, 741 and 771 also repeat each other. *Better:* rule 4, the one rule. *Lost by keeping only it:* the procedure's step needs its self-hosted case to be complete. *Call:* certain for rule 4 against 771; likely for the rest.

**2.27** — 387 (§3), "A verifier that does not implement a scheme answers **unchecked** for the act, never valid (rule 9)", against rule 9 (658) and step 4 (665) (2.14). This is the Identity half of L7's C13. *Better:* rule 9. *Lost by keeping only it:* the schemes' paragraph would lose its own statement of what an unknown scheme means. *Call:* certain.

**2.28** — 322 and 323 (§2): an everyday act "carries `signer`, `binding` and `prev`". Against everyday check 1 (669), "`signer`, `binding` and `prev` are present". *Better:* the check. *Lost:* nothing; the definition stays readable. *Call:* likely.

**2.29** — 361 (§2), "Where a check below says what a failure means, that is the answer; where it does not, the failure makes the act invalid", and 648 (§4.2), "Where a procedure does not say what a failure means, the failure makes the act invalid." *Better:* 648, at the procedures. *Lost:* nothing. *Call:* certain.

**2.30** — Unchecked for want of acts. 363 (§2): "the line below a kept tip, which it cannot rebuild"; "An act the verifier does not hold is unchecked to it…". 648 (§4.2): "A check the verifier cannot run… makes the act **unchecked**, not invalid". Check 7 (766, §4.5): "what lies below it is unchecked to the verifier (§4.6)". 810 (§4.6): "One that does not… answers **unchecked**, never valid or not valid or invalid, unless a rule it can apply shows the act invalid… An act the verifier does not hold is unchecked to it". 924 (§6): "A verifier that cannot rebuild a kept line answers unchecked, never not valid". *Better:* 810, the whole statement. *Lost by keeping only it:* 363's list of cases in one place (homes, a scheme). *Call:* certain for 363 against 810; likely for the rest.

**2.31** — As shown, and nothing binding on one's own attempts. 366 (§2): "an answer that rests on the verifier's own attempt to reach a home is given as shown, naming the attempt (§4.11)". 808 (§4.6): "An answer that rests on the verifier's own failed attempts to reach a home is given **as shown**, naming the attempt… reading and following the identity MAY rest on it, and nothing else MAY". 860 (§4.9, rule 52): "Nothing binding may rest on it again (§4.11)". 891 (§4.11): "MUST be answered **as shown**, naming the attempt, and nothing binding may rely on it, as §4.6 says… for every purpose but reading and following the identity and its everyday acts, the answer is **unchecked**". *Better:* 808, the rule. *Lost by keeping only it:* 891's "and its everyday acts", a difference in scope (808 says "reading and following the identity"), and 891's MUST. *Call:* likely; unsure on the scope difference.

**2.32** — 330 (§2), "A relay is not an identity: it is operated by one", and 733 (§4.4), "A home is named by its operator's identity; a relay has none of its own (the frame, §7, §9)." *Better:* 733, cited. *Lost:* nothing. *Call:* certain. See 1.6.

**2.33** — The address hint: 330 (§2), "a text that says where the home can be reached and is never checked", and 733 (§4.4), "An address hint is where the home can be reached. It is not checked". *Better:* 733, which gives the reason ("the operator's identity is what counts, and the operator announces a new address through its own routes"). *Lost by keeping only it:* the definition at first use. *Call:* certain.

**2.34** — 330 (§2), "A home checks what it stores and signs home receipts for it, and never signs for the owner", against rules 18 and 20 (705, 709). *Better:* the rules, with their MUSTs. *Lost by keeping only them:* "never signs for the owner", which stands only at 330. *Call:* likely.

**2.35** — Operators counted as one. 331 (§2), "Homes are counted per operator"; rule 2 (630, §4.1), "with a single operator's homes counted as one"; genesis check 4 (641, §4.1), "Homes are counted per operator: several homes run by one operator count as one". Rule 2 and check 4 are also inside one section. *Better:* 641. *Lost:* nothing. *Call:* certain.

**2.36** — 333 (§2), the home receipt is "the first valid act it accepted at that position", and rule 30 (752, §4.5), "The first valid rotation a home holds wins at that home, and its home receipt fixes that order." *Better:* rule 30. *Lost:* nothing. *Call:* likely.

**2.37** — The declarations slot. 345 (§2), "The layers' parts and cMIPs' specifications define the kinds and what they mean; Identity carries the slot, and only the chain key changes it". 492 (§3), comment, "declarations, of the kinds the layers' parts and cMIPs' specifications define". Rule 31 (754, §4.5), "The layers' parts and cMIPs' specifications define the kinds and what they mean." 345 and 754 match word for word in that clause. *Better:* rule 31. *Lost by keeping only it:* "Identity carries the slot" (345). *For a cMIP's author:* this is words that author needs beside the slot; whichever place keeps it, it must stay beside the slot's format. *Call:* certain.

**2.38** — Which declaration counts. "Which value counts", 1 (698, §4.3): "for each specification and kind, the entry in the counting identity-chain act with the highest position counts. A null value means the kind is not declared." Rule 31 (754, §4.5): "The latest such entry of each kind counts; a null value removes the kind." Also the comments at 454 ("null removes the kind") and 511 ("replacing those of the same kind"). *What differs:* 698 keys by specification and kind; 754 by kind only. *Better:* 698, the more exact. *Lost by keeping only it:* rule 31's rule form. *Call:* likely; unsure in scope.

**2.39** — 336 and 337 (§2), the auditor "checks that a home's new log summary extends the one before, cosigns it… It need run no relay", and the audit definition. Against rule 56 (897, §4.12), "An auditor is any identity the owner declares; it need run no relay", and step 2 (902), "An auditor MUST check a consistency proof from the last summary of that home it cosigned before cosigning a new one". *Better:* the rule and the step. *Lost by keeping only them:* nothing. *Call:* certain for "need run no relay"; likely for the rest.

**2.40** — 897 (§4.12, rule 56), "The requirement is declared in a genesis or a rotation, so only the chain key can change it", against 345 and rule 31 (declarations ride on the chain key). *What differs:* audit is its own field (5 or 10), not a declaration, so these are two facts of one kind. *Call:* unsure.

**2.41** — Home receipt check 4 (726, §4.4), "Where the position is a fork of two rotations revealing the same chain key, each is checked under the audit requirement in effect before the position; a rotation alone at its position is checked under the requirement it declares, or… the one in effect before it". Against rule 56 (897, §4.12), "Home receipts for a rotation are checked under the requirement that rotation declares, or inherits if it declares none… at a position that is a fork of two rotations revealing the same chain key, under the requirement in effect before the position (home receipt check 4)". *Better:* check 4. *Lost by keeping only it:* rule 56's reason, "so an owner can always drop or replace auditors who have stopped cosigning". *Call:* likely. A restatement with a citation, not a citation alone.

**2.42** — 319 (§2, included commentary), "The chain key is single use, and has no place in a client", against rule 32 (756, §4.5), "a separate key Module the chain key, which has no place in a client", and rule 29 (743), "MUST NOT sign a second, different rotation with the same chain key". *What differs:* commentary against client conformance; the commentary makes no rule. *Call:* unsure.

**2.43** — Route (342, §2) against the routes format's comments (545, 546, §3); Name (343, §2) against the name format's comment (556, §3), "the naming cMIP that defines its form and resolution (task 2)". *Better:* the definitions. *Lost:* nothing; the comments are reading aids. *Call:* likely.

**2.44** — The escape endorsement. 355 (§2), "signed with the owner's current signing key… with it the rotation carries both of the owner's keys". 478 (§3, table), "the owner's current signing key". 883 (§4.10), "It is signed by the owner's current signing key… A homeless rotation with an endorsement carries both of the owner's keys". *Better:* 883, which says which key ("the one bound by the identity-chain act just before the homeless rotation"). *Lost by keeping only it:* the definition at first use. *Call:* certain.

**2.45** — 798 (§4.6), "Each rotation applies only to the acts signed with the key it replaces, except an escape endorsement naming that rotation, to which it never applies". Against everyday check 3 (671, §4.2), "A rotation applies only to acts signed with the key it replaces", and 883 (§4.10), "The rotation it endorses never applies to an escape endorsement (rules 33 to 35)". *Better:* 798. *Lost by keeping only it:* 883's reason, "the endorsement cannot lie in that rotation's kept ancestry". *Call:* certain.

**2.46** — Acts bound to an abandoned rotation are answered as rule 34. Everyday check 2 (670, §4.2), "A fork of the identity chain" (777, §4.5), and 883 (§4.10), "the acts bound to it are checked as everyday check 2 says". *Better:* 670. *Lost:* nothing; 777 and 883 cite it. *Call:* likely; 883 is near a citation.

**2.47** — `IDENTITY`. Line 391 (§3), "For the acts below it is written `IDENTITY`: this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text." Line 923 (§6), "(`IDENTITY`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text." Word for word. *Better:* 391, in place. *Lost by keeping only it:* §6's list of open parameters would lose an entry, or keep only a pointer. *Call:* certain.

**2.48** — Every act of Identity is public. 421 (§3), "Every act of Identity is a public act, except a private link (rule 17)." Check 2 (663, §4.2), "Check that it is public, save a private link (rule 17)". Rule 17 (687, §4.3), "Every act of Identity is a public act, except a link's claim, confirmation and termination (types 6 to 8), which MAY be private". *Better:* rule 17. *Lost by keeping only it:* 421's place in the formats. *Call:* certain for 421 against 687.

**2.49** — 571 (§3), "A private link is stored as private acts, their keys delivered in sealed containers (Envelopes, §4.3)", against rule 17 (687, §4.3). *Better:* rule 17. *Lost:* nothing. *Call:* likely.

**2.50** — Format prose against the checks. The genesis (497, §3: "Outside: no `signer` or `binding`. Inside: … with no `prev` or `objects`") against genesis check 1 (638, §4.1). The rotation (520, §3: "Outside: `signer`, no `binding`… with no `prev`… Field 1 is at least 1. A rotation carrying field 11 carries field 6") against rotation checks 1 and 4 (760, 763) and homeless step 1 (864). *Better:* the checks. *Lost by keeping only them:* each format read whole beside its CDDL. *Call:* likely.

**2.51** — Forks named. 364 (§2), "two acts of one identity chain at one position, or two acts of the Routes type (type 3) naming one predecessor", against 777 (§4.5), "Two rotations at one position are a **fork** of the chain (the frame, §3)", and 699 (§4.3), "Two valid routes acts naming the same predecessor, or two of version 1, are a **fork** of the routes chain". *Better:* 777 and 699, each with what resolves it. *Lost by keeping only them:* 364's single list. *Call:* likely.

**2.52** — A rotation not counting yet. Rule 28 (741, §4.5), "it, and every act bound to its new key, are **unchecked**, naming the home receipts lacking", against everyday check 2 (670, §4.2), "the act is **unchecked**, naming the rotation and the home receipts lacking, until that rotation counts". *What differs:* 670 also names the rotation. *Call:* unsure.

**2.53** — After an end. Step 6 of "Which rotation counts" (775, §4.5), "a rotation at a later position is **not valid**, naming §4.7 and the rotation that carries the end". Everyday check 2's last sentence (670, §4.2), "Where the binding names the rotation that carries an end that counts, or a rotation after it, the act is **not valid**, naming §4.7…". "One way" (820, §4.7), "a rotation at a later position of its chain, and every act whose binding names the rotation that carries the end or a later rotation, is **not valid**…". 820 cites the other two. *Better:* 820, the end's own section. *Lost by keeping only it:* the procedures would lose their steps (648 lists them as procedures run in order). *Call:* certain. Also 820's last sentence restates rules 33 and 34 with citations; unsure whether that is a repeat or a pointer.

**2.54** — The fork's way out, said twice. Rule 29's second exception (746, §4.5) lists "at a self-hosted home, rule 4; where one home's conflicting home receipts leave the other homes short of the rule, rule 44; or where competing rotations each miss the home rule, rule 40". 881 (§4.10) lists the same three, "at a self-hosted home (rule 4), where one home's conflict leaves the others short of the rule (rule 44), or where competing rotations each miss the home rule (rule 40)". *Better:* 746, with "each allowed once". *Lost by keeping only it:* 881's "the endorsement lists both as abandoned". *Call:* certain.

**2.55** — The old homes' rotation beats a homeless one. Homeless step 2 (865, §4.9), "A rotation that does, whenever its home receipts appear, beats the homeless rotation". 881 (§4.10), "a rotation that counts under the old home rule at the same position still beats it, except a rotation the endorsement lists as abandoned". Rule 54 (889, §4.11), and 887 (2.19). *Better:* rule 54. *Lost by keeping only it:* 881's exception for an abandoned rotation. *Call:* certain for 865 against 889.

**2.56** — Every rotation built on it, not valid. Rule 49 (854, §4.9), "makes a homeless rotation **not valid**, and with it every rotation built on it, not valid too, never invalid", against 891 and rule 55 (§4.11; 2.3, 2.20). *Better:* rule 49, with "never invalid". *Lost:* nothing. *Call:* likely.

**2.57** — Evidence counts only while its signer's chain keeps it. 804 (§4.6) is the general statement. Instances: objection and absence checks, 1 (874, §4.9), "counts only while its signer's chain keeps it valid: one its signer's rotation left out is shown, undoes nothing and proves nothing gone"; log summaries and audits, 3 (903, §4.12), "only while its signer's chain keeps it valid: one the auditor's rotation left out protects no home receipt". *Better:* 804. *Lost by keeping only it:* the specific consequences ("proves nothing gone", "protects no home receipt"). *Call:* likely.

**2.58** — Closure. 354 (§2), "a declaration… that the home stops serving every identity". 514 (§3), comment, "closure: the signer's home stops serving every identity". Check 6 (765, §4.5). Rule 50 (856, §4.9), "Closure ends the signer's role as a home operator for good". *Better:* rule 50. *Lost by keeping only it:* "every identity", and 856's "does not affect the signer's own sequences or identity", which stands only there. *Call:* likely. See 3.1.

**2.59** — A self-hosted home is never gone. Rule 4 (634, §4.1), "its old home, the identity itself, is never gone (step 4)", and step 4 (867, §4.9), "A self-hosted home is never gone: the owner is the home, and re-homes by serving a rotation from anywhere." *Better:* 867, with its reason. *Lost:* nothing; rule 4 cites it. *Call:* likely.

**2.60** — Proofs and transport. 585 (§3), "Proofs are not acts. How a client asks a home for them is transport's, which is not specified (the frame, §7; Development, §3, "A relay program"); what a verifier checks of a proof it is handed, in this encoding, is the core's". 905 (§4.12), "Proofs are not acts: a home serves them on request… The core defines only the acts, and the yes-or-no checks". 925 (§6), "transport's, which is not specified (the frame, §7; Development, §3, "A relay program"). The core fixes only what a verifier checks of what it is handed". *Better:* 925, which covers every request. *Lost by keeping only it:* 585's statement beside the proofs' formats. *Call:* certain for 585 against 925.

**2.61** — The same answer for every verifier. 709 (§4.4), "The core decides alike on the same evidence and does not promise the same evidence". 779 (§4.5), "Two verifiers holding the same acts and evidence, and having made the same attempts to reach homes (§4.6), state the same reason". 808 (§4.6), "MUST give the same answer to every conforming verifier holding the same…". *What differs:* 709 is about what evidence is promised, 779 about the stated reason, 808 about every answer. *Call:* unsure.

**2.62** — The market. 709 (§4.4), "completeness and freshness are the market's", and 905 (§4.12), "How often homes publish summaries, and which homes audit which, is left to the homes and the market." *What differs:* the subject (evidence against publication). *Call:* unsure.

**2.63** — Rule 2's default against rule 41 (830, §4.8), "With several homes and no declared rule, the default of rule 2 applies", and step 1 of "Which rotation counts" (770), "If several homes are declared and no rule, the default of rule 2 applies." *Better:* rule 2. *Lost by keeping only it:* rule 41 is a numbered rule whose whole body points to rule 2. Cutting it would leave a number unwritten. *Call:* unsure (each is a citation in rule form).

**2.64** — Log summaries and audits, steps 1 and 2 (901, 902, §4.12). Step 1: "auditors MUST NOT cosign further summaries of that home". Step 2: an auditor "MUST NOT cosign two summaries of the same home of which neither extends the other". *What differs:* step 1 binds after a home has signed two that do not extend; step 2 binds the auditor's own pair. *Call:* unsure.

---

## Part 3. What could not be placed

**3.1** — Lines 345 and 354, "**Declaration**: an entry of the **declarations slot**…" and "**Closure**: a declaration, carried in a rotation of a home's operator". Closure is field 12, a flag (514; "A closure flag", 765), not an entry of the slot (field 8). The defined word may be used in its ordinary sense here. Rule 50 (856), "A rotation MAY declare closure", reads the same way. Inferred, unsure.

**3.2** — Line 308, "no rule of Identity needs an act of a layer above". Against it: private links are "private acts, their keys delivered in sealed containers (Envelopes, §4.3)" (571) and rule 17 (687); 435 reads a fork "as Envelopes reads it (Envelopes, rule 15)"; `mkey` and `mwork` (403, 405) name Envelopes' formats. Whether these are pointers or a dependence of layer 0 on a layer above could not be placed. Inferred, unsure.

**3.3** — Line 662, step 1 of the checks on every act, "reject it unless it is deterministic CBOR in the frame's shape (the frame, rule 1)". It names no answer. His word of 14 December (21:30, "Not an act yes") makes "not an act" the answer for bytes outside the shape. Whether "reject" is that answer could not be told from this chapter alone. Traced.

**3.4** — Line 366 cites "(the frame, §5, rule 1)" and line 662 cites "(the frame, rule 1)". These are the two numberings in the frame, M7's question for the frame's lister, both met in Identity. From this chapter alone it cannot be told whether they name one rule or two. Traced.

**3.5** — Line 818, "**The end.** An end is a declaration (rule 31) under this part, `IDENTITY`, of kind 0". The sweep brief names "an identity's end against Development's rule 27" among places where the test will not decide. Development was not read; by the ownership list ("how it ends") the end is Identity's. Inferred, unsure.

**3.6** — Line 312, "no word the frame defines is defined again", beside "The answers" (359 to 366), which says what each frame answer means for Identity and gives Fork its own entry (364). Whether glossing an answer is defining it again could not be placed. See 1.9 to 1.12. Inferred, unsure.

**3.7** — Line 417, the heading "The envelope", over a paragraph that restates the frame's shape (419). He arrived on 14 December (18:17) at "Envelopes is the layer; the envelope is the actual packet of bytes" leaving the frame, the lead placing it in Envelopes' definitions. The heading uses a word another chapter defines. Inferred, unsure.

**3.8** — Lines 437 to 440, the CDDL block of `hash` and `scheme`, stands under "The envelope" after the `objects` table, not under "Shared parts" (442). The placement inside the chapter has no stated reason. Inferred, unsure.

**3.9** — Line 374, the closed-map bullet, now a list of one under "Encoding and conventions" after M7 moved its siblings. The shape the moves left. Traced.

**3.10** — Rules binding clients that are not marked client conformance. Rule 14 (681), "clients MUST NOT display it as a link". Rules 21 and 23 (711, 715). "Which value counts", 2 (699), "clients use the last act before the fork and warn the owner". Rule 44 (836) and step 1 at 901, "clients SHOULD flag the home". Rules 3, 25, 29, 32, 35 and 52 are so marked. This is for the frame's lister's second brief (client conformance as a convention). Counted: six unmarked places.

**3.11** — Line 317 and line 860: his reading of the costs at Owner and at rule 52 is in a ledger entry spanning 12 and 14 December. This lister cannot tell on which day each was read, and marks both as his wording all the same. Traced.

---

## Questions for the MOR lead

One at a time, the largest first, each with this lister's lean. None is for Nobody, allegedly: a list decides nothing.

1. **"Written for people" (393 to 415; 1.17 to 1.19).** Does the section become the frame's as one unit? It is seven of L7's units, a convention every part uses. *Lean:* yes, whole and unsplit, with Identity keeping a pointer. The where-it-lives form goes with it, its checksum and hints being the form's. Line 415 stays where a cMIP's author reads the form.

2. **What "inside a section" covers (Part 2).** May the mover take up repeats across the sections of one chapter (42 here), or only those inside a paragraph or one numbered section (22)? *Lean:* both are listed. His "outside of their section" uses "section" for a chapter, so the wider reading fits his words. The across-section items whose two places are a rule and a procedure listed at 648 are the mover's hardest; it should treat them last.

3. **The answers block (359 to 366; 1.9 to 1.12).** Do the general sentences of invalid, not valid, unchecked and as shown stay in Identity? *Lean:* Identity keeps its own cases. The general sentences go to the eighth reader against the frame's §5, and are cut here only where the frame says each.

4. **"The checks on every act" (660 to 665; 1.27).** *Lean:* Identity keeps step 2's "public, save a private link" and step 4's schemes. Steps 1 and 3 point to the frame's order of checks, once the eighth reader confirms the frame says the same.

5. **The home's duties and custody (1.31, 1.33, 1.34, 1.37).** These are the scribe's expectation (ii). *Lean:* they stay in Identity. The home is a role Identity defines and its receipts are Identity's acts, and the custody rules are client conformance, each rule its layer's. The tension with 917 ("backup and recovery are Modules") goes to the eighth reader. If any moves, it is one restructure, and his.

6. **The hashes paragraph (376; 1.14, 1.15).** *Lean:* `MOR/act` and the tagged-hash recipe go to the frame with the act id. `MOR/safety` and the Merkle tree stay.

7. **The closed-map bullet (374; 1.13, 2.24), M7's question.** *Lean:* to the frame. Whatever it says that the frame's Closed formats bullet does not (a key that is not an unsigned integer; duplicate keys) goes with it. Line 304's "Every format of Identity is closed (the frame, §3)" stays as Identity's pointer.

8. **The direction (3.2).** Identity says no rule of it needs a layer above, yet private links lean on Envelopes' sealing. *Lean:* name it to him as a possible flaw, as CLAUDE.md asks of flaws in a MIR. Do not settle it in a move.

9. **The shared definitions (1.3 to 1.5, 1.7).** These are sequence, position, binding and the address hint. *Lean:* Identity keeps sequence and binding as their first user, the frame citing them. "Position" is listed for its two senses. The address hint stays as Identity's kind of the frame's Hint, its "never checked" pointing to the frame. The eighth reader says which.

10. **Numbered rules that repeat a neighbour (2.17 to 2.20, 2.63).** These are rules 41, 44, 45, 54 and 55 against the procedures beside them. *Lean:* keep the numbered rules whole. Where a procedure repeats one, the procedure's sentence becomes a pointer to the rule. The procedure keeps its place in the list at 648, since 648 names it as one a verifier runs in order.

11. **Rule 9's layer half (1.26).** *Lean:* if the frame's §2 already says it, rule 9 keeps only the scheme half and points to the frame for the layers. Otherwise it stays. The eighth reader checks.

12. **"Closure: a declaration" (3.1).** *Lean:* raise it as a word clash for the mover's note, without changing any field. Closure is field 12, a flag, while "declaration" is defined as an entry of the slot.

13. **Rule 12's held-fully sentence (1.28).** *Lean:* it stays as placed by "Decided already". It is listed only so the eighth reader sees it restates the frame's bullet, his wording kept.

14. **The codemeister's note in §6 (924; 1.40).** *Lean:* "(to check: the codemeister's to write, in a session of its own)" goes to the companion or the lead's notes. The open parameter stays.
