# The compare: the current frame against the rewrite

*A record of work: the report of the stage 3(a) checking session (a fresh session given the current frame, `docs/mir/MIR.md` lines 1 to 335, and `docs/mir/next/MIR.md`, with the ledger to name a decision for a dropped rule), copied without change. Its line numbers for the new frame are those of the draft before the task table and the header's common lines were filled from this report. Nothing in it is a decision; its tallies, given by the same session afterwards: 203 units, 99 found whole, 33 found in part, 69 missing, 2 dropped (3 with the §8 warning, dropped in its scope note), 47 added.*

"cur" means the current frame and "new" means the new frame; line numbers are cited for each.

Note on scope: cur lines 1 to 335 hold §1 to §7 and §9. There is no §8 in that range. Its warning is DROPPED by "A sweep for what is out of place: each agent in its own chapter; the frame's warning goes" (14 Dec). new also has no §8 and keeps §9, which matches the lead's reading there that the number 8 is not given again.

## A. Rules of the current frame

Head and title
- cur l.1, title "MIR: MOR Inscribed Rules"; new l.1 is "MOR Inscribed Rules". This is a difference, not a rule.
- cur l.3, the italic status head (draft, sessions, "to check" marks, companion). new l.3 is "A draft. Nothing in it is frozen." Not a rule; it was replaced.

§1, cur l.7 to 15 (MOR, act, verifier, the core, MIR, part, layers, cMIPs, the test for the core, nothing is updated, included commentary): FOUND, byte-identical at new l.7 to 15.

§2, cur l.19 to 27 (six layers and their numbers 0 to 5; Identity checked alone; the direction; Development read by all; client conformance with its MUST and MUST NOT; compromised client): FOUND, byte-identical at new l.19 to 27.

§3 definitions, cur l.31 to 47 (Act, One signer, Fingerprint, Act id, How an act is signed with its two MUSTs, How an act is written, Format, Closed formats, Specification, Type, Public and private, The signer's line, Knot, Anchoring, Fork, Hint with its MUST NOT, Held or not held): FOUND, byte-identical at new l.31 to 47. See B for the dangling cross-references.

§3 Encoding and conventions (cur l.49 to 81)
- l.53: a bold word is defined where it first appears and never defined again. MISSING.
- l.55: RFC 8949 4.2.1 deterministic CBOR. FOUND new l.52.
- Item 1, shortest form. FOUND l.52 ("tag argument" in place of "tag number").
- Item 2, definite lengths. FOUND l.52.
- Item 3, distinct keys in bytewise order. FOUND l.52.
- Item 4, float in the shortest of half, single or double, NaN payloads included. FOUND in part, l.52 ("shortest form that preserves it"). The three forms and the NaN payloads are MISSING.
- Item 5, UTF-8. FOUND l.52.
- Item 6, at most 128 levels deep. FOUND l.52 and l.209. How levels are counted (array items, map keys and values, tag content) is MISSING.
- Item 7, exactly one item, nothing after. FOUND l.52.
- Item 8, a simple value in one byte; a two-byte simple below 32 is not well-formed. MISSING.
- l.66: a verifier MUST reject bytes not in the encoding. FOUND l.52 (answered "not an act").
- l.66: tags and simple values are allowed and carried; a tag's content is decoded and checked, its meaning never; whether a field may hold one is the format's; no core format allows a tag, a float, or a simple value other than true, false or null except where it says `any`. MISSING.
- l.68: formats are written in CDDL (RFC 8610). MISSING (new uses tables).
- l.70: an absent optional field is never written as null unless the format says `/ null`; writing a value the format says is absent puts the act outside the format. MISSING.
- l.71: uint is 0 to 2^64−1 and a negative integer is never a uint; bstr; hash is 32 bytes; every tstr is canonical text, address hints included; `true`; `any`. FOUND in part: hash 32 bytes at l.54; canonical text at l.55 and l.36. The uint range and the negative-integer rule are MISSING.
- l.72: payload `{ * any => any }`, closed by the type's format. FOUND l.83 and l.96.
- l.73: array notation. MISSING (it goes with CDDL).
- l.74: keys are small uints; a non-uint key puts the bytes outside the format; duplicate keys are refused by the encoding. FOUND l.53 and l.52.
- l.75: a signature carried inside a payload signs what its format says. MISSING.
- l.77: the core sets no length bound; homes and relays set their own. MISSING.
- l.79: every hash is SHA-256, 32 bytes, with the BIP-340 tagged-hash formula and the tag as UTF-8. FOUND l.54.
- l.79: the frame and each part name their own tags. FOUND l.54.
- l.79: a tag is a fixed string, never a reference to a layer. MISSING.
- l.79: plain SHA-256 only where a text says so. FOUND only as one instance (l.68, "untagged"). The general rule is MISSING.
- l.81: the four frame tags. FOUND l.54.

§3 Written for people (cur l.83 to 105). The whole subsection is MISSING from new; no decision found that lets it go:
- bech32m form, lowercase, all-capitals accepted, mixed case refused;
- the label table: mid, mact, mkey, mspec, mwork, each with its data;
- a reader refuses, saying why (5 cases);
- no form for any secret;
- the where-it-lives form `?r=` / `&r=` (hints outside the checksum; a reader MAY look there first);
- bare 64-character hex accepted for a 32-byte hash;
- a cMIP MAY define its own label.

§3 The act (cur l.107 to 161)
- Content key, a new one per object (Envelopes, rule 9). FOUND in part: l.70, and l.97 (client conformance, a new key per act signed). "Per media object" and the Envelopes pointer are MISSING.
- Locked bytes, locked hash, inside commitment. FOUND l.67, l.68, l.73.
- Salt is 16 bytes and unpredictable, so the commitment cannot be guessed. FOUND in part, l.89 and l.97. The purpose (unpredictable) is MISSING.
- A hint is a text field of the inside. FOUND l.88.
- Chain, predecessor, named by its root act. FOUND l.107; the wording differs (see B).
- The act is the array [outside, locked, signature]. FOUND l.59.
- Outside keys 0 to 6, with which are required and when each appears: 0 absent only in a genesis; 5 present on public, absent on private; 6 `[+ hash]`. FOUND l.61 to 71. The data match.
- Inside keys 0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11 and their kinds. FOUND l.75 to 90. The data match, but new lists key 7 as `acks` (see next item and D).
- l.153: inside key 7 is not written and never reused. MISSING (contradicted): new l.86 assigns key 7 to `acks`. The ledger, "Envelopes' three: … " (11 Dec), records "`acks` removed".
- Object `[chain, predecessor]`. FOUND l.82.
- The three forms of `ref`. FOUND l.131.
- l.153: the two array forms of a ref are told apart by their first item (bstr or tstr). FOUND implicitly, l.131 (forms given by kind); not stated as a rule.
- Signature `[scheme 1/2/3/hash, key, sig]`. FOUND l.92.
- How it fits, item 1: XChaCha20-Poly1305, nonce, no associated data, ciphertext then 16-byte tag. FOUND l.73 and l.207.
- How it fits, item 2: the outside commits to both. FOUND l.67, l.68, l.95.
- How it fits, item 3, and l.161: act id = tagged_hash("MOR/act", outside), and the signature is not part of it. FOUND l.94 and l.34.
- l.159: a verifier holding two copies of one act id that differ in signature keeps the one with a valid signature (relay: Envelopes, rule 27). MISSING.

§3 The running summary (cur l.163 to 172)
- S(n) is the MMR root over act ids. FOUND l.103.
- Leaf and node tagged hashes. FOUND l.103.
- Peaks highest on the left, one per binary 1 of n. FOUND l.103. The incremental merge procedure (add a leaf, merge equal heights) is not stated step by step.
- Bagging right to left, node(peak, bagged so far). FOUND l.103.
- S(0) is 32 zero bytes. FOUND l.103.
- The act at position p carries S(p−1); the first carries S(0). FOUND l.102.
- What a rotation records in its kept tip is Identity's. MISSING.
- Test vectors S(0) to S(11), given with Envelopes' conformance vectors. MISSING (also absent from new §9).

§3 Every act (cur l.174 to 182)
- Check order: outside, then locked bytes against locked hash, then inside against commitment, then shape and text. FOUND l.95.
- Outcomes: rules 1 and 2 give not an act; rules 3 and 7 and Envelopes 5 give invalid; an unsupported scheme gives unchecked only where no applicable rule fails. FOUND in part: not an act at l.52 and l.95. "Invalid" becomes "not valid (open: the lead)" at l.95. The precedence rule for unchecked versus a failing rule is MISSING.
- Rule 1, one shape in deterministic CBOR; an unlisted key outside or inside gives not an act. FOUND l.52, l.53, l.95.
- Rule 2, at most 128 levels, for the act and for the inside. FOUND l.52, l.95, l.209.
- Rule 3: locked bytes MUST hash to the locked hash, and whoever unlocks MUST check the commitment, else invalid. FOUND l.95 and l.121; the answer is "not valid", marked open.

§3 Sequences (cur l.184 to 193)
- Every everyday act carries a position and a summary. FOUND l.42 and l.102.
- Single lines: at most one predecessor in `prev`. FOUND l.81.
- How an identity splits its sequences is Identity's. FOUND l.101.
- Position is 1 for the first, then +1. FOUND l.102.
- Rule 4: an everyday act MUST carry position, summary and `prev` (at most one entry); a missing `prev` is invalid; more than one entry is invalid, act by act. FOUND in part: l.81 shape and l.102. MISSING: that `prev` is required on an everyday act (new lists keys 0, 1, 4, 10 as required) and that a missing `prev` is invalid act by act. A `prev` with more than one entry is now outside the shape (l.53 gives not an act) rather than invalid.
- l.193: position and summary are not checked act by act; their absence is read as not fitting; they are checked when a line is rebuilt to a kept tip (Identity 4.6), and unchecked to a verifier that cannot rebuild it; proving a private act lies on a line needs its key. FOUND in part, l.102 (check when the sequence is held from its first act; a misfit is not valid). The "not act by act" rule, the kept-tip and Identity 4.6 pointer, and the unchecked-if-cannot-rebuild rule are MISSING. The private-key point is covered in general at l.120.

§3 Chains (cur l.195 to 197)
- Rule 5: `objects` names the chain and the act it follows. FOUND l.107.
- Several entries where one act belongs to several chains. FOUND l.107.
- Several entries of the same chain where branches merge. MISSING.
- "A chain may branch and merge". MISSING. Note that new l.109 makes two acts naming the same predecessor in one chain a fork.

§3 Public and private (cur l.199 to 203)
- Rule 7: a public act's content key at key 5 MUST open the inside, else invalid; anyone can open it. FOUND l.120 and l.95; the answer is "not valid", marked open.
- Rule 8: inside rules are checkable only by key holders; a verifier MUST NOT treat a private act as valid for what depends on its inside until opened, and answers unchecked. FOUND l.120 and l.144.

§4 The common fields (cur l.207 to 215)
- `for`: any act but Identity MAY carry it. FOUND l.132 (MUST NOT on Identity; the MAY is implicit).
- The root of the agreement is the act id of its Terms act. FOUND in part, l.132 ("the act that begins an agreement, as Agreements' part defines it"). "Root" and "Terms act" are not used.
- Only agreements are acted for; `for` never names a person; a person's acts are signed by that person's own keys. FOUND l.132.
- Acting for a person is an agreement of its own, a mandate, built by its cMIP. FOUND l.133 (as a stated cost).
- An act with `for` is made in that agreement's name; whether it counts is Agreements' answer, valid or not valid, by the Terms' power; its own layer answers shown, naming the agreement. FOUND l.132.
- An act without `for` is in its signer's name only, and MUST NOT later be counted as made for anyone. FOUND in part, l.133 (stated cost). The MUST NOT as a rule is MISSING.
- Text act = Text, type 0, one canonical text. FOUND in part, l.134. "Type 0" and "one canonical text" are MISSING.
- Every act of Envelopes, Money, Agreements and Development MUST reach a text, directly or through the acts it names. FOUND l.134.
- Identity and Text acts need none. FOUND l.134.
- An encryption key (Envelopes type 4) needs none. MISSING.
- The route field of each layer (Money `text` or the act it serves; Terms `body`; Statements via `terms`; Envelopes and Development by their own field). FOUND only in general, l.126 and l.134 ("whose key each format gives"). The per-layer list is MISSING.
- No text gives not valid; a route through an act not held gives unchecked. FOUND l.134.
- Rule 6 (refs): a reference means only "look at this"; it is no chain entry; no part reads more into it. FOUND in part, l.131 ("refers to"). "Only look at this" and "no chain entry" are MISSING. new instead makes the first two forms knots (ADDED).
- A web reference MAY carry a hash. FOUND l.131.
- A reference may name the signer, used only to know where to look. FOUND l.131.
- That is never a validity rule; a wrong signer leaves the act valid. FOUND l.131.
- A genesis's signer is as Identity says. MISSING.
- Client conformance: for a public act referenced, the writer MUST hold it and MUST name its signer; for a private one it is the writer's choice; a web reference names no signer. MISSING.

§5 The answers (cur l.219 to 241)
- A verifier answers questions and does not decide disputes. FOUND in part, l.148 and l.161.
- Closed list; a part adds no word of its own. FOUND l.138 and l.160.
- An answer names the rule, the cMIP or the acts, and states its reason. FOUND l.138 and l.159.
- Shown. FOUND l.146; the meaning differs (see F).
- Not shown, always with its reason, including that an act not held might establish it. FOUND l.145; the meaning differs (see F).
- Unchecked: lacks a cMIP, a named act, or a relay's answer. FOUND l.144. The relay-unreachable case is MISSING.
- Invalid: the act itself shows it; it counts for nothing; it stays readable and is shown; it is never invalid if an act not held could change it. MISSING. The word is gone and no decision found merges it into "not valid".
- Valid: one check, including the socket cMIP's rules, with the core's guarantees beneath. FOUND in part, l.140.
- Not valid. FOUND l.141.
- An answer under a socket names its cMIP or "by default"; a cMIP's own default is "by this cMIP's default". FOUND in part, l.159 and l.170 (the default is named). The two set wordings are MISSING.
- "Not valid is not invalid". MISSING.
- Fork. FOUND l.147.
- Not an act (rules 1, 2), with no layer's name. FOUND l.142.
- Not an act of that layer, said with the layer's name ("not a Money act"), or with the cMIP named; one wording. FOUND l.143 and l.38. The naming wording is MISSING.
- dissolved / not dissolved, met / not met (Agreements 5.5.3); settled / not settled (Money 15). MISSING as answers. new l.160 makes them the ground of an answer, never an answer. No decision found that drops them as words.
- Disputed: of a disowned act relied on, and what rests on it; of dissolution where an obligation is disputed; names who disowned and who relied. FOUND in part, l.148. The dissolution case is MISSING.
- As shown, naming what it rests on, and keepers: how many and which. FOUND l.152. "Which" keepers is MISSING.
- As anchored. FOUND l.153.
- Per anchoring, with another anchoring named (Agreements 5.8.5). MISSING.
- As anchored takes the place of as shown; never both. FOUND l.154.
- Relied on, set aside (Agreements 5.12.6). MISSING.
- The rail's four words (valid, invalid, pending, unknown), the Module's own, kept apart from the core's. MISSING.
- Development gives its answers in the list's words; a verification rule's output keeps its own specification's words. MISSING.
- Every part answers in the list's words. FOUND l.138.
- Where two layers answer of one act, a client shows each answer marked as its layer's. MISSING.
- How any reader answers, 1: latest, what else, anything after, all given as shown; MUST NOT be given as latest or whole; no one proves nothing came after. FOUND l.116 and l.152.
- 2: for an answer about the world, a verifier MUST report who stated it. MISSING.
- 3: a verifier MUST NOT report value moved except on a receipt (Money 5, 9, 11). MISSING.
- 4: unchecked when lacking a cMIP, an act, or a relay's answer. FOUND l.144. The relay part is MISSING.
- 5: a verifier that stops answers unchecked and says how far it followed; it MUST NOT answer not shown or invalid because it stopped. MISSING.

§6 Sockets (cur l.245 to 276)
- Task: a question the core hands to a cMIP, most through a socket. FOUND l.165; the wording differs (see B).
- Socket: every field naming a cMIP as the answer is a socket, and nothing else; a field naming a relay, a Module or an act is not. FOUND in part, l.165. The exclusion of relay, Module and act fields is MISSING.
- Tasks 1, 3, 6 and 11 are asked another way. MISSING (contradicted): l.165 says "A task is a socket".
- Each task states its question, what it accepts and what it produces, in its layer's part. MISSING.
- One cMIP per socket, with its parameters. FOUND l.166 (at most one). Parameters are MISSING.
- The same question in two fields is two tasks. MISSING.
- An empty socket takes the part's default, else asks nothing; a default is a declared option, never a third rule; "by default". FOUND in part, l.170. "Else asks nothing" and "declared option, never a third rule" are MISSING.
- cMIP: fills a task; anyone may write one; named by fingerprint, which is its MOR name; declares its tasks. FOUND l.166, l.168, l.171. "Anyone may write one" and "MOR name" are MISSING.
- A verifier counts a cMIP only for the tasks it declares. FOUND l.168.
- One cMIP may fill several sockets, asked each apart. FOUND l.166. "Asked each apart" is MISSING.
- Many cMIPs may compete; the signer chooses. MISSING.
- Module: under a cMIP or a part (a rail, an anchoring's Module, a media player). FOUND l.166; the definition differs (see B).
- A Module signs nothing, holds nothing and is paid nothing; evidence of use is signed by a party (Development 9, 15). MISSING.
- Answers with their ground; the verifier never computes a task's output itself. FOUND l.167. "Never computes it itself" is MISSING.
- What no cMIP may break:
  - who signed: FOUND l.169;
  - what names what: FOUND l.169 (knots);
  - fork: FOUND l.169;
  - the words and how they are given: FOUND l.169;
  - declared tasks only: FOUND l.168 (as a rule, not in the list);
  - a status or money record counts only with something the beneficiary could not produce alone: MISSING;
  - a protection over a party needs that party's signature to change: MISSING;
  - no cMIP answers over a dispute without naming it, shown as disputed until settled: FOUND in part, l.148 (as an answer rule, not a guarantee);
  - each layer's own guarantees: FOUND l.169.
- One numbering, never reused; 7 not given. FOUND l.175.
- l.274: how tasks 1, 3, 6 and 11 are asked (claim by the adopted cMIP; link proof; rail Module field 5; anchoring Module field 5). MISSING.
- l.276: anchoring is task 11, Envelopes'; its one socket is Terms `anchoring`. FOUND l.180, but the layer is now Agreements. The ledger's "'Anchoring' is the pointing; what is pointed at is the record" (17 Dec), the lead's to-check: task 11 is Agreements', its number kept; Envelopes' words move to Agreements.
- l.276: how an anchoring is named is Envelopes' part (Envelopes §5). DROPPED by the same entry (17 Dec).
- The anchoring cMIP is the one its Module works under. MISSING.
- An act that names an anchoring is **anchored**. MISSING as a definition. new l.115 says "Any act can be anchored", and l.208 leaves how open.

§7 The header and the three verbs (cur l.280 to 325)
- The header is the client's, never the verifier's; a human translation of the few fields needed to decide; written by a tool into the text an act finds; no answer rests on it. FOUND l.187.
- The test for a line: needed in order to decide; no byte means no line. FOUND l.188.
- Which acts: Envelopes, Money, Agreements and Development carry lines; Identity and Text none. FOUND only implicitly (l.191, "every act that has a header"). The explicit rule is MISSING.
- The layer is read from inside field 0 `spec`. MISSING.
- In a list, Identity and Text acts are written by layer and type name in C3's form. MISSING.
- One template; an act's header is the lines for the fields it carries. FOUND l.188.
- Five common lines; layer lines and C5's fields in the parts. FOUND l.191 (count and content differ; see E).
- Statement and pointer, defined. MISSING.
- A pointer is shown in the Written-for-people forms. MISSING.
- Core names only, never a human word. FOUND l.188 and l.191.
- An amount is shown in Money's terms. MISSING.
- The meaning of "wherever present" and "always"; the backquote and "and" form conventions. MISSING.
- Positions: counted from 0 in the bytes, MUST be shown from 1. MISSING.
- `for`'s line A2 is a common line, in Agreements' form. FOUND l.191.
- `prev` and `refs` are never C5 entries. MISSING. new l.191's "the acts it names" does not exclude them.
- No verifier answer is a line; a client MAY show it beside, marked as the verifier's. FOUND l.188.
- The header is lines inside the text, written by a tool from bytes; it MUST NOT be written by hand. FOUND l.190 (client conformance).
- Text first; the software prepares the acts, publishes the text, then the acts; the header names no later act; one text serves several acts. FOUND l.189 and l.134.
- Blocks: one per prepared act; an act made before the text is named by fingerprint; a later act is compared with the nearest block on its route; common lines shown, not compared. FOUND in part, l.189 (an earlier act is named by act id). The rest is MISSING.
- The least form, items 1 to 6 (`MOR header` … `MOR header end`, empty line; `act` N; "name: value"; order C2 to C5 then the layers'; `; ` separators and `to come`; canonical text, no tab, no trailing space). MISSING.
- Routes: no text gives not valid; not held gives unchecked. FOUND l.134.
- Client conformance, matching:
  - compare line by line, by value: FOUND l.190;
  - pointer compared by fingerprint, `this text`, `act` N: MISSING;
  - block-matching criteria (kind, signer or `to come`, for, route): MISSING;
  - the wordings "shown, not compared" and "shown: not a line to compare": MISSING;
  - matching, not matching, not in header: MISSING;
  - a mismatch is the client's decision: FOUND l.190;
  - a good client refuses, labels "not matching", makes it non-actionable: MISSING (new says "the core sets no rule for it");
  - no verifier can check it; one compromised client sees nothing: MISSING.
- No line for: `to` (MISSING), title or name (FOUND l.188), referral (MISSING), Identity's acts or fields (MISSING explicitly), nonce, salt, hashes, content key (MISSING), stand-on as its own line (MISSING), cMIP author, text or name other than fingerprint (MISSING), verifier answers (FOUND l.188), meaning (FOUND l.188), human word (FOUND l.188), the rest is the part's (FOUND l.191).
- Relay: a server operated by an identity; homes and keepers are relays in roles. FOUND in part, l.195 (a server running a relay program). "Operated by an identity" and homes and keepers are MISSING.
- Uploader lodges, relay relays (reads nothing, vouches for nothing), client fetches. FOUND l.195.
- The core asks a relay only to accept the lodge, relay the act and let clients fetch. DROPPED or contradicted: new l.198 says no rule requires a relay to answer or accept. The ledger supporting new: "A shared language for transport, defined by the relays" (29 Nov): "no relay is required to answer it"; a relay program may refuse whole kinds of act.
- A relay MAY do more, as a service. MISSING (l.198 gives a different MAY: refuse).
- Nothing a relay says is trusted unless signed. MISSING.
- Transport is not specified; a relay program's statement is Development's. FOUND l.197.

§9 (cur l.329 to 334)
- The keys of `text` are each part's; Money's is the encoding's. FOUND in part, l.126. Not listed in §9.
- `for` is one field, key 11, in Terms and Statements too. FOUND l.90 and l.126.
- The identifier of a relay is its operator's identity. MISSING.
- One root, seven names; `spec` names the chapter. FOUND l.205.
- Running-summary test vectors. MISSING.

ADDED (in new, with no counterpart in cur)
- l.55: any non-canonical text string, map keys included, makes the bytes not an act.
- l.94: a verifier MUST compute the act id from the outside as held, and MUST name the act by it alone.
- l.95: the opening order as a MUST sequence; mismatch gives "not valid (open: the lead)".
- l.96: the payload's closed-format failure gives not an act of that layer, "the shape not in question".
- l.97: client conformance: a new content key, nonce and salt for every act.
- l.101: **Sequence** defined.
- l.102: the full sequence check by a verifier holding the sequence from its first act.
- l.103: **Running summary** and **empty summary** as bold definitions.
- l.107: **root** of a chain, bold.
- l.108: chain order records adding, not creation; "before" read inside a chain; knots across chains. From the ledger, 17 Dec, "Order inside a chain and across chains"; it was Envelopes rule 16.
- l.109: two acts of one chain naming the same predecessor: MUST answer fork.
- l.113: any act id in a held act's field is a knot; a verifier reads fields, not text or work content.
- l.114: **Shown after**; a path not held gives unchecked.
- l.115: any act can be anchored; only Agreements reads an anchoring.
- l.116: stated cost: no answer of absence except as shown.
- l.121: the outside is readable by any holder; anyone MAY check the locked hash.
- l.122: `to` decides no answer; delivery is transport.
- l.126: **common field**, six of them, including `acks` at key 7.
- l.130: `acks` names other signers' acts acknowledged; each is a knot (open).
- l.131: reference forms 1 and 2 are knots; a fetched act MUST have the act id named; nothing in a web resource is checked.
- l.132: `for` naming a held act that does not begin an agreement gives not valid.
- l.133: the mandate stated cost (an agent is an agreement as a party from the start).
- l.138: **verifier's answer**.
- l.140: valid includes "in Agreements, always under the cMIPs named".
- l.144: an answer depending on an unchecked answer is unchecked; a missing cMIP gives unchecked for every question it answers.
- l.148: disputed is Agreements only; covers an act a rotation left out; never names one at fault; the core settles nothing; a contest may follow.
- l.158: MUST answer alike for the same acts held.
- l.159: MUST name the cMIP by fingerprint; MUST name the default.
- l.160: layer or cMIP computations are the ground, never an answer; no human word is an answer.
- l.161: where nothing can be computed, say so by unchecked, not shown or disputed, and leave it to people.
- l.168: MUST ignore an answer or act for an undeclared task.
- l.169: a cMIP MAY add rules and MUST NOT relax the core's; the core's rule decides; the list adds shape and act id, held or not held, the direction.
- l.170: a verifier without the named cMIP answers unchecked.
- l.171: a specification's publishing act is signed, and its signer is read from it.
- l.173: included commentary: no registry.
- l.187 and 188: **Header** and **Template** redefined; "a header uses only the lines its acts need".
- l.191: common line "each cMIP it names, by fingerprint, with the tasks it fills"; the stand-on line tells "no longer valid" apart from "relied on".
- l.193: included commentary on the header.
- l.195: **relay program** and the bold verbs **lodges**, **relays**, **fetches**.
- l.199: the same act wherever fetched; what a layer makes of place is its part.
- l.200: a relay reads the outside and MAY check the locked hash.
- l.201: the first hop to an identity's acts is not the core's; a pointer in a cMIP's form; no place where everything is found.
- l.205: Development states chapter byte boundaries.
- l.206: founding schemes 1, 2, 3, fixed; no post-quantum scheme (open).
- l.207: the lock is one scheme, and no field names another.
- l.208: how an act is anchored (open).
- l.209: nesting depth, repeated.

## B. Definitions word for word

§1, §2 and §3 up to "Held, or not held": cur l.5 to 47 and new l.5 to 47 are byte-identical (diff is empty). No word, punctuation or bold differs.

Differences around them:
- The title line differs (cur "# MIR: MOR Inscribed Rules"; new "# MOR Inscribed Rules").
- new has two blank lines after l.47 (l.48 and 49); cur has one.

Cross-references inside the identical text that now point nowhere in new:
- "rules 7 and 8" (l.41) and "rule 4" (l.42). new has no numbered rules.
- The definitions still cite "(§7)" for relay, which new §7 does define.

Definitions in later sections that new words differently:
- Chain. cur l.113: the acts on one object, each naming in `objects` the chain and the act it follows, that act its predecessor; named by its root act. new l.107: a line of acts beginning at one act, its **root**, named by the root's act id; later acts name the chain and its **predecessor**.
- Root. cur l.207: **root** = the root of an agreement, the act id of its Terms act. new l.107: **root** = the first act of a chain; new l.132 avoids "root" for agreements.
- Text act. cur l.209: an act of Text, type 0, whose payload carries one canonical text. new l.134 (not bold): the Text act that carries the act's human form, with its header.
- text. cur l.209: **text**, the Text act an act finds. new: `text` as a payload field naming it by act id.
- Reference. cur l.302: the field `refs`, by which an act says "look at this" of an act it does not stand on. new l.131: one of three forms (act id; [act id, signer]; [address, hash]).
- Content key, locked bytes, locked hash, inside commitment, salt. Bold-defined in cur l.109 to 111. Not bold-defined in new; they are table rows (l.67 to 70, l.73, l.89).
- Task. cur: a question the core hands to a cMIP, mostly through a socket. new: one question an act leaves to a cMIP.
- Socket. cur: a field of an act that names the cMIP that answers it; not every task has one. new: the field of an act's format naming the cMIP; "A task is a socket".
- cMIP. cur §6: a community specification that fills a task; anyone may write one; fingerprint = MOR name. new l.166: a specification (§3) that fills one or more sockets (with §1's "community specifications that plug into the core's sockets").
- Module. cur: a specification under a cMIP or a layer's part (a rail, the anchoring's Module, the code that plays a media type). new: a specification a cMIP leans on and names by fingerprint (a signature scheme, a rail, a machine a rule runs on, the reading of a record outside MOR).
- Header. cur: the human translation of the bytes of the few fields a person needs, written by a tool into the text an act finds. new: lines at the head of a Text act that is the human form of one or more acts, each the translation of one field.
- Template. cur: the one form of the header for every layer. new: the one list of lines a header may carry.
- Statement and pointer. Bold in cur l.286; absent in new.
- Relay. cur: a server operated by an identity, which relays acts; homes and keepers are relays in roles. new: a server running a relay program.
- Uploader. Bold in cur; in new the verbs are bold instead.
- Anchored. Bold in cur l.276; not defined in new.
- Shown, Not shown, Valid, Unchecked, Disputed. See F.
- Not an act of that layer. Bold in cur §3 l.38 (identical in both) and cur §5. Not bold in new §5 l.143.
- Fork. Bold in §3 of both. Not bold in new §5 l.147.

## C. The task table as data

Current table (cur l.253 to 272), as number | layer | name | socket. The current table has no socket column; only row 11 names one.
1 | Identity | Identity proofs and credentials | none in table (asked of a claim, by the cMIP a reader adopts, l.274)
2 | Identity | Naming | none in table
3 | Identity | Outside link proofs | none in table (asked of a link claim's proof, by the cMIP a reader adopts, l.274)
4 | Text | Text format | none in table
5 | Envelopes | Media interpretation | none in table
6 | Money | Payment | none in table (through the rail Module a receipt names, its field 5, l.274)
8, 9, 10 | — | not given, and never reused
11 | Envelopes | Anchoring | its one socket: Agreements' Terms, `anchoring`
12, 13, 14, 15 | — | not given, and never reused
16 | Money | Routing | none in table
17 | Money | Custody | none in table
18 | Agreements | Body | none in table
19 | Agreements | Completion | none in table
20 | Agreements | Power | none in table
21 | Agreements | Ending condition | none in table
22 | Agreements | Spot | none in table
23 | Agreements | Kind | none in table
24 | Agreements | Keepers | none in table

Not given or retired in cur: 7 (l.251, "not given, and never reused"); 8, 9, 10; 12, 13, 14, 15. Retired otherwise: none.

New table (new l.177 to 181)
- Has: 3, 11, and 18 to 24 as one row ("Agreements' seven sockets", socket open).
- Lacks: 1, 2, 4, 5, 6, 16, 17, and the individual names of 18 to 24 (Body, Completion, Power, Ending condition, Spot, Kind, Keepers).

Differences
- 3: name "Outside link proofs" in cur, "link to another protocol" in new. cur asks it without a socket; new has a socket column marked open.
- 11: layer Envelopes in cur, Agreements in new. new follows the ledger (17 Dec, lead's to-check: task 11 is Agreements'). Name "Anchoring" in cur, "anchoring" in new. Socket the same: `anchoring`, in Terms.
- Not given: new l.175 lists 7, 8, 9, 10 and 12 to 15. This matches cur exactly.

## D. The common fields as data

Current: §4 is titled "The common fields" and treats three, with no term "common field".
- `for`: inside key 11 (hash; never on Identity).
- `text`: the route field; its key is each part's, and Money's is the encoding's (§9).
- `refs`: inside key 8 ([+ ref], three forms).

`prev` (key 2, rule 4) and `objects` (key 3, rule 5) are treated in cur §3 (Sequences, Chains), not in §4. Inside key 7 is "not written, and never reused" (l.153). There is no `acks` anywhere in cur.

New, l.126: six common fields, prev 2, objects 3, acks 7, refs 8, for 11, text (payload key per format).

Compare
- prev 2: same key; cur §3, new common.
- objects 3: same key; cur §3, new common.
- refs 8: same key; both.
- for 11: same key; both.
- text: same in both (per part or format).
- acks 7: ADDED in new. Contradicts cur l.153, and the ledger "Envelopes' three: … " (11 Dec), which records `acks` removed.
- hint 9: in neither list (both have it in the inside).

## E. The header's common lines as data

Current (cur l.292 to 300), as label | name | written from:
C1 | act: the act's own id | the act id computed from the outside (pointer, always, mact)
C2 | signer: the identity that signed | outside key 0 `signer` (pointer, always, mid)
C3 | kind: layer, type, kind | inside key 0 `spec`, key 1 `type`, plus the part's kind field (statement, always; a cMIP type gives the cMIP's mspec and the type)
C4 | text: the route to the text | the field of the act's route to its text (§4) (pointer, always, mact or `this text` or `none`)
C5 | chain: what the act stands on | each stand-on field its part lists (pointer, wherever present; excludes `prev` and `refs`)
A2 | for: agreement acted for | inside key 11 `for` (a common line, in Agreements' form)

Block order (least form item 4): C2 to C5, then the layers' lines. C1 is the block's opening `act` N line.

New §7 l.191, in order, all marked open:
(1) the signer
(2) the layer and type, in core names
(3) what the act stands on, the acts it names, a closing pointer ("no longer valid") told apart from "relied on"
(4) the agreement it is made for, where `for` is carried
(5) each cMIP it names, by fingerprint, with the tasks it fills

Compare
- C1 (act): missing in new.
- C2 = new (1).
- C3 = new (2). The part-given kind (for example a Statement's) and the cMIP-type form are not mentioned in new.
- C4 (text): missing in new.
- C5 ≈ new (3). new adds the no-longer-valid versus relied-on distinction (the ledger, 29 Nov, "The header's lines, one by one", the lead's to-check). new does not state the exclusion of `prev` and `refs`.
- A2 = new (4).
- new (5), cMIP fingerprint with tasks, has no common-line counterpart in cur (cur only gives a cMIP's mspec inside C3 for cMIP-defined types). Ledger source: 29 Nov "The header's lines, one by one", "A cMIP in the header".
- Count: cur has 5 C-lines plus A2; new has 5 lines.

## F. Answers

Current words (cur §5): shown; not shown; unchecked; invalid; valid; not valid; fork; not an act; not an act of that layer; dissolved and not dissolved; met and not met; settled and not settled; disputed.
Current qualifiers: as shown; as anchored; per anchoring; relied on, set aside.
Kept apart in cur: the rail's four Module words (valid, invalid, pending, unknown).
Set wordings in cur: "by default"; "by this cMIP's default". Header client wordings in §7: "shown, not compared"; "shown: not a line to compare"; matching, not matching, not in the header.

New words (§5): valid; not valid; not an act; not an act of that layer (not bold); unchecked; not shown; shown; fork (not bold); disputed.
New qualifiers: as shown; as anchored. Never both.

In cur only: invalid; dissolved and not dissolved; met and not met; settled and not settled (new l.160 makes these the ground, not answers); per anchoring; relied on, set aside; the rail's four; "by default" and "by this cMIP's default" as set wordings.
In new only: none.

Meanings that differ
- shown. cur: the acts held establish it under the rules, and it is also the answer about what rests above. new: the act names the thing and no more.
- not shown. cur: the acts held do not establish it; reasons include that an unheld act might. new: the verifier lacks nothing and the acts held do not show it (examples: no order, nothing to resolve, not yet anchored).
- unchecked. cur includes an unreachable relay a rule names. new drops the relay and adds a scheme, a Module, and a key not given.
- valid. cur: one check including the socket's cMIP, with the core's guarantees beneath. new: "the core can verify it", with the checks listed; in Agreements, always under the named cMIPs.
- disputed. cur also covers a dissolution with a disputed obligation, and is not limited to one layer. new: Agreements only; adds "an act its signer's rotation left out"; never names one at fault.
- as shown. cur names "how many and which" keepers. new names only how many.
- Not an act of that layer. cur: said with the layer's or the cMIP's name. new: no naming wording.
