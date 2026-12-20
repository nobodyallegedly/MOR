*A comparison of the current Envelopes chapter (`docs/mir/MIR.md`, lines 1057 to 1339, called CURRENT) with the new one (`docs/mir/next/MIR.md`, from `# Envelopes`, line 712, to the end, called NEW), read under the new frame, Identity and Text (`docs/mir/next/MIR.md`, lines 1 to 711), against the code (`core/src/envelopes.rs`, `core/src/lock.rs`, `core/src/act.rs`, with `core/src/chain.rs` and `core/src/hash.rs` where they bear) and the data file `docs/mir/next/envelopes-data.md`. Written by a fresh comparison session. CURRENT is described and never quoted; NEW is quoted where useful. A record of work, not a decision; nothing here proposes wording.*

Verdicts: **FOUND** in NEW (same, or different, and how); **THE FRAME'S** (the substance now stands in the new frame, or in Identity or Text of `docs/mir/next/MIR.md`); **DROPPED** (in neither), with whether CURRENT or the data file names a decision. "New frame" always means `docs/mir/next/MIR.md` lines 1 to 262. A note on numbering: the new frame has **no numbered rules** (its rules are unnumbered bullets), so every NEW sentence of the form "the frame's rule n" points to nothing by number; where the substance is in the new frame, the section is named below.

## 1. Rules by number

### 1a. Numbered rules, 1 to 32 (CURRENT's highest is 32)

- **Rule 1** (not written in CURRENT; the frame's rule 1, one shape in deterministic CBOR). THE FRAME'S: new frame §3, "Encoding and conventions" (deterministic CBOR, "A verifier MUST answer not an act") and "Keys"; §5, "not an act". NEW also leaves it unwritten ("Rules 1, 2 and 3. Not written: the frame's rules 1, 2 and 3"), citing frame rule numbers that no longer exist.
- **Rule 2** (not written; the frame's rule 2, nesting depth). THE FRAME'S: new frame §3, "Deterministic CBOR" (128 levels) and §9, "The nesting depth". Same dangling number in NEW.
- **Rule 3** (not written; the frame's rule 3, the lock and the commitments match). THE FRAME'S: new frame §3, "The shape of an act", "Opening" bullet (locked hash, key opens, inside commitment; failure is invalid). Same dangling number in NEW.
- **Rule 4. The signature scheme.** FOUND in NEW, rule 4, DIFFERENT. CURRENT: the signature and its scheme are checked as Identity says, and a scheme the verifier does not implement makes the act unchecked, never valid. NEW: an act of this part is an everyday act checked under founding scheme 1, the signing key's; scheme 4, `XWING`, is the one key-exchange scheme, signs nothing; no act of this part is signed under scheme 4, and no key of scheme 1, 2 or 3 is an encryption key. CURRENT's "unimplemented scheme gives unchecked" is gone: the new frame (§3, "How an act is signed"; "The shape of an act") makes every verifier implement both founding schemes, says no act is unchecked for its scheme, and makes scheme 3 or a hash in an act's signature invalid. NEW's "keys 1 to 3 are never encryption keys" was in CURRENT's §3 scheme paragraph, not in rule 4.
- **Rule 5. Canonical text.** FOUND in NEW, rule 5, same decision. CURRENT: every text field, meaning every CBOR text string anywhere in the inside, map keys included, at any depth, whatever the specification, must be canonical (Text, rule 1); otherwise invalid. NEW: names the text strings this part defines (a bake's key 6 hints), says they are canonical as every text string is, and that a bake carrying a non-canonical one is invalid "as the frame says"; the general reach (every string, map keys, any depth) is now the new frame's (§3, "Text in an act"; §5, invalid) and Text's rule 1. Added in NEW: a work is not a text string of an act, no rule of Text applies to a work, and a verifier reads nothing of it.
- **Rule 6. Hints never decide.** FOUND in NEW, rule 6, same decision. CURRENT: a hint must never be used for a validity decision, the inside's hint and a bake's fetch hints included. NEW: the same two hints, no answer rests on them; adds that where bytes are fetched from, whether the place answers and what it serves decide nothing, fetched bytes are the media only if they pass rule 21, and a client MAY look first where a hint says. Also stated by the new frame §3, "Hint".
- **Rule 7** (not written; the frame's rule 7, a public act's key opens it, or invalid). THE FRAME'S: new frame §3, "Public and private", first bullet ("A public act whose content key does not open its inside is invalid"). NEW: "Not written: the frame's rule 7" (dangling number).
- **Rule 8. Identity acts are public.** FOUND in NEW, rule 8, DIFFERENT. CURRENT: every act of Identity and every encryption key must be public, a private link excepted; a private one is invalid; these acts go through the same lock with their key attached so that every act has one shape. NEW: which Identity acts are public is Identity's (its rule 17), this part adds nothing and delivers a private Identity act's key like any key; an encryption key is a public act, and one that is not public "is held in part by every verifier that lacks its key ... and counts for no container". So the answer for a private encryption key changes from invalid to held in part (unchecked by the new frame, §3 "Public and private") plus "counts for no container". The Identity side: Identity rule 17 in the new text answers invalid only for a private Identity act of another type that a verifier opens. The one-shape sentence: THE FRAME'S (new frame §3, every act one shape; key 5 on a public act). The code still answers a private encryption key as a format failure, "an encryption key is a public act (Envelopes rule 8)" (`core/src/chain.rs`, around line 636).
- **Rule 9. A new key for every object.** FOUND in NEW, rule 9, same decision, broadened. CURRENT: client conformance; a content key is never used for two objects; no verifier checks, no answer reads it. NEW: client conformance; a new content key and a new nonce for every media object, never those of an act or another object (citing the new frame §3, "Fresh values", which covers acts); and a new container key, a new nonce and fresh randomness for every capsule of every container; no verifier can check it.
- **Rule 10** (not written; the frame's rule 8, a private act counts only once opened). THE FRAME'S: new frame §3, "Public and private", first bullet (held in part, decides nothing, unchecked) and "Held, or not held". NEW: "Not written: the frame's rule 8" (dangling number).
- **Rule 11. A private act reaches its recipients with its key.** FOUND in NEW, rule 11, DIFFERENT. CURRENT decides: (a) a private act must reach its recipients in a sealed container carrying its content key, or have its key delivered by a key delivery; (b) a key delivery must name the act or bake whose key it carries; (c) a private key delivery must be addressed to the recipient whose encryption key its container is locked to, or, for a bare key, carry no `to`; (d) a key delivery is valid as an act by its shape alone; its key is used only if it opens what it names, and one that does not is ignored and shown so by the client. NEW: describes the same routes (container with key in the contents; key delivery with key 2 for media, without it for an act; key delivery sealed or published to no one); containers sealed to the counting encryption key (rule 15) or a bare key; how a bare key reached the sender is not the core's. Differences: (d) is reversed: NEW makes the verifier check that key 1 opens what it names where held, and a key that does not "delivers nothing, and the key delivery is answered not valid, naming the act (open: the lead, the answer word)"; not held gives unchecked. (c) becomes client conformance ("a client MUST seal a private act for the recipients the act names in `to`, and MUST NOT name in a container's `to` an identity the inner act does not name; an act sealed to a bare key MUST carry no `to`"), the opening-side check being in §3 "Opening a container" and rule 12. Added: which recipients is the signer's, where a container is lodged is the signer's choice, inbox route a hint, delivery transport; a stated cost that the container's address is readable (who is addressed is not hidden, only what; a bare-key container shows no recipient). CURRENT's commentary and stated cost after rule 11 are listed below (U62, U63).
- **Rule 12. A container that fails delivers nothing.** FOUND in NEW, rule 12, same decision, extended. CURRENT: a container must follow §3's format; one whose capsule or contents fail the opening step, or whose inner act fails the addressing step, delivers nothing; a client must not treat its inner act as delivered, and does not hold it through that container. NEW: the recipient opens in §3's order, any failing step delivers nothing (no act and no key held from it, nothing answered of the inner act from it); lists the failing steps; a container is not an act, so its failure makes no act invalid or not valid; what the recipient holds of the inner act's bytes is what it is to the frame; a container failing for one recipient MAY open for another; the core names no container, a relay MAY name one by its bytes' hash. Note: NEW's answers paragraph lists "a container that fails, for the inner act" under unchecked, while rule 12 says nothing is answered of the inner act from it.
- **Rule 13** (not written; the frame's rule 4, position and summary). THE FRAME'S: new frame §3, "Sequences". NEW: "Rules 13 and 14. Not written: the frame's rules 4 and 5" (dangling numbers).
- **Rule 14** (not written; the frame's rule 5, chains). THE FRAME'S: new frame §3, "Chains".
- **Rule 15. Forks.** FOUND in NEW, rule 15, same decision for the general fork, much extended. CURRENT: two valid acts naming the same predecessor in one chain are a fork, provable from signatures and insides; whether normal or a conflict, and what resolves it, is the defining part's. NEW, "Chains in `objects`": two acts of whatever layer naming one chain with one predecessor, neither naming the other, are a fork; "this part answers fork for it", and what it means is the layer's part; the same is in the new frame §3, "Chains" and "Fork". Difference: CURRENT requires both acts valid; NEW and the new frame say two (held) acts. Added in NEW: the encryption-key chain's counting and forks (moved here from CURRENT's §4.3 paragraph, U59); two bakes with one work hash are no fork, must be shown as carrying one work, never picked between; the theft stated cost (moved from CURRENT §4.12, U71).
- **Rule 16. Order.** THE FRAME'S. CURRENT: the order of a chain tells when acts joined it, not when the things they concern came to be; within a chain, earlier is judged relative to a named act; between chains, order comes from knots. This now stands in the new frame §3, "Chains", second bullet, word for word in substance. NEW reuses the number and title for other content: order among this part's acts is read from knots only; a key delivery shows after what it names; a bake after its Text act and the acts its fields name, and nothing else; two unjoined bakes show no order; no answer rests on an anchoring; a relay's order is no order of the core.
- **Rule 17** (not written; CURRENT points to the companion, 7.2). FOUND in NEW: "Rules 17, 18 and 19. Not written, and never reused." Same; the pointer to the companion is not kept (the data file says the record of why is the current companion's).
- **Rule 18** (not written). FOUND, same, as rule 17.
- **Rule 19** (not written). FOUND, same, as rule 17.
- **Rule 20** (not written; the frame's rule 6, references). THE FRAME'S: new frame §4, `refs`. NEW: "Not written: the frame's rule 6 (the frame, §4)" (dangling number; the section is right).
- **Rule 21. Check the media against the work hash.** FOUND in NEW, rule 21, DIFFERENT. CURRENT: a client must check unlocked media against the work hash before treating it as the work, and before counting a delivery of it as made, on which an agreement may rest. NEW: a verifier holding bytes said to be a bake's locked media must check, in order, plain SHA-256 against key 2, that the key and key 4's nonce open them (where it holds the key), that the result is key 3 bytes long, and that its `MOR/work` hash equals key 1; failing bytes are not the bake's media, "shown as not matching", and the bake is neither invalid nor not valid for it; the bake's own answer does not rest on its media; matching is unchecked until the media is held; with media and no key, only the first step, the rest unchecked. Changes: actor client to verifier; steps added (locked hash, key, size); CURRENT's clause on counting a delivery as made, on which an agreement may rest, is not in NEW (DROPPED, no decision named).
- **Rule 22. A size that does not match is shown.** FOUND in NEW, rule 22, DIFFERENT. CURRENT: a client that unlocks media whose size differs from field 3 shows so; it cannot be checked without the media key, so it is no validity rule and changes no verifier's answer. NEW: a size mismatch makes the bytes not the bake's media (rule 21's third step), and the verifier must show the stated and found sizes with its answer; client conformance: show key 3's size before fetching or unlocking, and show a mismatch in place of the media, never the media as the bake's. Still changes no answer on the bake itself (rule 21).
- **Rule 23** (not written; Money, rule 2). FOUND, same: NEW "Rule 23. Not written: Money, rule 2." Note for both: in the current Money chapter, rule 2 (line 1494) is about the two pots changing with different keys, not about a bake's payment, so this pointer lands on an unrelated rule.
- **Rule 24. A bake is never withdrawn.** FOUND in NEW, rule 24, same decision. CURRENT: the protocol never withdraws a bake; that its uploader lodged the bytes stays true; each stop lives where its act lives (frame §2); removing bytes from homes and relays is their policy, never a verifier's answer. NEW: no act withdraws, replaces, corrects or ends a bake; type 3 is not defined; answered by this part and Identity's whatever its signer publishes later; a later bake of the same work is another bake; what a relay no longer holds or a client no longer shows is theirs (rule 29). Added: a bake its signer's rotation left out or disowned is not valid as Identity says. "Each stop lives where its act lives" is in the new frame §2.
- **Rule 25** (not written; the frame §7). THE FRAME'S: new frame §7, "The three verbs". NEW: "Rule 25. Not written: the frame, §7."
- **Rule 26. Operated by identities.** FOUND in NEW, rule 26, same decision. CURRENT: a relay's statements are signed by its operator's identity; a relay is named by that identity and has none of its own; homes and keepers are relays in particular roles; the relay at an inbox route is a relay in another role. NEW (marked "A relay's"): named by its operator's identity and nothing of its own; whatever it states counts only as that identity's signed act, and this part defines no such act; its program states what it does as Development says; its acceptance conditions are its own, its refusal no answer. Homes and keepers as roles: THE FRAME'S (new frame §7, "A home and a keeper are relays in roles"). The inbox-route relay as a role: DROPPED, no decision named.
- **Rule 27. What relays check.** FOUND in NEW, rule 27, DIFFERENT. CURRENT: a relay SHOULD check an act's signature and that its locked bytes match the locked hash; it cannot and need not read a private act; a relay holding a copy whose signature it could not verify SHOULD replace it with a copy of the same act id whose signature it can verify. NEW: a relay reads the outside; it MAY check that the bytes are an act, the locked hash, and rule 21's first step for media; needs no key, reads no inside; MAY refuse failures by policy; never decides (holding, lacking and order are no evidence; nothing it does changes an answer); of two copies differing in signature it MAY keep either or both, and the verifier keeps the valid one "(open: the lead)". Changes: the SHOULD on checking the signature is gone (no signature check is named at all); the SHOULD on replacing a copy becomes a MAY keep either or both.
- **Rule 28** (not written: a relay's statement of what it holds is no act of the core; how a relay program states what it does is Development's). FOUND, same: NEW rule 28 says the same and points to the same places.
- **Rule 29. Storage and delivery policy.** FOUND in NEW, rule 29, same decision, extended. CURRENT: what a relay keeps, whose deliveries it accepts, how long and at what price is the relay's own. NEW: defines "storage and delivery policy" (what it holds, how long, for whom, which acts it refuses), stated in its program's statement; no rule requires holding or delivering anything; stated cost: what nobody holds is unchecked for everyone, delivery is the signer's interest; client conformance: lodge acts and their containers where recipients fetch, and locked media where the bake's hints say. Price is not named in NEW (DROPPED, no decision named; minor).
- **Rule 30. Nothing under a specification the client lacks.** FOUND in NEW, rule 30, DIFFERENT. CURRENT decides: (a) what a client never signs, pays or accepts is the frame's (§2); (b) an act whose specification the client does not implement is unchecked, naming the specification; (c) an act whose type its specification does not define, or whose payload is outside that type's format, is not an act of that layer wherever the specification is implemented, and unchecked where it is not; (d) an act whose named specification is an act that is no specification is unchecked to every verifier, naming that act; (e) a later format is a new specification with a new name (Development, rule 4), and an act under it is unchecked to a client that has not adopted it, never invalid. NEW: a verifier not implementing a specification named in `spec` or in a socket answers unchecked for every question it answers and no other, after running the byte checks first (an act those find invalid is invalid); in this part, an unimplemented media type makes only the reading unchecked (the bake still checked by rules 21 and 22); a key under an unimplemented key-exchange scheme is used for nothing, not sealed to, and a capsule to it does not open; a client meeting an unimplemented layer does as the frame §2 says. (a) THE FRAME'S (new frame §2, "Client conformance"). (b) FOUND. (c) THE FRAME'S (new frame §3, "Closed formats"; §5, "not an act of that layer"). (d) DROPPED, no decision named (neither NEW nor the new frame has it). (e) DROPPED, no decision named.
- **Rule 31. Adopted by opt-in.** FOUND in NEW, rule 31, DIFFERENT. CURRENT: only a pointer, adoption is Development's (Development, rules 10 and 11). NEW: a media type counts for a client only where adopted, and is read only under adopted types; the media types and published key-exchange schemes a client adopts are its choice; nothing is required of a client beyond the three types, scheme 4 and the lock; a relay program MAY refuse containers or locked media and says so. The pointer to Development rules 10 and 11 is gone.
- **Rule 32** (not written: plain text whatever the format, and a lacking text format makes nothing unchecked, is Text's, rules 3 and 4, and the frame §5 rule 4). FOUND, same: NEW "Rule 32. Not written: Text, rules 3 and 4; the frame, §5, rule 4." The new frame's §5 has no numbered rules (the fourth bullet of "Rules on every answer" is about two layers answering one act), so "the frame, §5, rule 4" dangles.

NEW adds a closing sentence, "No rule of this part is numbered 33 or higher", and an "answers of the frame, as this part gives them" paragraph at the end of §4 (compared below at U22 to U31).

### 1b. Unnumbered text of CURRENT

- **U1. Preamble (italic).** States the citation convention (a bare § is this part's; the frame's and other parts' are written out), that rules keep draft 12's numbers with unwritten numbers named where they fall, and that other parts cite "Envelopes, rule n". DROPPED, no decision named (NEW keeps the numbers and names the unwritten ones, but states no convention; NEW itself uses bare § for frame sections in §2 "Locked media", "(§3, The shape of an act; §9)").
- **U2. §1, what the part defines.** Lists: how an inside's key is made public or delivered privately; the chains of objects; media and the bake; what a relay does by rule; what a client does under an unimplemented specification; the field by which an act finds its text; and hands tasks 5 and 11 to cMIPs. FOUND in NEW §1, DIFFERENT: NEW lists making bytes into a bake and checking what it states, reaching recipients by key delivery in a sealed container, publishing the key containers are locked to, what a relay checks and never decides, and the one task 5. Chains of objects: THE FRAME'S (new frame §3, "Chains"). Task 11: DROPPED from Envelopes by decision named in the data file (anchoring is Agreements', the ledger, 17 December, 14:58, ""Anchoring" is the pointing"); the new frame §6 gives task 11 to Agreements.
- **U3. §1, what the part reads and by what it is checked.** Reads the frame for encoding, Identity for signers, keys, bindings, sequences, kept tips and routes, Text for canonical text; checked by its own, Text's and Identity's rules; needs no act of a layer above; finds its text as §3 says. FOUND in NEW §1, same: checked by this part, Text's, Identity's and the frame, "and by nothing else"; every act but the encryption key reaches a Text act. The reading list is not restated (the new frame §2, "The direction", holds the principle).
- **U4. §1, `for` on an Envelopes act.** May carry `for`; Envelopes reads nothing in it and answers shown, naming the agreement. THE FRAME'S: new frame §4, `for` ("The layer the act belongs to answers only shown ... naming the agreement"); NEW §3 conventions says the acts carry `for` "as the frame gives them".
- **U5. §2 opening: where bold words are defined.** THE FRAME'S: new frame §3, "Encoding and conventions", "Bold".
- **U6. The act's two parts** (outside, locked inside, signature). THE FRAME'S: new frame §3, "Act".
- **U7. Envelope.** CURRENT: the bytes of any act as they travel; the layer bears the name. FOUND, DIFFERENT: NEW "an act of this part, as the packet of bytes it is; a work's envelope is its bake" narrows it to this part's acts.
- **U8. Content key is the frame's; new per object is rule 9's.** THE FRAME'S: new frame §3, "The shape of an act" ("drawn new for every act, and for every object, as Envelopes says"), with NEW rule 9.
- **U9. Each part defining an object defines its chain's rules; this part defines what all chains share.** THE FRAME'S: new frame §3, "Chains" ("Which acts open a chain and which join one is each layer's part"). NEW §3 conventions: "this part defines no chain named in `objects`".
- **U10. Encryption key (definition).** CURRENT: a public key an identity publishes in a type 4 act so others can deliver content keys to it; changed with the signing key; its acts form their own chain. FOUND, DIFFERENT: NEW defines it as the act (type 4) publishing the key containers are locked to, in a numbered chain each replacing the one before. "Changed with the signing key" is reflected only as "Signed with the signing key"; the chain is now named by the payload's key 1.
- **U11. Bare key.** CURRENT: a key of the same scheme no identity publishes (a device's, an application's), supplied by whoever will open with it. FOUND, same: NEW "a key of the same form handed out by a recipient without its identity; a container sealed to a bare key names no recipient". Examples dropped.
- **U12. Key delivery (definition).** Says which key opens which act or media; private, in a sealed container to its recipient; public and addressed to no one, it makes what it names public. FOUND, same (NEW §2).
- **U13. Sealed container and capsule (definition).** A wrapper, not an act, carrying a private act and its key to recipients, locked to their encryption keys or a bare key, showing a relay its recipients and never its sender; a capsule is one recipient's part. FOUND, DIFFERENT in one point: NEW keeps all of it ("not an act: it has no act id, no signer and no signature"; address; capsule) and adds that it may carry a key delivery, but does not state that the sender is never shown (DROPPED, no decision named; the absence of a signer implies it).
- **U14. Going public.** Making a private act or media public by a public key delivery naming it. FOUND, same: NEW §2 key delivery and rule 11; no separate term.
- **U15. Work and work hash.** CURRENT: what a media object holds, as whole plaintext, wherever it travels and however locked or cut; the work hash is the `MOR/work` tagged hash over the complete plaintext; for a text work, over its canonical text. FOUND, DIFFERENT: NEW keeps the plaintext and the `MOR/work` hash, and adds that equal work hashes mean one work; the clause on a text work being hashed over its canonical text is not in NEW (DROPPED, no decision named), and NEW rule 5 says no rule of Text applies to a work. The code's `work_hash` comment (`core/src/hash.rs`) still says a text work is its canonical text.
- **U16. Media object.** Bytes stored locked under their own content key, described by a bake. FOUND, same: NEW "Locked media" and "Media" (and NEW adds that locked media is not part of the bake and no act carries it).
- **U17. Bake (definition).** CURRENT: type 0, locks and stores a media object and states only that its signer deposited those bytes; its signer is its uploader (frame §7); anyone may bake the same bytes, each bake being its uploader's. FOUND, DIFFERENT: NEW says the bake makes media into an act, names type and work hash, states locked hash and size, carries the nonce and, for public media, the key; its signer is the "baker". "Uploader" is not used; the statement that a bake asserts only the deposit of the bytes is not made. "Anyone may bake the same bytes" survives as rule 15 (two bakes of one work, no fork) and rule 24 (a later bake is another bake).
- **U18. Bare bake.** A bake paid for itself, named by the payment and not through an agreement (Money, rule 2). DROPPED, no decision named.
- **U19. Media type.** The cMIP a bake names in field 0, answering task 5, a cMIP of Development kind 0 whose field 2 declares task 5; the code that plays the bytes is a Module under it. FOUND, same: NEW §2 and §5 ("A media type MAY name the Modules it leans on, the code that plays a kind of media among them"). The Development kind-0/field-2 detail is not restated.
- **U20. Relays (definition paragraph).** Relay, uploader and verbs are the frame's; home and routes Identity's; keeper a relay in an Agreements role; a relay named by its operator, no identifier of its own. THE FRAME'S: new frame §7, "The three verbs" and §9, "The identifier of a relay"; NEW §2 adds "Storage and delivery policy" and that a home is a relay in a role.
- **U21. The answers: the frame's words and no other.** THE FRAME'S: new frame §5 ("The list is closed").
- **U22. Invalid (CURRENT's list).** Locked bytes or inside commitment mismatch; a non-canonical text field; a public act whose key does not open; a private Identity act or encryption key (save a private link); an everyday act without `prev` or with two entries; an encryption key with version 0, version 1 with field 1, or a later version without it; an X-Wing key of the wrong length. FOUND (NEW §4 closing paragraph and the new frame §5), DIFFERENT: NEW's list is "own bytes fail a check of this part", a non-canonical hint, an encryption key whose version departs from its format; the frame §5 holds the opening, `prev` and text items. Two items change answer: a private encryption key (now held in part, see rule 8) and a wrong-length X-Wing key (now outside the format, see §2 below).
- **U23. Invalid wins over what cannot be read.** Where an applicable rule shows invalid, that is the answer whatever else is unreadable; an act of an unimplemented specification with a non-canonical text field is invalid, not unchecked. FOUND, same: NEW rule 30 ("it runs the checks it can run from the bytes first, and an act those checks find invalid is invalid, whatever it names"); new frame §3 "Opening" and "Text in an act".
- **U24. Not an act.** THE FRAME'S: new frame §5, "not an act"; §3 "Keys", "Encoding".
- **U25. Not an Envelopes act.** Bytes claiming one of this part's types outside its formats: an undefined type (2, 3 and 5 among them), a payload not in §3's form, a bake with field 7 or 8; and the same test for every layer and cMIP, said with its name. FOUND, same: NEW §3 conventions (types 2, 3 and 5 not defined, "not an Envelopes act"), each format's "No other key is written", bake keys 7 and 8 never reused; the general test is the new frame's (§3 "Closed formats"; §5).
- **U26. Unchecked (CURRENT's list).** An unimplemented specification (rule 30); an unimplemented scheme (rule 4; Identity, rule 9); a private act's missing key; the act or media a key delivery names, so whether its key opens cannot be told; the line a position or summary is checked against; and an act naming as its specification an act that is no specification, unchecked to every verifier. FOUND, DIFFERENT: NEW lists a private act not opened, a bake's media not held or held without its key, the act or media a key delivery names not held, a media type the verifier lacks, a failed container for the inner act. The unimplemented-scheme item is gone (see rule 4); the sequence-line item is THE FRAME'S (new frame §3, "Sequences"); the no-specification item is DROPPED, no decision named (see rule 30 (d)).
- **U27. Valid.** In shape and format and passing this part's, Text's and Identity's rules. THE FRAME'S: new frame §5, valid.
- **U28. Not valid.** CURRENT: only an act whose route reaches no text. FOUND, DIFFERENT: NEW adds a key delivery whose key does not open what it names (rule 11), an encryption key left out or disowned (rule 15), and whatever Identity rules 7 and 34 make not valid.
- **U29. Fork.** Two acts naming one predecessor in one chain; and, for the encryption-key chain, two acts naming one predecessor, resolved as Identity's routes fork. FOUND, same: NEW answers paragraph and rule 15 (NEW adds "or two of version 1").
- **U30. Shown.** Of an act carrying `for`, naming the agreement. THE FRAME'S: new frame §4, `for`, and §5, shown. NEW's answers paragraph does not list shown.
- **U31. As shown.** Every answer on which act of a chain is latest or whether anything came after. FOUND, same: NEW "every answer of which encryption key counts, and every answer that rests on what the verifier holds of media and of containers"; new frame §5, as shown.
- **U32. What a client shows for rules 22 and 11 is no verifier's answer.** CURRENT: a size mismatch and a key delivery whose key does not open are the client's showing only; the act's answer is unchanged. FOUND, DIFFERENT: NEW makes both verifier matters: rule 21/22 (verifier shows sizes; bytes are not the media) and rule 11 (key delivery not valid).
- **U33. §3 opening.** Encoding and conventions are the frame's; this part's tags are `MOR/work` and `MOR/sealed/wrap`; every hash is SHA-256; acts name their specification, written `ENVELOPES`, computed from the chapter's text, value waiting for the freeze. FOUND, same: NEW §3 "Tags and hashes" and §6 fingerprint; the placeholder name `ENVELOPES` is not used.
- **U34. The act's shape is the frame's.** THE FRAME'S: new frame §3, "The shape of an act".
- **U35. `objects` entries: two with one chain are a merge, two with different chains touch two objects.** THE FRAME'S: new frame §3, "Chains" (several entries naming one chain merge branches; an act MAY belong to several chains).
- **U36. Types table.** Bake 0, public, media may be locked; key delivery 1, private in a container or public to no one; encryption key 4, public (rule 8). FOUND, DIFFERENT: NEW §3 conventions lists the three types; key delivery's two ways and the encryption key's publicness are kept; that a **bake is a public act** is not stated anywhere in NEW (DROPPED, no decision named). NEW speaks only of "public media" (key 5 present).
- **U37. Types 2, 3 and 5 not defined, never reused.** FOUND, same (NEW §3 conventions).
- **U38. Kind line on a list: `Envelopes, ` and the type's name (frame §7, C3).** FOUND, same: NEW §3 conventions, with the names `Bake`, `Key delivery`, `Encryption key`.
- **U39. Bake prose: an everyday act and a public act.** FOUND, DIFFERENT: everyday act kept ("Signed with the signing key; adds to the signer's sequence"); public act dropped (as U36).
- **U40. Bake prose: media locked with its own key as an inside is, XChaCha20-Poly1305, nonce in the payload, no associated data.** FOUND, same: NEW §2 "Locked media" and §6 "The lock for media".
- **U41. Bake prose: field 3 is the size once unlocked; a relay measures the locked bytes it stores for itself.** FOUND, same for the size (NEW "the size of the work"); the clause on the relay measuring locked bytes itself is DROPPED, no decision named.
- **U42. Bake prose: public media's key in field 5; for other media the bake is public and the key absent, delivered by a key delivery with field 2.** FOUND, same (NEW §2 "Locked media", type 1 key 2, rule 11), save that "the bake is public" is gone (U36).
- **U43. Bake prose: a bake carries no price and names nobody it is made for; an upload only stores.** DROPPED, no decision named (NEW's closed format excludes a price field, but the statement is gone).
- **U44. The scheme paragraph.** An encryption key or bare key is `[scheme, key]` in Identity's key form and number space; number 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as in the named IETF draft, revision 11, with 1216/1120/32-byte key, ciphertext and secret; 1 to 3 are signature schemes, never encryption keys; a scheme may be named by a key-exchange specification's fingerprint, of which Development gives no kind, and a verifier not implementing it cannot seal to that key; the version is fixed by the SHA-256 of revision 11, `XWING`, at the freeze; no other sealing scheme is specified. FOUND, DIFFERENT in detail: NEW §3 "enc-key", rule 4 and §6 keep scheme 4, the lengths, revision 11, `XWING` at the freeze, 1 to 3 never encryption keys, a hash naming a specification (now also defining the key's length; a key under an unimplemented scheme "is used for nothing"), and that scheme 4 sits in Identity's number space after scheme 3. Not in NEW: the draft's identifier (draft-connolly-cfrg-xwing-kem-11) and the ML-KEM-768/FIPS 203/X25519 description (DROPPED, no decision named), and "Development gives no kind" (the current Development chapter still says it).
- **U45. Encryption key prose: an everyday act of its identity and public; its version counts new acts, nothing is updated.** FOUND, same (NEW type 4; the new frame §1 "Nothing in MOR is updated").
- **U46. A key delivery is an everyday act of whoever holds the key it delivers.** FOUND, DIFFERENT: everyday act kept; "whoever holds the key" is not stated (NEW §2 says "the act by which an identity states the content key"). DROPPED, no decision named (see U60).
- **U47. Sealed step 1, Recipients.** `to` lists identity hashes, one capsule each in order; a bare-key container has empty `to` and exactly one capsule; a bare key is never combined. FOUND, same (NEW §3 forms and "Sealing").
- **U48. Sealed step 2, Locking.** A fresh 32-byte container key locks the contents; per recipient, X-Wing encapsulation with fresh randomness to the counting encryption key or bare key; `ct`; `wrapped` under the `MOR/sealed/wrap` hash of the secret with a zero nonce. FOUND, DIFFERENT in status only: NEW "Sealing" gives the same procedure marked *client conformance*, "No verifier can check how a container was made; what it checks is whether it opens (rule 12)".
- **U49. Sealed step 3, No signature.** No key and no signature, nothing on the outside signed, nothing in the core relies on it; the one tag is `MOR/sealed/wrap`, nothing under `MOR/sealed`; a relay's own name for a container is the relay's business. FOUND, same: NEW §2 sealed container ("not an act ... no signature, and the core gives it no name") and rule 12 (a relay MAY name one by its bytes' hash). "Nothing hashed under `MOR/sealed`" is not restated (NEW defines only the two tags).
- **U50. Sealed step 4, Opening.** Decapsulate, unwrap, open the contents, open the inner act with the key given (or its own if public), checked like any act; a key given for a public act fails. FOUND, same: NEW "Opening a container" (in more steps, adding the inner act's signature and sequence place).
- **U51. Sealed step 5, Addressing.** An inner act sent to an identity names it in its own `to`; one sent to a bare key names no one. FOUND, same: NEW "Opening a container", last step; rule 11's client conformance.
- **U52. Header: every act but the encryption key carries lines; the encryption key, of Identity's kind, finds no text and carries none.** FOUND, same: NEW type 4 "it carries no header lines", "Header lines of Envelopes" last paragraph. The characterisation "of Identity's kind" is not kept.
- **U53. Header table V1 to V5.** FOUND, same: NEW's table carries the same five lines, names, fields, kinds, carriage and forms.
- **U54. The route to a text.** A bake reaches its text directly by field 9; a key delivery through the act its field 0 names and that act's route, and where that act is a Text act it is the text reached; a bake whose field 9 names a held act that is not a Text act reaches none; no text reached is not valid; a route through an act not held or not openable is unchecked. FOUND, DIFFERENT: NEW §3 conventions and type 0 give the bake's key 9 (now optional, absence is not valid) and the key delivery's route "through the act it names at key 0, by that act's own route". Not in NEW: that a key delivery naming a Text act reaches that Text act (a Text act has no route of its own, so NEW leaves the key delivery of a private Text act without a stated route); the held-non-Text-act case and unchecked case are THE FRAME'S (new frame §4, `text`). NEW §6 flags a related gap: a key delivery naming an Identity act reaches no text (open: the lead).
- **U55. Line C5.** No Envelopes act stands on an act by a field of its own; `objects` entries as the chain's part says; a key delivery's field 0 is its route; `refs` never enter. FOUND, same: NEW "This part lists no stand-on field for the chain line"; the new frame §7 excludes `prev` and `refs`.
- **U56. No line for**: a bake's locked hash and hints, a key delivery's key, an encryption key's fields. FOUND, same: NEW adds the nonce and content key (also in the new frame §7's no-line list).
- **U57. §4.1 every act names its specification and type; every tag begins `MOR/`.** THE FRAME'S: new frame §3, "Fingerprint" and "Type".
- **U58. §4.3 opening.** A private act carries no key outside; its key reaches each recipient in a container, with the act or in a key delivery for an act fetched elsewhere; a relay carries a container as opaque bytes and sees only its recipients (none for a bare key) and its size. FOUND, same: NEW rule 11 and its stated cost; "its size" not restated.
- **U59. §4.3, the encryption key paragraph.** Its own chain, each act naming the previous and carrying version plus one, as the routes acts; the counting one read as Identity reads routes; two valid acts naming one predecessor, or two of version 1, are a fork, resolved as a routes fork; a fork behind a kept act is settled by the later rotation. FOUND, same: NEW rule 15 (adds: client uses the last act before the fork and warns the owner; a left-out or disowned act never counts; names "counting encryption key").
- **U60. §4.3, the key delivery paragraph.** Names act or bake and the key; private, addressed to its recipient and locked to their counting encryption key; to a bare key, no `to`; public to no one makes public; anyone holding a key may deliver it. FOUND, DIFFERENT: all kept in NEW §2 and rule 11 except "anyone holding a key may deliver it" (DROPPED, no decision named).
- **U61. §4.3, the sealed container paragraph.** Nothing outside signed or relied on; who wrote, to whom and what are proven inside by the signed inner act; the outside gives the recipients as its address, no name; what a handler can do to the outside, dropping a recipient with its capsule, amounts only to withholding the container from that recipient. FOUND, DIFFERENT: NEW keeps the address, no name, no signature, and checks the inner act's signature on opening; the point that dropping a recipient is no more than withholding is not in NEW (DROPPED, no decision named).
- **U62. Commentary after rule 11.** A recipient cannot be added to a container nor a capsule moved; to give the act to one more recipient, deliver its key by a key delivery or a new container. DROPPED, no decision named.
- **U63. Stated cost after rule 11.** A recipient may show what it got to anyone; a private inner act stays locked unless its key is shown; a delivered key can be delivered on or made public by whoever holds it; nothing in the bytes stops it. DROPPED, no decision named (NEW's stated cost on rule 11 is a different one: the address is readable).
- **U64. Going public later.** The signer, or anyone holding the key, publishes a public key delivery to no one; one act turns a private act or locked media public, with no copy and no new fingerprint. FOUND, same in substance (NEW rule 11; type 1 last paragraph); "anyone holding the key", "no copy" and "no new fingerprint" are not restated.
- **U65. §4.6: an act naming a bake (or any act) in `refs` is never a bake of its own; where a payment lands is Money's (rule 2).** DROPPED, no decision named.
- **U66. §4.7, first paragraph.** Nothing forces propagation; delivery is the signer's interest (Identity, rule 12); clients SHOULD deliver an act concerning a counterparty to its inbox route where declared. FOUND, same: NEW rule 29 (stated cost and client conformance).
- **U67. §4.7, second paragraph.** Whether a relay accepts deliveries, from whom, price, duration, and whether it passes acts on, is the relays'; spam control, metadata privacy and gossip are cMIPs'; the first hop is Identity's; how a client finds key deliveries and containers addressed to it is transport's; how a relay program states itself is Development's. FOUND, DIFFERENT: NEW rules 26 and 29 and §6 ("How a client finds what is addressed to it is transport's"); first hop THE FRAME'S (new frame §7 last bullet); the sentence giving spam control, metadata privacy and gossip to cMIPs is DROPPED, no decision named.
- **U68. §4.7 commentary.** Content is found per identity and per route, at the outbox routes an identity declares per scope; the core merges nothing; whatever gathers for a reader is a relay's service or a cMIP's, which can omit acts but never fake them. DROPPED, no decision named (the new frame §7 allows a relay to do more as a service; Identity defines outbox routes).
- **U69. §4.8 opening.** A bake takes no side: it asserts only that its uploader deposited the bytes, and makes no claim to the work; binding a work to anyone and selling it are Agreements'; after unlocking, a reader checks the plaintext against the work hash. DROPPED, no decision named, for the takes-no-side and no-claim-to-the-work statements and the pointer to Agreements; the reader's check is FOUND in rule 21. Note NEW §6 "The baker's rights" (an open item, the ledger placing a chain of baker's rights in this part) sits uneasily with CURRENT's point that a bake makes no claim to the work.
- **U70. Parts, streams and live media.** Segmentation, chunk fingerprints, streaming and live media are the media type's; the bake's fields then describe the whole or a manifest of parts; a live stream has no work hash until it ends; access to it is sold under an agreement, never by a bake. DROPPED, no decision named.
- **U71. §4.12 stated cost, theft of the signing key.** A thief can publish a new encryption key and receive every private delivery until the owner rotates; the rotation leaves the thief's act not valid (Identity, rule 34); what was delivered into that window is the business of the layer whose act it served (Agreements, rule 5.12.10). FOUND in NEW rule 15's stated cost, DIFFERENT: NEW says the sender seals again to the key that then counts, and drops the pointer to the serving layer and Agreements 5.12.10.
- **U72. §5 opening.** Tasks 5 and 11; task 5 through the bake's field 0; task 11 through the anchoring an act of a layer above names (Agreements' Terms), its Module naming in field 5 the anchoring cMIP. FOUND for task 5 (NEW §5). Task 11: DROPPED from Envelopes with decision (data file, the ledger, 17 December, 14:58); the new frame §6 holds it as Agreements'.
- **U73. §5 table, task 5 row.** Question: what do these bytes show or play; accepts the unlocked media object (bytes or a manifest of parts) and its bake; produces its interpretation, the cMIP defining segmentation, chunk fingerprints, streaming and live media. FOUND in NEW §5, DIFFERENT: question "how is this media read and shown"; accepts the work once it has passed rule 21 and the bake's fields and nothing else (no other bake or act); produces what a client shows, in the cMIP's own words; the socket is required, never empty; unimplemented gives unchecked for the reading only; counts only if adopted. The manifest of parts and the segmentation/streaming clause are gone (see U70).
- **U74. §5 table, task 11 row** (anchoring: did this act exist by this point). DROPPED with decision: data file, anchoring is Agreements' (the ledger, 17 December, 14:58); code `core/src/envelopes/anchoring.rs` stays until moved.
- **U75. §5, the anchoring paragraph** (the anchoring cMIP, Modules under it, comparison of anchorings, anyone may anchor any act on any number of Modules, a point is the Module's, a client relying on one carries its cMIP). DROPPED with decision, as U74.
- **U76. §6, the specification an Envelopes act names.** FOUND, same: NEW §6 "This part's fingerprint is fixed at the freeze".
- **U77. §6, `XWING`.** FOUND, same: NEW §6 "The key-exchange scheme".
- **U78. §6, the running-summary vectors.** FOUND, same, broadened: NEW §6 conformance vectors also pin the lock, the container and its opening, and the first failing check of an act.
- **U79. §6, the bake's field 9, `text`: its number is the scribe's.** FOUND, DIFFERENT: NEW fixes it at 9 and states that "the core library on main has no such field, and refuses a bake that carries it (open: the lead)".
- **U80. §6, how a client finds what is addressed to it, and how a home or relay is queried, is transport's; the core fixes only what a client checks of what it finds (act, container, key delivery in their formats).** FOUND, same: NEW §6 (the last clause not restated).
- **U81. §6, length bounds: none beyond the formats and the depth; homes and relays set theirs.** FOUND, same: NEW §6 "Bounds" (names work size, locked media length, number of recipients).

## 2. Formats field by field

Columns: CURRENT (in my words), what the code enforces, NEW, and the verdict between CURRENT and NEW. Code deviations from both are noted in the code column.

### 2a. Types

| item | CURRENT | code | NEW | verdict |
| --- | --- | --- | --- | --- |
| defined types | 0, 1, 4 | 0, 1, 4 and also 5 (`VOW`, `check_act` decodes it via `vow.rs`) | 0, 1, 4 | SAME (code accepts type 5, which both texts leave undefined; vow dropped by decision) |
| types 2, 3 | undefined, never reused, outside the format | rejected as a shape error | not defined, never reused, "not an Envelopes act" | SAME |
| type 5 | undefined, never reused | accepted (vow) | not defined, never reused | SAME (code differs) |

### 2b. Bake (type 0)

| key / item | CURRENT | code (`check_act`) | NEW | verdict |
| --- | --- | --- | --- | --- |
| 0 media type | required hash, the task 5 cMIP | required, 32-byte bstr | required hash, socket of task 5 | SAME |
| 1 work | required hash, work hash | required 32 bytes | required hash, work hash | SAME |
| 2 locked hash | required, SHA-256 of the media as stored | required 32 bytes | required, plain SHA-256 untagged of locked media | SAME |
| 3 size | required uint, size once unlocked | required uint (0 allowed) | required uint, size of the work, MAY be 0 | SAME |
| 4 nonce | required, 24 bytes | required, exactly 24 bytes | required `bstr .size 24` | SAME |
| 5 content key | optional 32 bytes, for public media | optional, 32 bytes | optional 32 bytes; present means public media | SAME |
| 6 where | optional non-empty list of text hints, never checked | optional, non-empty, all text strings (canonicality checked for every string at inside decode, `text::check_value`) | optional `[+ tstr]`, hints, canonical (rule 5) | SAME |
| 7, 8 | not written, never reused; a bake carrying either is outside its format | rejected (not in the allowed keys) | not written, never reused; "No other key is written" | SAME |
| 9 text | **required** hash (no optional mark in CURRENT's CDDL), the Text act; its number the scribe's | **rejected**: the allowed keys are 0 to 6 only | **optional** `? hash`; absent, the bake reaches no Text act and is not valid | DIFFERENT: required to optional; missing key 9 moves from outside the format to not valid; the code refuses any key 9, so no bake can reach a text (NEW §6 says so) |
| required set | 0, 1, 2, 3, 4, 9 | 0 to 4 | 0 to 4 | DIFFERENT (follows key 9) |
| closed map | yes | yes (unknown keys refused) | yes | SAME |
| public act | the bake is always a public act | not checked | not stated | DIFFERENT: NEW drops it; neither NEW nor the code makes a private bake anything |
| everyday act | yes | through Identity's generic everyday checks | yes, signed with signing key, in a sequence | SAME |
| media lock | XChaCha20-Poly1305, own key, payload nonce, no AD | `lock.rs`: XChaCha20-Poly1305, empty AD, ciphertext plus 16-byte tag | same, the core's one lock | SAME |
| media check | client checks plaintext against work hash | `hash::work_hash` exists; no routine checks media against a bake (no locked-hash, size or work check) | verifier's four-step check (rule 21) | DIFFERENT: actor and steps; NEW states a check the code does not perform |

### 2c. Key delivery (type 1)

| key / item | CURRENT | code (`KeyDelivery::decode`) | NEW | verdict |
| --- | --- | --- | --- | --- |
| 0 act | required hash: the act, or with 2 the bake | required 32 bytes | required hash, act or bake | SAME |
| 1 key | required 32 bytes | required 32 bytes | required `bstr .size 32` | SAME |
| 2 media | optional, only `true` | only `true`, anything else a shape error | optional, only `true`, absent otherwise | SAME |
| closed map / required | closed; 0 and 1 required | keys {0, 1, 2}; 0 and 1 required | same | SAME |
| public or private | either | no constraint | either | SAME |
| addressing | a private one is addressed to the recipient whose key its container is locked to; to a bare key, no `to` (a rule) | checked on opening a container (`open`): identity in inner `to`, or no `to` for a bare key | opening step plus client conformance on sealing | SAME (bytes); the sealing side is now client conformance |
| key opens what it names | the act is valid by shape; the key is used only if it opens; client shows otherwise | helper `KeyDelivery::opens` exists; no answer attached | verifier checks where held; not opening is not valid; unheld is unchecked | DIFFERENT: answer word (valid, ignored to not valid); NEW states a verdict the code does not give |
| who may sign | whoever holds the key | any signer | "an identity" (not restricted, not stated) | DIFFERENT: "anyone holding a key may deliver it" not stated |
| header | V5 | n/a | V5 | SAME |

### 2d. Encryption key (type 4)

| key / item | CURRENT | code (`EncryptionKey::decode`, `version_of`, `latest`) | NEW | verdict |
| --- | --- | --- | --- | --- |
| 0 version | required uint; version 0 invalid | required uint; 0 refused (shape error) | required uint; version 0 invalid | SAME |
| 1 previous | optional hash; absent only at version 1 | absent iff version 1, else shape error | same | SAME |
| version rule | v1 with key 1, or later without, invalid | shape error | invalid | SAME |
| 2 key | required `enc-key` | required, via `EncKey::from_value` | required `enc-key` | SAME |
| closed map / required | closed; 0 and 2 required | keys {0, 1, 2} | same | SAME |
| public | must be public; a private one is invalid | a private one is refused as a format failure in `chain.rs` | public; a private one is held in part and counts for no container | DIFFERENT (answer word; code matches CURRENT) |
| header | carries none; reaches no text | n/a | carries none; reaches no Text act | SAME |
| everyday act | yes, of the identity it is for | via Identity | yes | SAME |
| which counts / fork | as routes: chain from v1, latest unforked; fork from a shared predecessor or two v1 | `latest()`: follows from v1 by previous and version plus one; on two candidates returns the last before the fork with `contested` | same, plus client uses last before fork and warns; left-out acts never count | SAME |
| type reused for routes | n/a | the same `Version`/`latest` code serves Identity's routes | n/a | SAME |

### 2e. The `enc-key` form

| item | CURRENT | code (`EncKey::from_value`) | NEW | verdict |
| --- | --- | --- | --- | --- |
| shape | `[scheme, key]`, Identity's key form and number space | 2-item array | `[ scheme: 4 / hash, key: bstr ]` | SAME |
| scheme 4 | X-Wing | `Uint(4)` maps to `XWING` | `XWING` | SAME |
| scheme 1, 2, 3 | signature schemes, never encryption keys | any uint other than 4 is a shape error | excluded by the CDDL; rule 4 says none is an encryption key | SAME |
| scheme as hash | fingerprint of a key-exchange specification; a verifier not implementing it cannot seal to it | 32-byte bstr accepted; `seal` refuses it (`UnknownScheme`) | names a specification defining scheme and length; used for nothing by a client lacking it; a capsule to it does not open | SAME |
| X-Wing key length | 1216 bytes; another length makes the act **invalid** | 1216 enforced, shape error | 1216; another length "puts the bytes outside the format" (**not an Envelopes act**) | DIFFERENT: answer word |
| key length under a hash scheme | not stated | any length | the specification's | SAME |
| human form | `mkey` (frame) | n/a | "the form of an encryption key in the human form `mkey`" | SAME |

### 2f. Sealed container

| item | CURRENT | code (`Sealed`, `parts`, `seal`) | NEW | verdict |
| --- | --- | --- | --- | --- |
| shape | `[to, locked-act]`, no key, no signature | 2-item array, checked | same | SAME |
| `to` | `[* hash]`, recipients' identities in order | array of 32-byte hashes, may be empty | `[* hash]`, its address, in order, empty for a bare key | SAME |
| `locked-act` | bstr: the encoded `[capsules, nonce, locked]`, not itself locked | bstr, decoded in `parts` as a 3-item array | same | SAME |
| capsules | `[+ capsule]`, one per `to` entry in order; one for a bare key | count must equal `max(len(to), 1)` | same | SAME |
| bare key exclusivity | a bare key never combined with other recipients | `seal` refuses a bare key with others | "never to both" | SAME |
| nonce | 24 bytes | exactly 24 | `bstr .size 24` | SAME |
| locked | contents locked by the container key and nonce, XChaCha20-Poly1305, no AD | `lock::lock` | same | SAME |
| container key | fresh 32 bytes | `SealRandom.container_key`, caller's randomness | drawn by the client (rule 9 also requires it new) | SAME |
| how a container is made | a format rule (step 2) | `seal` | *client conformance*; no verifier can check it | DIFFERENT: status (rule to client conformance) |
| duplicate identities in `to` | not stated | `open` takes the first matching position | not stated | SAME (both silent; code picks first) |
| name of a container | none in the core; nothing under `MOR/sealed`; a relay's name is its business | no `MOR/sealed` tag; comment points to the transport cMIP's tag | no name; a relay MAY name one by its bytes' hash | SAME |

### 2g. Capsule

| item | CURRENT | code | NEW | verdict |
| --- | --- | --- | --- | --- |
| `ct` | 1120 bytes, the X-Wing ciphertext | `CIPHERTEXT_LEN` 1120, checked | `bstr .size 1120` | SAME |
| `wrapped` | 48 bytes, the container key locked | 48 checked | `bstr .size 48` | SAME |
| wrap key | `MOR/sealed/wrap` tagged hash of the shared secret | `wrap_key` = `tagged_hash(WRAP, ss)` | same, named "wrap key" | SAME |
| wrap nonce | 24 zero bytes | `ZERO_NONCE` | 24 zero bytes | SAME |
| randomness | fresh per encapsulation | one 64-byte `eseed` per recipient, caller-supplied | fresh (sealing; rule 9) | SAME |
| unwrapped key length | implied 32 | must be exactly 32, else shape error | implied | SAME (code enforces; neither text states it) |

### 2h. Contents

| item | CURRENT | code (`Contents`) | NEW | verdict |
| --- | --- | --- | --- | --- |
| shape | `[act, ? key]` | 1 or 2 items | same | SAME |
| `act` | the inner act, encoded whole | bstr, then `Act::decode` | same | SAME |
| `key` | 32 bytes, present if the inner act is private | optional 32 bytes | present where private, absent where public | SAME |
| key for a public act | fails the opening | refused after the act opens (`open`) | "a key carried for a public act being a failure" | SAME |
| missing key for a private act | fails (act cannot open) | `Act::open` fails with no key | fails (inner act does not open) | SAME |

### 2i. Hash tags, hashes and X-Wing

| item | CURRENT | code | NEW | verdict |
| --- | --- | --- | --- | --- |
| `MOR/work` | over the complete plaintext (a text work over its canonical text) | `tag::WORK`, `work_hash` | over the work | SAME (text-work clause dropped, see U15) |
| `MOR/sealed/wrap` | over the shared secret | `tag::WRAP` | over the shared secret a capsule yields | SAME |
| nothing under `MOR/sealed` | stated | no such tag | not stated (only two tags defined) | SAME |
| `MOR/transport/pickup` | not in CURRENT | `EncKey::pickup_tag` (relay transport cMIP) | not in NEW | SAME (code only; it is the transport cMIP's, which belongs outside the core) |
| locked media hash | SHA-256 of the media as stored | not computed by the library | plain SHA-256, untagged | SAME |
| X-Wing public key | 1216 | `PUBLIC_LEN` 1216 | 1216 (§3; §6) | SAME |
| X-Wing ciphertext | 1120 | `CIPHERTEXT_LEN` 1120 | 1120 | SAME |
| X-Wing shared secret | 32 | `[u8; 32]` | 32 | SAME |
| revision and `XWING` | revision 11; SHA-256 of its text, at the freeze | constant `XWING` is only the scheme number | revision 11; `XWING` at the freeze | SAME |
| what X-Wing is | the named IETF draft, ML-KEM-768 (FIPS 203) with X25519 | `xwing.rs` | "the X-Wing draft's revision 11" only | DIFFERENT: draft identifier and composition dropped |

### 2j. NEW states, code does not enforce; code enforces, NEW does not state

- NEW states, code does not enforce: bake key 9 (`text`) at all (code refuses it); a bake without key 9 is not valid; rule 21's media checks (locked hash, key, size, work hash); rule 11's verdict that a key delivery whose key does not open is not valid; rule 22's showing of sizes; a private encryption key being held in part rather than refused; type 5 undefined.
- Code enforces, NEW does not state: the unwrapped container key is exactly 32 bytes; with duplicate identities in `to` the first position is used; a private encryption key is refused (CURRENT's answer); type 5 (vow) is accepted; the transport pickup tag; `check_act` refuses bakes with any key above 6.

## 3. Citations from other chapters

### 3a. In the current MIR (`docs/mir/MIR.md`, hits outside lines 1057 to 1339)

| line | chapter | cites | relies on | NEW provides |
| --- | --- | --- | --- | --- |
| 46 | frame | rule 6 | a hint is never used for validity | LANDS: rule 6 |
| 93 | frame | §3 | `mkey` covers an encryption key's `enc-key` | LANDS: §3 conventions, `enc-key` (names `mkey`) |
| 95 | frame | §3 | `mwork` is the work hash | LANDS: §2, Work hash (now in §2, not §3) |
| 109 | frame | rule 9 | a new content key per object | LANDS: rule 9 |
| 138 | frame | rule 6 | the inside's hint is never load-bearing | LANDS: rule 6 |
| 159 | frame | rule 27 | what a relay does with two copies of one act id | LANDS: rule 27 (now MAY keep either or both) |
| 172 | frame | §6 | the running-summary vectors are with Envelopes' vectors | LANDS: §6, conformance vectors |
| 176 | frame | rule 5 | a non-canonical text makes the act invalid | LANDS: rule 5 |
| 176 | frame | rule 4 | an unimplemented signature scheme gives unchecked | DOES NOT LAND: NEW rule 4 gives no such answer (the new frame makes both founding schemes mandatory) |
| 176 | frame | §2, "Invalid" | invalid wins over what the verifier cannot read | LANDS: rule 30 (byte checks first) and the answers paragraph at the end of §4; NEW §2 has no answers |
| 209 | frame | type 4 | an encryption key needs no text | LANDS: §3 conventions; type 4 |
| 209 | frame | rule 8 | an encryption key is an act "of Identity's kind" | DOES NOT LAND: NEW rule 8 no longer characterises it so |
| 209 | frame | §3 | Envelopes' field by which its acts reach a text | LANDS: bake key 9; key delivery key 0 |
| 274 | frame | §5 | task 11 asked through the anchoring an act names | LANDS IN THE FRAME: new frame §6 (task 11, Agreements' `anchoring` socket) |
| 276 | frame | §5 | anchoring is Envelopes' task 11; how an anchoring is named and what its Module accepts | LANDS IN THE FRAME: new frame §6 gives task 11 to Agreements; how an anchoring is named is not in NEW or the new frame (Agreements' to write) |
| 325 | frame | rule 26 | homes and keepers are relays in roles | LANDS IN THE FRAME: new frame §7 |
| 332 | frame | rule 26 | a relay's identifier is its operator's identity | LANDS: rule 26 (also new frame §9) |
| 334 | frame | §6 | the summary vectors | LANDS: §6 |
| 451 | Identity | rule 15 | a fork of a chain as Envelopes reads it | LANDS: rule 15, "Chains in `objects`" |
| 589 | Identity | §4.3 | a private link's keys go in sealed containers | LANDS: rule 11 (NEW has no §4.3) |
| 695 | Identity (rule 12) | §4.7 | delivery is the signer's interest | LANDS: rule 29 stated cost (which cites back to Identity rule 12) |
| 697 | Identity (rule 13) | §4.12 | the thief and the encryption key | LANDS: rule 15 stated cost |
| 705 | Identity (rule 17) | §4.3 | what a private act is | LANDS: rule 11 (the definition itself is the new frame's §3) |
| 1342 | Money preamble | "Envelopes, rule n" | citation convention | LANDS: NEW keeps the numbers |
| 1352 | Money | rule 15 | forks | LANDS: rule 15 |
| 1352 | Money | §4.2, §4.3 | private acts | LANDS: rules 8 to 12 (sections renamed) |
| 1352 | Money | §2 | the bake | LANDS: §2, Bake |
| 1398 | Money | §4.2, §4.3 | invoices private, visible to whom the signer gives them | LANDS: rules 8 to 12 |
| 1557 | Money (rule 12) | rule 11 | a receipt's signer may seal it | LANDS: rule 11 |
| 1590 | Money | §4.7 | send a message to the inbox route | LANDS: rule 29 client conformance (inbox route a hint) |
| 1618 | Agreements preamble | "Envelopes, rule n" | citation convention | LANDS |
| 1628 | Agreements | rule 15 | forks | LANDS: rule 15 |
| 1628 | Agreements | rule 26 | relays and the three verbs | LANDS: rule 26 (verbs in the new frame §7) |
| 1628 | Agreements | §3 and §4.5 | the bake **and its chain**, which Terms may name | DOES NOT LAND for the chain: NEW defines no chain of a bake ("this part defines no chain named in `objects`"); the bake LANDS in §3; §6 "baker's rights" is open |
| 1628 | Agreements | task 11 | the anchoring task is Envelopes' | LANDS IN THE FRAME: new frame §6 |
| 1632 | Agreements | §2 | the bake and the relay are Envelopes' | LANDS: §2 Bake; relay in the new frame §7 |
| 1679 | Agreements | rule 6 | MAY carry refs and a hint | LANDS: rule 6 |
| 1686 | Agreements | rule 26 | a keeper's identifier is its operator's identity | LANDS: rule 26 |
| 1686 | Agreements | §5; task 11; §6 | an anchoring's 32 bytes name its Module and parameters | DOES NOT LAND: moved out of Envelopes by the anchoring decision; not written in NEW or the new frame |
| 1739 | Agreements | rule 5 | every text string canonical | LANDS: rule 5 (and new frame §3) |
| 1754 | Agreements | §4.8 | Terms' `bake` field is a knot to the bake | LANDS: rule 16 and the new frame §3 Order (NEW has no §4.8) |
| 1755 | Agreements | §4.5 | `bake_at`: a knot to the bake's chain; what follows from it is Envelopes' | DOES NOT LAND: no bake chain in NEW |
| 1999 | Agreements | §5 | how key 9's 32 bytes name an anchoring | DOES NOT LAND (as line 1686) |
| 2006 | Development preamble | "Envelopes, rule n" | citation convention | LANDS |
| 2012 | Development | §3 | the bake carries a rule's binary | LANDS: §3, Bake |
| 2012 | Development | rule 30 | what a client does under a specification it lacks | LANDS: rule 30 |
| 2016 | Development | §2, §3 | media type and bake are Envelopes' | LANDS: §2, §3 |
| 2024 | Development | rule 30 | an act naming a non-specification is unchecked to every verifier | DOES NOT LAND: NEW rule 30 drops this clause |
| 2025 | Development | rules 26, 29 | what a running relay keeps, for whom, price, how long is its operator's | LANDS: rules 26 and 29 (price not named) |
| 2109 | Development | §3 | a bake names its media type in field 0 | LANDS: type 0, key 0 |
| 2109 | Development | §5 | the socket of task 5 | LANDS: §5 |
| 2111 | Development | §3; §6 | the key-exchange specification Envelopes names | LANDS: §3 `enc-key` (hash scheme), §6 |
| 2113 | Development | rules 26, 29 | a relay's running facts are its operator's acts | LANDS: rules 26 and 29 |
| 2119 | Development | §3 | a rule's binary is a media object carried by a bake | LANDS: type 0 |
| 2119 | Development | §3 | `bytes-hash` is the work hash, `MOR/work` | LANDS: §2 Work hash; §3 tags |
| 2145 | Development (rule 2) | rule 30 | an act outside its type's format is not an act of that layer where implemented | LANDS IN THE FRAME: new frame §3 "Closed formats", §5 (NEW rule 30 no longer says it) |
| 2232 | Development | §3 | a key-exchange specification for sealing | LANDS: §3 `enc-key` hash scheme |

### 3b. In the new file (`docs/mir/next/MIR.md`, lines 1 to 711)

| line | part | cites | relies on | lands in NEW |
| --- | --- | --- | --- | --- |
| 19 | frame §2 | layer 2, Envelopes | the part exists | LANDS |
| 23 | frame §2 | Envelopes in the stack | checked by its own and lower layers' rules | LANDS: §1 |
| 27 | frame §2 | every client implements Envelopes | | LANDS: rule 31 (three types, scheme 4, the lock) |
| 46 | frame §3 | rule 6 | hints never decide | LANDS: rule 6 |
| 67 | frame §3 | Envelopes' encryption key; `mwork` (Envelopes) | `mkey` and `mwork` forms | LANDS: §3 `enc-key`; §2 Work hash |
| 90 | frame §3 | "as Envelopes says" | a new content key per object | LANDS: rule 9 |
| 113 | frame §3 | "is Envelopes'" | what a relay does with the other copy | LANDS: rule 27 |
| 123 | frame §3 | Envelopes' vectors | summary vectors | LANDS: §6 |
| 140 | frame §3 | "is Envelopes'" | how a private act's key reaches recipients | LANDS: rule 11 |
| 154 | frame §4 | Envelopes' field; type 4 | the route field; type 4 needs none | LANDS: key 9, key 0, type 4. Note: the frame calls type 4 "the act that delivers an encryption key", while NEW's type 4 publishes one |
| 212 | frame §6 | task 5 | Media interpretation | LANDS: §5 |
| 231 | frame §7 | Envelopes' header lines | | LANDS: "Header lines of Envelopes" |
| 261 | frame §9 | vectors | | LANDS: §6 |
| 324 | Identity §3 | "a fork of that chain as Envelopes reads it" | | LANDS: rule 15 |
| 493 | Identity rule 12 | "(Envelopes)" | delivery is the signer's interest | LANDS: rule 29 (which cites Identity rule 12 back: circular, no text states it first-hand) |
| 495 | Identity rule 13 | "(Envelopes)" | the thief and the encryption key | LANDS: rule 15 stated cost (which cites Identity rule 13 back) |
| 503 | Identity rule 17 | "as Envelopes says" | a private link's key delivery | LANDS: rule 11 (and rule 8) |

### 3c. NEW's own citations that do not resolve (for the writer)

- "the frame's rules 1, 2 and 3", "rule 7", "rule 8", "rules 4 and 5", "rule 6" (NEW rules 1 to 3, 7, 10, 13, 14, 20) and "the frame, §5, rule 4" (rule 32): the new frame has no numbered rules.
- NEW §2 "Locked media": "(§3, The shape of an act; §9)" uses bare § for frame sections; Envelopes has no §9.
- NEW rule 8 "(rule 17)" means Identity's rule 17; rules 15 and 24 "(rule 34)" mean Identity's rule 34, while NEW says no rule of this part is 33 or higher.
- NEW rule 23 and CURRENT rule 23: "Money, rule 2" is, in the current Money chapter, the two-pots rule.
- Open markers in NEW: rule 11 "(open: the lead, the answer word)"; rule 27 "(open: the lead)"; §6 three items "(open: the lead)".

## 4. Answer words

| situation | CURRENT | NEW |
| --- | --- | --- |
| a private encryption key | invalid | held in part by a verifier lacking its key (unchecked, by the new frame) and counts for no container |
| an X-Wing encryption key of a length other than 1216 | invalid | outside the format: not an Envelopes act |
| a key delivery whose key does not open what it names | valid (the key ignored; the client shows it) | not valid (open: the lead) |
| a bake lacking key 9 | outside the format (key 9 required): not an Envelopes act | not valid |
| a signature under a scheme the verifier does not implement | unchecked | the new frame: every verifier implements schemes 1 and 2; scheme 3 or a hash is invalid |
| an act naming, as its specification, an act that is no specification | unchecked, to every verifier | not stated |
| media whose size or plaintext does not match the bake | no answer of a verifier (the client's showing) | the bytes are not the bake's media, "shown as not matching"; the bake neither invalid nor not valid |
| media not held, or held without its key | not stated | unchecked (rule 21) |
| two acts naming one predecessor in a chain | fork, of two valid acts | fork, of two (held) acts |
| a failed container, for its inner act | not delivered, not held (unchecked by consequence) | rule 12: nothing answered of the inner act from it; NEW's answers paragraph: unchecked |
| two acts no path joins | not stated in Envelopes | not shown (rule 16) |

## 5. Summary counts

- **Numbered rules (1 to 32):** FOUND same 14 (5, 6, 9, 12, 15, 17, 18, 19, 23, 24, 26, 28, 29, 32); FOUND different 8 (4, 8, 11, 21, 22, 27, 30, 31); THE FRAME'S 10 (1, 2, 3, 7, 10, 13, 14, 16, 20, 25); DROPPED with decision 0; DROPPED without decision 0.
- **Unnumbered text (U1 to U81):** FOUND same 34; FOUND different 23; THE FRAME'S 13; DROPPED with decision 2 (U74, U75; plus task 11 in U2 and U72); DROPPED without decision 9 (U1, U18, U43, U62, U63, U65, U68, U69, U70).
- **Clauses dropped without decision inside FOUND items:** rule 21's counting a delivery as made, on which an agreement rests; rule 26's inbox-route relay as a role; rule 27's SHOULD check the signature and SHOULD replace an unverifiable copy (weakened to MAY); rule 29's price; rule 30's non-specification act unchecked to every verifier, and a later format as a new specification, unchecked never invalid; rule 31's pointer to Development rules 10 and 11; U13 the sender never shown; U15 a text work hashed over its canonical text; U36/U39 a bake is a public act; U41 a relay measures locked bytes itself; U44 the X-Wing draft identifier and composition; U46/U60 anyone holding a key may deliver it; U61 dropping a recipient is no more than withholding; U64 going public makes no copy and no new fingerprint; U67 spam control, metadata privacy and gossip are cMIPs'; U71 the pointer to the serving layer (Agreements 5.12.10); U73 the manifest of parts and segmentation in task 5.
- **Formats rows:** 76 in all; SAME 66, DIFFERENT 10 (bake key 9; bake required set; bake public; media check; key delivery key-opens answer; key delivery signer; encryption key public; X-Wing length answer; how a container is made; what X-Wing is).
- **Citations, current MIR (3a):** 57; LANDS 45, LANDS IN THE FRAME 5, DOES NOT LAND 7 (line 176 rule 4; line 209 rule 8 "Identity's kind"; line 1628 the bake's chain; line 1686 anchoring naming; line 1755 the bake's chain; line 1999 anchoring naming; line 2024 the non-specification act).
- **Citations, new file (3b):** 17; LANDS 17.
