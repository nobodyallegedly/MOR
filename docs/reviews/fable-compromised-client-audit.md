I am Fable 5.1, a model, not a person: an audit shows what the texts hold, never what MOR must be.

# A client that renders carelessly, holds keys and money, and is taken over: what MOR's texts say

*An audit, 10 December 2026, prepared by the research window for the MOR lead (Machine, allegedly) and relayed to Nobody, allegedly, under the wish of this stint: "We’re working towards a final draft." In his words, as relayed by the MOR lead: "An audit is research in my mind." and "Research was not meant to take action, but just to explore". Nothing here is a decision; nothing in `spec/`, `core/`, the vectors or any other file of the repository was changed. This file is the only thing this session commits. Where this audit touches Agreements, his warning stands first, exact: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".*

*Each claim is marked: **traced** (a rule quoted, text and section named), **counted** (a list or table shown), **sourced** (an outside source, with author or body, title, date and link, and whether it was read in full, in part, or cited from what I know), or **inferred** (my reading, from what, with a range out of 100). Every "Arrived at (to check)" line of the ledger is the MOR lead's reading. The request that opened this audit was signed "Fable" and relayed on 10 December at 21:09; it is not in the ledger, and nothing in it is read as his words. Its instruction is kept exact: "Don't soften it — if the design only holds because "clients should be careful," that's a finding."*

## In plain words first

A client is the program a person uses: it holds their keys, shows them what others wrote, and signs and pays for them. In the incident this audit starts from, a web client of another protocol showed what strangers wrote without cleaning it, and what strangers wrote was a program; that program ran inside the client, where the keys and the wallet connections were, and took them.

MOR's core cannot stop a third party's client from doing the same, and the texts never claim it can. What the texts do is three things. First, they make the content of an act bytes to every verifier and every relay: a relay reads nothing of it, a verifier reads fields and never content, and nothing a person is shown is ever a rule. Second, they split the keys: the key a client uses every day can sign a great deal, but it can never change who the identity is, where its money is kept safe, who succeeds it, or which homes guard it; those need a second key that the texts say should live elsewhere. Third, after a theft, one act with that second key voids everything the thief signed, however much of it there is, unless someone else relied on it, in which case it stays visible as a dispute.

Where the texts leave the job to the client, they say so, every time, with the words "client conformance" and "no verifier can check this". That honesty is the design. It is also, in the request's words, the finding: the warnings before signing, the comparison of the header by eye, the payer's client paying "only there", the chain key kept on another device, the detection of a theft itself, all run through the very program this audit assumes is taken. Nineteen findings follow. One of them touches the way out, and is placed where his rule puts it: the whole containment rests on one sentence that says the two keys "SHOULD" be kept apart. The rest are costs to state plainly or notes for the MOR2 case study and for Dubsar's documents, where clients live.

What could not be verified about the incident is said in section 1 and again at the end: whether the makers announced a fix, whether a fix was found incomplete, and whether their site runs the code their repository holds.

## 1. The incident, from primary sources, dated

**The class of failure, and nothing more.** A client showed, as part of a page, text that an event carried, without making it inert; the text contained a program; the program ran with the client's own powers. By every account read, no server of that protocol was breached, no relay was broken, and no signature was forged: the client was the whole of the failure. No payload, token, script or selector is reproduced or described here, in whole or in part. **Sourced and inferred** (the class, from the issue's title and the fix commit's subject, read in part; 90 of 100).

**Timeline, as the sources give it** (all times UTC where the source gives one). **Counted.**

| When | What | Who says so | How read |
| --- | --- | --- | --- |
| 2026-12-09 | A worm spreads through the Primal web client, taking nsecs, remote-signer and wallet-connection strings, draining connected wallets and reposting itself through the victims' signers | An outside reporter (login ReedBTC) in a third-party repository, ChadFarrow/boostmebitch, issue 877, "Security hardening recommendations after the Primal worm", opened 2026-12-10 | read in part, by a fetch agent |
| 2026-12-10, 02:54 | Issue 253 on PrimalHQ/primal-web-app is filed, titled "Malicious event attempts to sign an event!", label "bug", by login alopatindev, whose association with the repository is none; 10 comments by 19:21 the same day; still open | GitHub's own record of the issue (its metadata through the public API, read by a fetch agent; the comments were not read) | read in part |
| 2026-12-10, 10:25 | A commit lands on the makers' default branch, by login pritk, whose subject names issue 253 and says what it changes: links and embeds restricted to web addresses and the services' own hosts, and zap messages sanitised "last" (a short phrase of the subject) | The makers' repository, commit log (shallow clone, messages only; no diff read) | read in part |
| 2026-12-10, 10:52 | The version is tagged 3.0.133 by the committer who tags every release in the log | The makers' repository, commit log | read in part |
| 2026-12-10 | The incident is reported as a worm on Primal's web client; a fix is said to have been announced and then found not isolated | The request relayed at 21:09; news pages found by web search (ChainCatcher, "Malicious scripts are said to exploit Primal..."; finwire.io, "Primal Web Malicious Script Reportedly Targets Nostr Users"), both dated 2026-12-10 by the search | cited from search excerpts; the pages themselves could not be reached |

**What the makers' own record shows.** **Sourced**, read in part:

- No release notes: the repository's releases page holds none.
- No security advisory: the advisories page holds none.
- No statement reachable: primal.net could not be resolved from this session (below).
- One commit on the default branch referencing issue 253, dated 2026-12-10, 10:25, and a version tag 27 minutes later. A fetch agent read the commit's page: a one-line message, no release label on the page. Whether the login that authored the fix is a maintainer is not shown on any page read; that the commit is on the default branch and was followed at once by the regular release tag is read as the makers' acceptance of it, **inferred**, 80 of 100.
- An earlier issue, number 38 of 2023-10-20, by an outside login, reports unsafe use of raw HTML insertion and inadequate sanitising in the same client; its state was not shown. A commit of 2026-08-13 updates the sanitising library. Both predate the incident and are not described by any source as the same flaw. **Sourced**, read in part.

**What is confirmed, and by whom.** That the makers changed how links, embeds and zap messages are handled on 2026-12-10, naming issue 253: confirmed by their commit log. That a worm spread on 2026-12-09, what it took, and that it moved funds: reported by outside reporters only (the third-party issue of 2026-12-10 and two news pages found by search); no maker's page read confirms or denies it. That a fix was announced: nothing read shows an announcement. That a fix was found incomplete or "not isolated": nothing read shows this; the request says it, and the MOR lead's own check of 10 December said the makers had "not yet confirmed or patched". On the evidence read, the makers patched their repository on the morning of 10 December and said nothing in it; whether the site a person opens runs that code cannot be known from here. The research window's dating (the spread on 9 December, the issue on 10 December) is confirmed by the sources read.

**What cannot be known from this session**: whether the makers made any statement, anywhere, and what it said; whether the version tagged is what primal.net serves; whether the commit closes the path (its diff was deliberately not read; the brief forbids describing the exploit, and a sanitiser's diff is one half of it); the scale of the loss; the content of the ten comments on issue 253; who the login that filed the issue is.

**Hosts that refused, and were not gone around.** **Counted.**

| Host or address | What happened |
| --- | --- |
| primal.net (its front page and its blog) | DNS failure from the session's network: not resolved. Not retried. Primal's own statements, if any, were therefore not read. |
| www.chaincatcher.com | DNS failure. The article is cited from the search excerpt only. |
| finwire.io | DNS failure. Cited from the search excerpt only. |
| damus.io (a note found by search, a user's report of a zap carrying code) | DNS failure. Not read; not cited for any claim. |
| api.github.com, from this session's shell (`curl`) | Refused by the session's proxy: GitHub access to that repository is not enabled for this session. The refusal named `add_repo` as the remedy; called with read access, it answered that the repository is public and readable by anonymous git clone only, attaching nothing. The clone was made and the commit log read; the issue's body was not reachable this way. A fetch agent's request to the same API address was answered. This audit uses what it answered (the issue's metadata) and says so here, so the lead can judge whether that counts as going around the shell's refusal; the body's content is not used beyond the class of failure already in the title. |
| github.com issue pages | Loaded, but GitHub renders an issue's body client-side, so the fetch saw navigation only. Not a refusal. |

Three leads from the web search proved unrelated when read: a profile-rendering fix in GBKS/nosta-me (pull request 107, merged 2026-09-18), a key-handling issue in diogel-io/porwr (issue 240, October 2026), and a gist of tips whose revisions end in 2023. They are listed so nobody takes the search's grouping for evidence. **Sourced**, read in part.

## 2. The request's four readings, in MOR's words

The MOR lead read the request's words into the texts' (to check). Each is checked. **Traced.**

| The request's word | The lead's reading | Holds? |
| --- | --- | --- |
| "MIPs" | the MIR's texts | Holds in intent. One clash: in Development draft 12 a **MIP** is "A proposal toward a successor protocol", kind 8 of a specification (Words used, "MIP"). Read literally, "MIPs" would mean MOR 2's drafts. Say "the MIR's texts" or "the parts". |
| "safety key" | the chain key | Holds. The chain key is committed under the tag `MOR/safety` (Identity draft 16, Part three, "Chain key commitment"), which is where the request's word comes from. |
| "rewards attach to settlements" | Money's invoices and receipts | Holds for "settlements": an invoice is "settled or not settled" (Money draft 15, rule 15). "Rewards" is no word of Money's: what is paid to whom beyond the invoice's amount is "the split cMIP's, by its own rules" (Money rule 13), under Agreements' task K1. |
| "Production" | Development | Holds: Development is "how the protocol treats everything built above the core" (Development draft 12, Purpose). |

## 3. Point 1. Content is hostile by default

### What the texts say

**Bytes to the core; showing is the client's.** **Traced.**

- The MIR, §2, "The act": "Every act has an **outside**, the part a relay (§7) can read, a locked **inside**, and a **signature**". And on knots: "knots are read in fields, never in an act's content."
- The MIR, §2, "Hints never decide": "A hint written in an act MUST NOT be used for any validity decision".
- The MIR, §3, "Client conformance": "A **client** is software that holds, shows, signs and sends acts for a person." And: "A rule that only the signer's own client can honour is marked *client conformance*: no verifier can check it, and the text says so."
- The MIR, §7: "The header is the client's, never the verifier's." And: "no verifier reads it, and no answer of any layer rests on it." The relay: "it takes the act in, passes it on, reads nothing and vouches for nothing".
- Envelopes draft 12, §1, "What a relay sees": "who signed (or nothing, inside a sealed container), which recipients a delivery is for, the size, and whether the key is attached. Never the type, the thread, the payload, or who it answers."
- Envelopes rule 30: "A client MUST NOT sign, pay or accept anything whose specification it does not implement. It shows such an act as unknown."

So the content of an act is bytes to every verifier and every relay: no rule of any layer reads it, and no answer rests on it. What a client shows a person is, by the frame's own words, outside the law and in the record: "What a client showed a person leaves no act" (the MIR, §7, "Client conformance: matching").

**Is there a sentence a naive client could read as "render this"?** **Traced.** Yes, three places use the words of rendering, and none says what a rendering may not do:

- Text draft 11, Part four, task "Text format": "A cMIP accepts a canonical text and produces a rendering for display. It must accept every canonical text. It may change how text looks, but it may hide only its own markup ... and it must never add text that is not in the bytes." Development draft 12's task table repeats it: "a rendering that hides only its own declared markup ... and adds no text".
- Text draft 11, "Words used", "Format": "An optional cMIP that gives text extra meaning when displayed, such as emphasis or links. The text stays readable as plain text without it."
- Envelopes draft 12, Part four, task "Media interpretation, per type": "A cMIP accepts a media object ... and produces its interpretation for display or play."

The bounds the texts set on a rendering are about **what is shown**: it may not hide a letter, a digit or a sign, may not add text, may not reorder, may not make text unreadable by styling. No sentence bounds **what a rendering does**: whether it fetches, embeds, follows or executes. The one word that stands in for inertness is "plain text", in rules 3 and 4 ("A client MUST be able to display any valid text act as plain text, whatever its format."; "A client that does not implement the format a text act names MUST still display its text as plain text."), and "plain text" is never defined. That the texts know the careless client exists is itself traced: Text draft 11, rule 14's commentary, "for a careless client to show as if they belonged there".

**What "canonical text", "shows", the header's lines and the matching rule ask a client to show.** **Traced.**

- **Canonical text** (Text draft 11, rules 7 to 12) fixes bytes, not meaning: valid UTF-8, one line break, no control characters but LF, no trailing space, no noncharacter, NFC. Every printable character is canonical, the brackets and quotation marks of any markup among them. Canonical text is about one hash for one text ("One form, one hash"); it says nothing about what a text may make a program do.
- **"Written for people"** is not in Text draft 11. It is Identity draft 16's Part three section of that name, which the MIR §7 cites for pointers. It asks a client to show fingerprints in a labelled, checksummed form, and to refuse a string of the wrong kind, saying why. One line of it bears here: "**No form for any secret.** No label writes a private key, a seed or a content key: signing words stay words ... and nothing secret can look like something safe to paste."
- **The header** (the MIR, §7; header draft 2) asks a client to show statements and pointers, in the core's names only, and to compare them with the text's header "by value (a pointer by the fingerprint it shows, whatever is written beside it ...)". What is written beside a pointer is shown and never compared. The header's "No line" list already keeps out "a title, or any name of an act" and "a cMIP's author, its text, or a name of it apart from its fingerprint".
- **The matching rule** asks a client to show each line "as matching or not matching", and leaves the consequence to the client: "What a client does on a mismatch is its own decision: a good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: what a client showed a person leaves no act." His words behind it, 29 November: "A good client will refuse them, label it as “not matching” and make it non actionable. But, it”s a client job and decision."

**Could any of them carry something a careless client would execute?** **Traced** and **inferred**. Every one of these is canonical text written by someone other than the person reading, and shown by the client:

| What is shown | Who wrote it | Where the texts say it is shown | What the texts say of how |
| --- | --- | --- | --- |
| A text act's body | its signer, a stranger | Text rules 3, 4 ("display ... as plain text") | nothing beyond "plain text" |
| A format's rendering of it | the format cMIP's author, and the signer | Text task "Text format" | what it may hide and add; not what it may do |
| An address hint beside a home, a route, a bake | the identity's own client, or a thief with its signing key | Identity draft 16, "A home's address" ("An address hint is where the home can currently be reached. It is not checked"); routes `hints: [+ tstr]`; Envelopes bake field 6, "where the locked bytes can be fetched"; the where-it-lives form, "A reader may look there first; what it finds counts only as the signed acts it gets back." | where a reader may look; nothing of what it does with a page that comes back |
| A web reference | the referring act's signer | Envelopes rule 20, `[ address: tstr, ? hash ]`, "meaning only "look at this"" | "A web reference may carry the hash of what was there"; nothing of what the client does with it |
| The label beside a pointer | the tool that wrote the header | the MIR §7, matching | "whatever is written beside it": shown, never compared |
| A cMIP's translation of a socket's parameters (D5) | the cMIP's author | header draft 2, D5: "the translation of those bytes that the cMIP's own specification gives" | "never a translation of the header's own" |
| A unit's symbol | the unit specification's creator | Development draft 12, "A unit (kind 2)": "the symbol or code a client shows, for display only" | "for display only" |
| A cMIP's type names | the cMIP's creator | Development, field 3, `type-def` ("read by people and tools, for discovery") | discovery only |
| A specification's whole text, before adoption | its creator | Envelopes rule 31; Development rule 11: "show it to the user, and adopt it on the user's choice" | nothing of how it is shown |
| A relay's name | no such thing: a relay has no name in the core; it is its operator's identity and an address hint | Identity, "Home"; the MIR §7, "A **relay** is a server operated by an identity" | the hint is "not checked" |

Where the texts say a client shows a thing and say nothing of how: a text act's body (Text rules 3 and 4), a specification before adoption (Development rule 11), the unit's symbol (Development, kind 2), the D5 translation (header draft 2), the labels beside pointers (the MIR §7), every address hint (Identity, Envelopes), the computed example of Development rule 13 ("a client MUST show what the rule actually computes on a concrete example"), and the warnings of Text rule 5 and Identity rule 11, which are words the client composes.

### What holds by bytes

A verifier alone can check: that no answer of any layer rests on content, a header, a hint or a label (the MIR §2, §7; Envelopes rule 6); that a text act's bytes are canonical text, so the same words give the same hash (Text rules 1, 13); that an act's type and specification are named by fingerprint, so an act of a format the client lacks is unknown and never valid (Envelopes rule 30); that a format cMIP is named by fingerprint and a changed one is a new one (Development rule 4). **Traced.**

### What holds only if clients are careful: findings 1 to 5

The sentence that leaves each to the client is quoted. **Traced**; the placement **inferred**.

- **F1. A rendering is bounded in what it shows, never in what it does.** The Text format task bounds hiding, adding, order and legibility; no sentence of Text, Envelopes, the MIR or the header says a rendering fetches, embeds, follows or runs nothing. The sentence: "A cMIP accepts a canonical text and produces a rendering for display." Where a change would sit, as the texts' own shape places it: one line of *client conformance* in Text's part, beside rule 6, or a Dubsar document for client builders; not a validity rule, since "no verifier can check it".
- **F2. Address-shaped text is where a client looks, and the texts stop at looking.** Hints, route hints, a bake's fetch addresses, web references and the where-it-lives form are text a client may follow. The sentence: "A reader may look there first; what it finds counts only as the signed acts it gets back." (Identity, "Where an identity lives"). What a client does with a page that is not a signed act is unsaid. Where: a Dubsar document; the texts already hold "hints guide, never decide".
- **F3. Strings authored by third parties are shown with no bound.** The label beside a pointer, a cMIP's D5 translation, a unit's symbol, a cMIP's type names, and a specification's whole text at adoption. The sentence: "the symbol or code a client shows, for display only" (Development, kind 2), and "show it to the user, and adopt it on the user's choice" (Development rule 11). A unit symbol is a short string anyone may author to look like another's; a specification's text is a long document anyone may author. Where: a Dubsar document; the header's "No line" list already shuts the door on names and titles, which is the texts' own answer to the class.
- **F4. Every named conformance rule is void in a taken client.** Text rule 5 (warn about lookalikes and invisible characters), Text rule 6 ("What you sign is what you saw"), Identity rule 11 (a witness act "never a side effect"), Development rule 13 (show what the rule computes), Agreements 5.12.9 (never show a fork's tip as resolved), the header's matching: each says in its own words that no verifier can check it. The sentence: "This is a rule for the signer's own client; no verifier can check it" (Text rule 6). Where: the frame's §3 already says it once for all ("no verifier can check it, and the text says so"); a cost to state plainly in the same place, in one more sentence: a taken client honours none of them, and the bytes cannot tell.
- **F5. "Plain text" is never defined.** Undecidable from the texts whether "display ... as plain text" means inert characters or a format-free rendering. Where: Text's part, one definition, if the lead wants one; otherwise a note.

## 4. Point 2. The blast radius of a compromised client

*Where this point reaches Agreements: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".*

### The walk, act by act

A client holding a person's signing key is taken over. The words "24 hours" mean nothing to the texts: "No such thing as a clock on MOR. There is anchoring." (the ledger, 2 December, his words); so the walk is by acts, and the window closes with one act, the rotation. **Traced.**

**What the signing key signs, by layer.** **Counted**, from each text's act table or field table:

| Layer | Acts the signing key signs | Text |
| --- | --- | --- |
| Identity | routes (3), name (4), name withdrawal (5), link claim, confirmation and termination (6 to 8), witness (15); and, where the person operates a home or audits: receipt (2), log summary (9), cosignature (10), objection (12), absence statement (13); an escape endorsement (14), which is useless without a homeless rotation by the chain key | Identity draft 16, "Types defined by this MIR"; rule 6: "A signing key MUST NOT sign acts that add to the identity chain, save the genesis that declares it (rule 1)." |
| Text | every text act | Text rule 14 |
| Envelopes | bake (0), key delivery (1), a new encryption key (4), vow (5) | Envelopes, "Types defined by this MIR"; Part two: "A thief holding the signing key can upload a new encryption key, and every private delivery until the owner rotates goes to the thief." |
| Money | payee pointer, invoice, receipt, invoice end | Money rule 2: "A payee pointer is changed with the signing key." Rule 7: "An invoice is signed by its `payee`". Rule 11: "A receipt is signed by whoever brings it in". Rule 14: "An invoice end is signed by the invoice's signer." |
| Agreements | Terms and every Statement: assent, counter signature, contest, resolve | draft 26 §3.1 ("Terms: an act ... signed by an author of it"), §4.3 |
| Development | the bake that uploads a specification in the person's name as creator | Development rule 3: "A cMIP or Module counts as its creator's only when uploaded in an act signed by the creator named inside it." |

**What it can never sign.** **Traced.** Identity rule 7: "An act signed with a chain key MUST be a rotation, a chain signature, or the genesis of an identity that declares no signing key (rule 1). Any other act signed with a chain key is invalid." And rule 6 above. So the chain key alone adds to the identity chain: a rotation (new signing key, next chain-key commitment, kept tips, disowned acts, homes, home rule, audit, succession, closure) and a chain signature. Rule 31: "An entry in the declarations slot is valid only in genesis or in a rotation that counts." Money rule 2: "The vault, the routing declaration and the custody declaration are changed only with the chain key". Rule 37: "A succession is valid only as part of a valid rotation that counts." Rule 50: closure of a home, by rotation. Identity's reasoning, "High-risk settings ride on the chain key": "Anything whose theft would cause lasting harm, such as where money is protected, who succeeds the identity, or that a home has closed, is declared in genesis or a rotation. A thief holding only the signing key cannot change it." And "Succession rides on rotation": "a thief holding only the signing key can never redirect an identity's followers, agreements or money."

**What it can redirect, in the window.** **Traced.**

- The inbox and outbox routes: Identity rule 13, "A thief holding the signing key can redirect the inbox route until the owner rotates ... Deliveries made into that window go where the thief pointed; the rotation voids the thief's routes act, and the sender re-delivers."
- The encryption key: Envelopes, Part two, quoted above; "The window is the price of changing the encryption key with the signing key".
- Homes and the home rule: no. Only a rotation names homes (rotation payload fields 6 and 7).
- The payee pointer, the flow: Money rule 2; a new version signed with the signing key counts (rule 1) until a rotation keeps the other side. Not the vault, not the routing declaration, not the custody declaration.
- A Terms act and assents in the person's name: yes, every one; what they do is a cMIP's, never bare.
- A mandate: an agreement of its own (the MIR §4, "a **mandate**, built by its cMIP"), so yes, the thief can sign Terms that make the thief's identity the person's agent, under a cMIP; "No one acts in a person's name" (the MIR §4) means the thief's own acts still carry the thief's signer, and the agreement's `for`.
- A witness act: Identity rule 10, "I received this act and rely on it." The thief can make the person rely on the thief's acts, or an accomplice's.
- A specification in the person's name: Development rule 3; voided by rotation: "a thief who uploads in the creator's name with a stolen signing key gains nothing the creator's rotation does not take back".

**Does the pair of keys contain it?** **Traced.**

- The remedy is one act: "Rarely, the owner rotates: the chain key, kept offline, signs a rotation that installs a new signing key, commits the next chain key and names the latest genuine act of each sequence." (Identity, Part one, "How it runs most of the time"). It counts "once receipts from the homes required by the home rule show they hold it" (rule 28). How fast: no text says; "Rotation is expected to be rare." (rule 26).
- What the person must have beforehand: the chain key's seed, apart from the taken client. Rule 32: "Clients and key Modules SHOULD keep the signing key and the chain key separate, from separate seeds and on separate devices where possible, and SHOULD back up both seeds." The ceremony runs on "the air-gapped chain key Module" (rule 29, *client conformance*). The reasoning, "Losing the chain key is permanent": "An owner who loses the chain key, and its seed, can never rotate, change homes or leave."
- What the rotation does to the thief's acts: rule 33, "If it lies within the rotation's kept ancestry and is not listed as disowned, it is valid, however old." Rule 34: "If it lies outside the kept ancestry, or within it but listed as disowned, it is void, unless: another identity acknowledged it ...; or a named keeper recorded it before recording the rotation ...; then it is valid and shown as disputed." Rule 35: "An act signed with the old key in a sequence the rotation does not name is outside the kept ancestry." So a thief who starts fresh sequences loses them all by one omission; a thief who extends the person's own sequence loses everything after the kept tip. The genuine acts after a disowned one survive: "later acts in the line stay valid, because their validity rests on being inside the kept ancestry, not on the disowned act's."
- What stays valid because someone relied on it: rule 34's two bullets. The acknowledging act must be "signed with the acknowledging identity's signing key" and counts "only while its own signer's chain keeps it valid". For an agreement, relying is what a counterparty's client does when signing: his words, 26 November, "Clients can easily fix this by automatically rely on the text when an agreement is signed." and "rely is the solution to all acts someone has to rely on." (*Arrived at (to check)*, the MOR lead's: a witness act, *client conformance*). So a buyer in good faith who relied keeps the thief's Terms "valid and shown as disputed". The MOR lead's ground for Identity's part (10 December) reads the keeper's bullet as leaving with the keeper's record; what remains is the acknowledgement. A home's receipt that counted toward the home rule keeps counting (receipt check 5), but receipt check 1 means a forged receipt supports nothing without the chain key: "A stolen operator key alone can no longer touch any identity's chain." A keeper's where (draft 26, 5.8.2) is a relay's: an act not there "is no act of the agreement", and a keeper that cannot be reached leaves it "**unchecked**" (5.8.3), never a yes or a no.
- What the taken client can do to the chain key if it is on the same device: everything. Rule 4: "A thief holding its chain key can serve a rotation of its own". Rule 30 and the reasoning "First held wins": "A stolen chain key is like a stolen bitcoin key, unless the owner chose homes that guard against it." Rule 32's commentary: "Holding both keys is the strongest proof of ownership the protocol sees, so a thief who steals both can also leave the owner's careful homes". Section 8, stated cost: "confirmation does not stop a thief holding the chain key from naming, and confirming, an identity of the thief's own; that is the cost of a lost chain key." The one guard is a home's acceptance condition, "for example proof of a registered device" (rule 24), which clients "MUST NOT choose ... by default" (rule 25, *client conformance*), and which "can refuse the owner as well as a thief".

**Where the answer depends on something outside the core.** On a cMIP: what the thief's Terms do (always a cMIP, never bare); which receipt counts after a chain-key change (the custody cMIP, task 17); which pot a payment lands in (the routing cMIP, task 16). On where the chain key is kept: the whole of the containment. On the rail: what happens to money already moved on it (Money's receipt brings it into MOR; nothing brings it back: "what is paid to someone stays theirs, and anything that moves, moves through agreements"). **Traced.**

**One more thing the walk shows.** **Traced** and **inferred** (85 of 100). Money's acts are "private by default, visible to whom their signer gives them" (Money, "The data each act carries"). A thief's invoices and receipts, signed in the person's name, are locked insides whose content keys the thief delivered to the thief's counterparties; the person holds the signing key, not those keys. The person's own line shows acts exist, by `signer` on the outside, and the rotation voids them by naming kept tips, without the person ever reading them. "Nobody can take unseen" (the MIR §1) holds here as existence, not content: the taking is seen as acts, and voided as acts, unread.

### What holds by bytes

The split of powers between the keys (rules 6, 7, 31; Money rule 2; rule 37); the voiding of everything outside the kept ancestry, however much (rules 33 to 35); the survival of what was relied on as a dispute (rule 34); the bound on what a stolen operator key can do (receipt check 1, rule 45's reasoning); the bound on an accomplice ("the noise a thief can make is bounded by the real acts the thief signed", Envelopes' reasoning); a keeper's silence as "unchecked". **Traced.**

### What holds only if clients are careful: findings 6 to 12

- **F6. The signing key's reach and the chain key's reserve hold by bytes.** Listed above; a note, since it holds.
- **F7. The containment rests on a SHOULD.** Everything in this point that protects the person after a theft presumes the chain key was not in the taken client. The sentence: "Clients and key Modules SHOULD keep the signing key and the chain key separate, from separate seeds and on separate devices where possible" (Identity rule 32). The ceremony that uses it is *client conformance* (rule 29's air-gapped Module). Where both keys sit in one program that renders strangers' text, the thief rotates first, leaves the person's homes, and names a successor of the thief's own, each of which the texts already state as the cost of a lost chain key. Where a change would sit: Identity's part, beside rule 32, either as a stated cost said in the words of the way out, or as a stronger rule for key Modules; which, is his (section 9, N1). **This is the one finding placed in "must get right": the way out (succession, a portable identity) rests entirely on where the chain key is, and the texts say "SHOULD".**
- **F8. How fast the window closes is undecidable from the texts.** No clock; a rotation counts when the homes receipt it; the person learns of the theft only from a client, and "Clients SHOULD track every sequence the owner has started, on any device, and warn before a rotation that omits one." (rule 35) is the one sentence on noticing, addressed to the client. A note.
- **F9. Three windows are stated as costs in two texts and not in the third.** The inbox route (Identity rule 13) and the encryption key (Envelopes, Part two) each say in plain words what the thief gets until the rotation. Money rule 2 says the flow changes with the signing key and says nothing of what a thief gets: a stated cost to write once, in Money's part, in the same words as rule 13's. **By bytes** otherwise: the vault, routing and custody declarations are the chain key's.
- **F10. A thief's agreement, relied on in good faith, stays valid as a dispute.** Rule 34's "then it is valid and shown as disputed" protects the counterparty and leaves the person bound, as far as MOR shows, to Terms a thief signed; what that binding does is the cMIP's; its resolution is outside the core ("it moves nothing", the MIR §1). The relying itself is *client conformance* (26 November). Where: Agreements' part, under its warning, as a stated cost; or Dubsar's documents. Never bare.
- **F11. A taken home operator's, auditor's or keeper's client is bounded by bytes.** Forged receipts support nothing (receipt check 1); an objection with a stolen operator key voids the owner's homeless rotation only "until the operator notices and rotates" (rule 49, stated cost) and the owner with both keys escapes (section 11); two log summaries of which neither extends the other stop the audit (section 13); a keeper's absence is "unchecked". A note: it holds, with its costs already stated.
- **F12. The person voids what they cannot read.** Private Money acts of the thief are voided unread. A note for the MOR2 case study: "nobody can take unseen" is kept as the existence of acts, not their content.

## 5. Point 3. Payment redirection

*Where this point reaches Agreements (an invoice that serves Terms): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".*

### What the texts say

**Is the payee bound into what is signed?** **Traced.**

- The invoice carries `payee`, "the identity to be paid, whose pointer and vault the payment lands in" (Money, "Invoice"), and "An invoice is signed by its `payee`, the one asking to be paid." (rule 7). So an invoice naming another payee is signed by that other payee, or it is "invalid" (rule 7): a swapped destination is a different act, and a different signer.
- The receipt carries `paid`, "the pointer entry paid: the payee pointer act and the rail in it, or the vault declaration and the entry in it", and `rail`, `proof`, `amount`. Rule 5: "A receipt counts only if all of these hold: the rail Module its `rail` names is the one named by the rail or vault entry its `paid` names, and the entry the rail Module's answer states (rule 9) is the one `paid` names; that pointer or vault is the payee's own ... ; that entry is the one rule 3 gives for that payment. A receipt that fails any of them counts for nothing, whatever its rail's proof shows."
- The rail's proof: rule 9, "A receipt's proof is checked by running the rule of the rail Module its `rail` names ... The answer states the amount the payment moved, read from the proof, and the entry it reached". What the proof binds is in the rail Module's specification, field 13: "0 payee, 1 purpose, 2 previous hop" (Development, "A rail Module's kind and binding"); "A request rail's proof binds payee and purpose" (Money, "Rail Module"). Rule 11, where two receipts disagree: "for each of payee and purpose that the rail Module's field 13 holds, the proof decides"; "for the payee, where field 13 does not hold it, neither receipt decides: the entry the rail Module's answer shows paid (rule 5) decides whose payment it is".
- Settled: rule 15, a receipt that "is valid (rules 5, 9 and 11); answers that invoice; moved an amount ... that meets the invoice's amount".
- The header: M1 `receiver`, "pointer: the identity paid, or the agreement", from the invoice's `payee` or the receipt's `paid` (header draft 2, Money's lines); the frame's §7 gives it as a layer's line, Money's. The comparison beside it ("a signer the Terms name", "the agreement's own pointer", "neither") is "a line the client shows, no rule ... shown: not a line to compare; no verifier reads it" (the lead's, to check).

**The path, step by step.** **Traced** and **inferred.**

| Where | Can a client silently point funds elsewhere? | Who sees it, from which acts, when |
| --- | --- | --- |
| Before signing, the payer's side: the person sees payee A, the invoice's bytes carry B | The invoice is B's act, signed by B (rule 7); the payer signs nothing of it. What the payer signs is the rail payment and, maybe, a receipt. The header's M1 shows `payee` as `mid` from bytes; a taken client shows what it likes. | The payer, on an honest client, at once from the invoice's `payee`; nobody else, since no act of the payer's exists yet |
| Before signing, the payee's side: a taken payee client publishes a new payee pointer version whose `rails` are the thief's | Yes: "A payee pointer is changed with the signing key." (rule 2). It counts by rule 1 until a rotation keeps the other side. A payer's honest client pays "only there" (rule 3). | Anyone, at once, from the public pointer act (payee pointers "are public"): a new version signed in the owner's name. The owner, only through a client that shows them their own line. After the rotation, everyone: the version is void; "A receipt to the entry the receiver's chain showed at payment counts" (rule 5), so the payer is protected and the owner bears the loss. **Inferred**, 75 of 100: the texts say the receipt counts, and do not say in whose favour the money then is; the money is on the thief's rail. |
| At the rail: the invoice names payee A's entry, a taken payer client pays the thief's address | Nothing in MOR stands between the invoice and the rail but the payer's client: rule 3, *client conformance*, "a payer's client works out the entry before paying ... and pays only there". A receipt naming A's entry with a proof to another address fails rule 5: "counts for nothing, whatever its rail's proof shows". | A, at once, as an invoice that stays "not settled" (rule 15) with no receipt; the payer, on an honest client, at the receipt, or never, if the taken client shows a receipt that "counts for nothing" as if it counted. Only the rail can tell where the money went: "Money never defines a rail." |
| After: a receipt for the wrong payee | Rule 11 decides by field 13 where the proof binds the payee; where it binds none, "the entry the rail Module's answer shows paid ... decides". A receipt whose `paid` names an entry the proof did not reach counts for nothing (rule 5). | At the receipt, by any verifier holding it and running the rail Module's rule; "Anyone can run the same rule." (rule 9) |
| Through an agreement: an invoice serving Terms, made `for` an agreement | Money "answers shown, naming the agreement" (rule 4); whether it counts in the agreement's name is Agreements' (K3). A taken client's invoice in an agreement's name is judged by the agreement's cMIP. Never bare. | Agreements' verifier, at the act; the header's A2 and M3 lines show the claim, from bytes |

**Is there a path by which funds move silently, on the rail or in MOR?** On the rail, yes, where the payer's client is taken: the rail payment is the client's action, and MOR sees it only through the receipt. In MOR, no: every destination is a signed act (an invoice by its payee, a pointer by the owner's signing key, a receipt tied to a proof and an entry), and a destination that does not match is a different act or a receipt that counts for nothing. The gap between the two is where the texts put a *client conformance* mark (rule 3) and an open technical parameter: "A payment commitment, one hash over the payee, the amount, the invoice answered and the entry paid, carried on the rail ... is one such way." (Money, "Open technical parameters"). With such a commitment bound by the rail's proof (field 13 holding 0 and 1), a payer's own receipt would prove, from bytes, which entry the rail payment was for. **Traced**, the last sentence **inferred**, 80 of 100.

### What holds by bytes

The payee in the invoice and in the receipt's `paid`; the tie between the receipt's `rail`, its `paid` and the proof's stated entry (rule 5); the rail Module's binding, read from its specification and never its code; settled or not settled, as shown (rule 15); the fork of two pointers and its settlement by rotation (rule 1). **Traced.**

### What holds only if clients are careful: findings 13 to 16

- **F13. The destination is bound into the acts, as far as the rail's proof binds it.** By bytes. Where the rail's field 13 binds none, the rail Module's answer still names the entry (rule 9); only the rail can say whose address an address is. A note.
- **F14. Between the invoice and the rail there is only the payer's client.** The sentence: "*Client conformance:* a payer's client works out the entry before paying, on request rails and push rails alike, from the payee's pointer, vault and routing declaration as their chain stands, and pays only there." (Money rule 3). A taken payer client pays elsewhere, and MOR learns it only from the absence of a receipt that counts. Where: a stated cost in Money's part beside rule 3, in plain words (the rail payment is the client's deed; the receipt is where MOR sees it); and the payment commitment, listed as the open parameter already is, for Dubsar's wallets.
- **F15. The header's check is for the reader of a text another's tool wrote.** His words, 29 November: "What the header does is pick a few fields an say 'cannot lie on these. Verify yourself'" and "Yes, and the bytes are what create the content of both headers." Where one taken client writes the text, its header and the act, the two agree and the eye sees nothing wrong; the check is worth most to the counterparty reading the text on their own client, where it was designed to be: "I meant if for the client. It's the human check of the verifier. One end is byte, the other humans." The sentence: "No verifier can check this: what a client showed a person leaves no act." Also: M1 shows the identity paid, never the rail address, which lives in the pointer act and has no line. Where: one stated-cost sentence in the frame's §7 or the header section, saying whom the check protects.
- **F16. A taken payee client swaps the flow, and the payer is protected while the owner pays.** By bytes once the rotation voids the pointer; a cost to state in Money's part (with F9), since only Identity and Envelopes state their windows.

## 6. Point 4. Silence

### The sentence the request cites

"The crime is always silence." is **not in `docs/lead/principles.md` and not in `docs/decisions.md`** on main at 30dd83b. **Traced**: the word "crime" appears in neither file; "silence" appears in the ledger twice, both in his words about an agreement's parties not answering a proposal to leave ("not signing leaves a silence", 20 November), a different sense. The research window's finding stands. The nearest line of the texts is Identity's reasoning, "Nobody dies with their home": "Silence cannot be proven, but life can". The sentence is the request's, or someone else's, and is not quoted here as his.

### What the texts say

**What is named by a fingerprint.** **Traced.** A specification (a layer's part, a cMIP, a Module, a unit, a media type, a signature scheme, the MICS document, a test suite, a MIP): by its spec hash (Development rule 1; the MIR §2). A Text act, and every act: by its act id. A work: by its work hash. A key: `mkey`. "A changed specification is a new specification, with a new hash." (Development rule 4). A cMIP's own text is a Text act, "named by its act id; a changed specification is a new specification, with a new name" (the MIR §2). So a cMIP or Module that changed under a person is a different fingerprint in the act's socket, which the header shows as D1 ("the cMIP, by its fingerprint, which is its MOR name") and D3 (every task it declares): a different act, by bytes.

**What is not named.** **Traced.**

- A client. The frame defines it as "software that holds, shows, signs and sends acts for a person" (§3) and gives it no name, no fingerprint and no act. Development's "Module" is "An implementation or extension under a MIR or cMIP: code, a verification rule, the code that plays a media type"; a client's source could be uploaded as a Module and named by hash, but no act of any layer names which client made it.
- A build. Development rule 26's reasoning, written to refuse exactly this: "A build and a list of hashes are signed by the same author, so checking one against the other checks nothing; a text anyone can read and hash is a root nobody has to take on trust."
- A web page. A reference may carry "the hash of what was there when it was referenced, so readers can check it has not changed" (Envelopes rule 20): a page can be fingerprinted as something looked at, never as something run.
- The one program the texts do name is a verification rule: "a program for RV32IM ... a fixed input and output encoding, and no clock, network or randomness" (Development rule 22), and "Until a profile is uploaded, no rule is uploaded under this rule." The core knows how to name a program that cannot reach the network; a client is the opposite of that.

**Does an act carry any mark of the client that made it?** **Traced.** No field of the act does (Envelopes, "The act": `spec`, `type`, `prev`, `objects`, `payload`, position, summary, `acks`, `refs`, `hint`, `salt`). The one free field is `hint`, "a timestamp or other hint, never load-bearing"; a client could write its name there, and "A hint MUST NOT be used for any validity decision" (rule 6).

**Could a home or keeper tell?** **Traced.** No. A relay "reads nothing and vouches for nothing" (the MIR §7); a home "verifies what it stores and signs receipts for it, but never signs on the owner's behalf" and checks "a rotation's validity" (Identity, "Home", rule 18); a keeper "gives no order and vouches for nothing" (draft 26, 5.8.1). None reads content, and content is where a client's fingerprints would be.

**What Development says of a client itself.** **Traced.** Rule 9: "A client chooses its cMIPs; choosing them is like choosing a sub-network." Rule 10: "A client that has not adopted a specification shows its acts as unknown and never signs, pays or accepts under it". Rule 11: "A client may fetch a specification by its hash, show it to the user, and adopt it on the user's choice." Rule 13, *client conformance*, the computed example. Rule 25: "A client that suggests successors to its users MUST show when the successor's creator differs from the predecessor's." The reasoning, "Leaving is always possible": "Because data formats and agreements stay in core terms, no module can hold its users hostage." Adoption is "the user's choice" by a rule no verifier checks; a taken client adopts what it is told.

**What "leaving" means in the texts.** **Traced.**

| Leaving | What the texts give | Where |
| --- | --- | --- |
| A home | the homeless rotation ("The way out of homes that are gone", rule 46), the escape with both keys ("Both keys always get out", rule 53), a normal rotation naming new homes | Identity, sections 10 to 12 |
| A relay | nothing to leave: "An act is named by its act id, never by a place." (the MIR §2); his words, 20 November, as the suite lead's wording he adopted: "Leaving an identity, a home or a relay needs no one's permission" | the ledger |
| An agreement | "The way out of an agreement needs to satisfy the agreement." (his words, 20 November); draft 26: dissolution and a new agreement, "wherever the new one is kept" | the ledger; draft 26 §1 |
| A cMIP | "Moving off a cMIP ... activity on a fading cMIP moves by cloning agreements onto another" (Development rule 12), in draft 12's words; draft 26 has no versions and no cloning: dissolution and a new agreement | Development draft 12; to list for Development's part |
| A client | nothing. The texts say nothing of leaving a client. **Inferred** (90 of 100): a person leaves a client by taking their two seeds to another program, which the texts never say because the identity is the hash and the keys are "only the pens that sign for it"; and where the keys were in the taken client, leaving it is a rotation, which needs the chain key. | nowhere |

### What holds by bytes

What is named by fingerprint, and that a change to any of it is a new fingerprint in the bytes of the acts that name it (Development rules 1, 4; the MIR §2); the header's D1 and D3 lines, from bytes; the ways out of a home (rules 46, 53); that an act is named by its id and never by a place. **Traced.**

### What holds only if clients are careful: findings 17 to 19

- **F17. Specifications, cMIPs, Modules and Text acts change visibly, by bytes.** A note: it holds.
- **F18. The client, the build and the web page are named by nothing, by design.** The sentence: "A build and a list of hashes are signed by the same author, so checking one against the other checks nothing" (Development rule 26, reasoning). No act carries a mark of its client; no home or keeper can tell; adoption is "on the user's choice" by a rule no verifier checks (rule 11). Where: a stated cost in Development's part, one sentence saying that the core names what a person reads and never the program they read it with; and a question for him (section 9, N2) on whether that silence is MOR's by design.
- **F19. Leaving a client is unsaid.** The texts give the way out of a home, a relay and an agreement, each in its own words, and none for a client. Undecidable from the texts whether that is because it is trivial (the keys move) or because the hard case (the keys were in the client) is a rotation and so already written. Where: a note for the MOR2 case study, beside "The way out" (Identity's reasoning), and one line listing Development rule 12's "cloning" against draft 26.

## 7. The findings, sorted by his rule

His words of 10 December, as relayed by the MOR lead and not in the ledger: "Trying to make MOR1 perfect will slow MOR down." MOR 1 must be right about the way out: succession, a portable identity, anchored history, agreements that can be carried elsewhere. Each finding is placed as that rule places it, leaning to a cost or a note unless the way out is at stake. **Counted.**

| # | Point | Finding, in one line | Holds by | Where a change would sit (named, not written) | His rule | Why, where "must get right" |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | 1 | A rendering is bounded in what it shows, never in what it does | careful clients | Text's part, one client-conformance line; or Dubsar | note | |
| F2 | 1 | Address-shaped text is where a client looks; the texts stop at looking | careful clients | Dubsar | note | |
| F3 | 1 | Third-party strings (labels, D5, unit symbols, type names, a spec at adoption) shown unbounded | careful clients | Dubsar; the header's "No line" is the texts' own answer | note | |
| F4 | 1 | Every named conformance rule is void in a taken client, and the bytes cannot tell | careful clients | the frame §3, one sentence | cost | |
| F5 | 1 | "Plain text" is never defined | undecidable | Text's part, a definition, if wanted | note | |
| F6 | 2 | The signing key's reach and the chain key's reserve | bytes | nowhere | note | |
| F7 | 2 | The containment rests on rule 32's SHOULD | careful clients | Identity's part, beside rule 32: a stated cost in the way out's words, or a stronger rule for key Modules (his) | **must get right** | succession and a portable identity exist only where the chain key was not in the taken client; the texts say "SHOULD" |
| F8 | 2 | How fast the window closes; noticing runs through a client | undecidable | note | note | |
| F9 | 2 | The flow's window is not stated as the inbox's and the encryption key's are | bytes, with a cost | Money's part, beside rule 2 | cost | |
| F10 | 2 | A thief's agreement relied on in good faith stays valid as a dispute | careful clients | Agreements' part under its warning; or Dubsar | cost | |
| F11 | 2 | A taken operator's, auditor's or keeper's client is bounded | bytes | nowhere; costs already stated | note | |
| F12 | 2 | The person voids what they cannot read | bytes | MOR2 case study | note | |
| F13 | 3 | The destination is bound into the acts as far as the rail's proof binds it | bytes | nowhere | note | |
| F14 | 3 | Between the invoice and the rail there is only the payer's client | careful clients | Money's part, beside rule 3; the payment commitment for Dubsar's wallets | cost | |
| F15 | 3 | The header's check is for the reader of a text another's tool wrote | careful clients | the frame §7, one sentence on whom it protects | cost | |
| F16 | 3 | A taken payee client swaps the flow; the payer is protected, the owner pays | bytes, with a cost | Money's part (with F9) | cost | |
| F17 | 4 | Specifications, cMIPs, Modules and Text acts change visibly | bytes | nowhere | note | |
| F18 | 4 | The client, the build and the web page are named by nothing | careful clients | Development's part, one stated-cost sentence; his question N2 | cost | |
| F19 | 4 | Leaving a client is unsaid; rule 12's "cloning" against draft 26 | undecidable | MOR2 case study; a line for Development's part | note | |

**The counts.** By what holds: **by bytes 7** (F6, F9, F11, F12, F13, F16, F17); **by careful clients 9** (F1, F2, F3, F4, F7, F10, F14, F15, F18); **undecidable from the texts 3** (F5, F8, F19). By his rule: **must get right 1** (F7); **a cost to state plainly 7** (F4, F9, F10, F14, F15, F16, F18); **a note 11** (F1, F2, F3, F5, F6, F8, F11, F12, F13, F17, F19). Nineteen in all.

**On the request's premise.** The request kept that nothing in MOR's core can stop a third party's client from rendering carelessly, and asked whether this is the kind of failure MOR claims to make visible. The texts' promise is "nobody can take unseen" (the MIR §1). Against a taken client the promise holds as far as acts go: every act the thief signs sits in the person's line, under the person's `signer`, public on its outside, and one rotation voids all of it; what the thief did on a rail, and what the thief showed the person, leave no act, and the texts say so in those words. **Inferred**, 85 of 100.

## 8. What could not be verified

About the incident: any statement by the makers; whether a fix was announced; whether one was found incomplete; whether primal.net serves the tagged version; the ten comments on the issue; the scale of the loss; whether the commit closes the path. About the texts: nothing was left unread of the texts named in the brief; Agreements draft 26 was read where the points reached it (its introduction, §1, §2, §3.1, §5.6 to §5.8, §5.12 to §5.14, §6) and not whole.

## Sources

Repository texts, read in full unless said: `docs/lead/principles.md` and `docs/decisions.md` on main at 30dd83b (the ledger read whole by search and at every entry cited; its 1,228 lines not read line by line); `docs/mir/MIR.md`, `docs/mir/MIR-companion.md`, `docs/mir/report.md` at da52653e (pull request 571); `docs/header/header-section-draft-2.md` at e60cc942 (pull request 433); `spec/MIR-identity-draft-16.md`, `spec/MIR-text-draft-11.md`, `spec/MIR-envelopes-draft-12.md`, `spec/MIR-development-draft-12.md` on main; `docs/money-redraft/MIR-money-draft-15.md` at 6fda2ee4 (pull request 509); `docs/agreements-from-scratch/draft-26.md` at 3d887056 (pull request 292), in part; `docs/lead/notes/2026-12-10-ground-for-identity.md` on main, in full.

Outside sources:

- GitHub, PrimalHQ/primal-web-app, issue 253, "Malicious event attempts to sign an event!", filed 2026-12-10 by login alopatindev (association none), open, label bug, 10 comments: https://github.com/PrimalHQ/primal-web-app/issues/253. Read in part (metadata; the body's class only; comments not read).
- GitHub, PrimalHQ/primal-web-app, commit 2a5d893, by login pritk, 2026-12-10T10:25:09Z, and the tag commit 3.0.133, 2026-12-10T10:52:24Z: https://github.com/PrimalHQ/primal-web-app/commits/main. Read in part (commit messages and dates from a shallow clone; no diff).
- GitHub, PrimalHQ/primal-web-app, releases (none) and security advisories (none), 2026-12-10: https://github.com/PrimalHQ/primal-web-app/releases, https://github.com/PrimalHQ/primal-web-app/security/advisories. Read in full.
- GitHub, PrimalHQ/primal-web-app, issue 38, "Unsafe use of innerHTML and inadequate HTML sanitization", 2023-10-20, by login geeknik: https://github.com/PrimalHQ/primal-web-app/issues/38. Title read; body not read.
- GitHub, ChadFarrow/boostmebitch, issue 877, "Security hardening recommendations after the Primal worm", opened 2026-12-10 by login ReedBTC: https://github.com/ChadFarrow/boostmebitch/issues/877. Read in part.
- ChainCatcher, "Malicious scripts are said to exploit Primal...", 2026-12-10: https://www.chaincatcher.com/en/article/2311993. Cited from a search excerpt; the host did not resolve.
- finwire.io, "Primal Web Malicious Script Reportedly Targets Nostr Users", 2026-12-10: https://finwire.io/news/crypto-news/primal-web-malicious-script-reportedly-targets-nostr-users. Cited from a search excerpt; the host did not resolve.
- Unrelated, listed so the search's grouping is not taken for evidence: GBKS/nosta-me pull request 107 (merged 2026-09-18); diogel-io/porwr issue 240 (October 2026); a gist of tips whose revisions end 2023-01-04. Each read in part.

## Questions for the MOR lead

Each with my lean and the principle line that settles it. Form and where a rule sits are the lead's.

1. **Whether Text's part gets one client-conformance line that a rendering shows text and does nothing else (F1, F5).** Lean: no new line in the core; a Dubsar document for client builders, where "plain text" is defined for them. Line: "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under."
2. **Whether the frame's §3 says once that a taken client honours no conformance rule and the bytes cannot tell (F4).** Lean: yes, one sentence, since the frame already owns the mark. Line: "Agreed. Whatever the verifier can do alone is always best." (what it cannot do is named as such, once).
3. **Whether Money's part states the flow's window as Identity rule 13 states the inbox's (F9, F16).** Lean: yes, one stated cost beside rule 2, in rule 13's words. Line: "The known parties are protected by their signatures, or the signature scheme they agreed to."
4. **Whether Money's part states beside rule 3 that the rail payment is the client's deed and the receipt is where MOR sees it (F14).** Lean: yes, as a stated cost; the payment commitment stays an open parameter for Dubsar's wallets. Line: "Agreed. Whatever the verifier can do alone is always best."
5. **Whether the frame's §7 says whom the header's check protects (F15).** Lean: one sentence: the reader of a text written by another's tool; where one client writes text and act, the check sees nothing. Line: "what is needed in order to decide must have the human translation of the bytes" (the translation protects whoever did not write it).
6. **Whether Agreements' part states, under its warning, that a thief's Terms relied on in good faith stay valid as a dispute (F10).** Lean: yes, beside the warning, in rule 34's words; what the dispute does is the cMIP's. Line: "In agreements, everything is a cMIP. Never to be used bare".
7. **Whether Development's part states that the core names what a person reads and never the program they read it with (F18).** Lean: yes, one stated cost, in rule 26's own reasoning's words. Line: "The language serves this purpose: this relay code does this, and where possible, does this this way" (the language covers relay programs; saying it covers no client is the honest bound).
8. **Where the incident itself is recorded: the MOR2 case study or Dubsar's documents (F2, F3, F8, F12, F19).** Lean: Dubsar, where clients live; the case study takes F12 and F19 only. Line: his words in the frame's §1: "Dubsar can then cook documents that explore how the building blocks can be used."
9. **The request's word "MIPs" (section 2).** Lean: in MOR's words, "the MIR's texts", since a MIP is Development's word for a successor's proposal. Line: "please, use my language, it was precise for a reason, to avoid falling in traps..."
10. **The request's "rewards attach to settlements" (section 2).** Lean: read as invoices and receipts; "rewards" are a split cMIP's. Line: "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"
11. **Whether "The crime is always silence." is recorded anywhere (section 6).** Lean: no; it is not his in the ledger; the research window should ask the request's author where it came from. Line: "please, use my language, it was precise for a reason, to avoid falling in traps..."
12. **Whether a line is needed for voiding unread private acts (F12).** Lean: no; rules 34 and 35 already give it. Line: "Are you creating rules for exceptions that are covered by logic?"
13. **Development rule 12's "cloning agreements" against draft 26 (F19).** Lean: list it for Development's part as a wording to change when the part is written. Line: "Nothing is ever updated, it’s new acts."

## Questions for Nobody, allegedly

Only what the principles cannot answer, each naming the line it fails on; one at a time, in order, the largest first; no lean.

1. **Rule 32 (F7).** The two keys "SHOULD" be kept apart. Everything the texts give a person after a theft (the rotation, the escape, succession, a portable identity) presumes the chain key was not in the taken client. Is that sentence a rule of the core for key Modules, or a cost MOR 1 states plainly and leaves to Dubsar's clients? It fails on "Should every relay… is rarely a yes." read against the way out: the line answers relays, not the one key the way out stands on, and "Whatever the verifier can do alone is always best" cannot decide a rule no verifier can check.
2. **The client, unnamed (F18).** MOR names every text a person reads and no program they read it with, by design (Development rule 26). Is that silence MOR's, to be stated once as a cost, or does "nobody can take unseen" ask the core for a word about the client, even one no verifier reads? It fails on "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under." set against the frame's own promise: the two point opposite ways where the taking is by the client.
3. **The dispute that binds (F10).** A thief's Terms, relied on in good faith, stay "valid and shown as disputed" (Identity rule 34). Is that the protection intended, with the resolution left to the cMIP and to the people, or a case for Agreements' head? It fails on "The known parties are protected by their signatures": the signature here was the thief's, with the person's key.

## Only he can answer, held, without a lean

- **A simulated run with a compromised popular client** (point 5 of the request): not asked of this session; his to decide.
