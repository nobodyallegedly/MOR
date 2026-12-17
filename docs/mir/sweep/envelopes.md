I am Opus 5.5, a model, not a person: a list shows what the text holds, never what MOR must be.

# The sweep: Envelopes, what is not its own and what is said twice

*The lister for Envelopes, one of seven, for Nobody, allegedly, to hand to the MOR lead. Research, not action: nothing in `docs/mir/MIR.md` moved; this file is the only thing committed. Read: `docs/mir/MIR.md` at 00ed6c4a, sha256 b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99 (checked before reading: it matched), lines 1039 to 1321 only; and, as handed to this lister, L7's list (`docs/mir/item-7-the-shape-of-an-act.md`) and M7's report (`docs/mir/report.md`). No other chapter was read; where an item names another chapter as owner, the chapter is named, and what that chapter says is known only from the line's own citation or from L7's list, said so where it is used. Line numbers are those of the file at that sha256.*

The wish (Nobody, allegedly, 10 December 2026, 16:59; the ledger, "Current wish"): "We’re working towards a final draft."

His words that set this sweep, from the ledger, the entry "A sweep for what is out of place: each agent in its own chapter; the frame's warning goes" (14 December): "I browsed quickly and I have seen a fair bit of stuff out of place so far. Let’s aproach it this way. One agent per layer and one for the common part, seeking outside of their section to information that belongs to them. What do you think?" Then: "Maybe each looking their own is better then, and we avoid the risk" Then (19:51): "Talking about repeats. Quite a few paragraphs had some repetition. Would be worth having a pass look at in paragraph or in section repetitions." Every "Arrived at (to check)" line of that entry is the MOR lead's reading.

## The counts

- **Part 1, not this chapter's own:** 51 items: 10 certain, 19 likely, 22 unsure (P1 to P51).
- **Part 2, said twice:** 41 items: 3 inside a paragraph (R1 to R3), 20 inside a section (R4 to R23), and 18 from one section of this chapter to another (R24 to R41), listed apart because the brief names only paragraph and section (question 6).
- **Part 3, could not place:** 7 items (X1 to X7).
- **Questions for the MOR lead:** 8.

## The ten weightiest, in plain words

1. **Money's rule written in Envelopes (P42).** Rule 23 says who gets money sent to a "bare bake" (an upload paid directly), and says it in Money's own terms: Money's pointers, vaults, routing and invoices. Envelopes sits below Money in the stack, and its own opening says no rule here needs a layer above. Likely Money's.
2. **"Fail closed" binds everyone (P46).** Rule 30 says a client must not sign, pay or accept anything under a specification it does not have. That reads the same for every layer and every cMIP, so by the frame's test it is the frame's; per L7's list the frame already says its first sentence. But the ownership relayed for this sweep gives "what a client does with an act whose specification it does not implement" to Envelopes. Unsure; the two disagree (question 1).
3. **Public and private, the lock of every act (P30, P32, P34).** Rules 7, 9 and 10 (a public act carries its key; a fresh key each time; a private act counts only once opened) hold for every act of every layer, a Text act too: the frame's by the test. The relayed ownership says "how an inside is locked" is Envelopes'. Unsure (question 1).
4. **Chains (P1, P6, P19, P35, P36).** What a chain of acts is, how a fork in it is named, and what "before" means are stated here for every part that has chains. Whether that is the frame's (the act's shape carries `objects`) or Envelopes' as the part that defines "what all chains share" is unsure (question 2).
5. **Two rules plainly another chapter's (P27, P28).** Rule 4 (signature schemes) is Identity's, and rule 5 (every text field is canonical text) is Text's rule 1 said again. Certain.
6. **"Not an act" and "not an act of that layer" (P14, P15).** §2 defines the answer for bytes outside the shape of any act, his word of 14 December, and then says how every other layer and cMIP answers its own formats. Both are the frame's. Certain.
7. **Anchoring's socket is in another chapter (P48).** Envelopes hands task 11 (anchoring) to cMIPs, but the place an act asks for it is Agreements' Terms, a layer above; and "a layer owns its sockets". Unsure (question 4).
8. **The encryption key behaves like an Identity act (P23).** It must be public as Identity's acts must, carries no text "of Identity's kind", forks like Identity's routes chain, and its theft is settled by Identity's rotation. Whether type 4 is Envelopes' or Identity's is unsure (question 5).
9. **The key delivery said three times in one section (R17, R18, R19).** §4.3 says in prose how a private act and its key reach a recipient and what a key delivery names, then says it again as rule 11; "anyone holding the key may deliver it" is said three times.
10. **Relays' business said in two or three sections (R32, R33, R34).** That relay policy is not the core's, that a relay program's statement is Development's, and that finding one's deliveries is "transport's, which is not specified" are each said in §4.7 and again in §4.10 or §6, one of them word for word.

---

## Part 1. What is not this chapter's own, and whose it is

The test, the frame's own: the frame owns what every act is written in; a layer owns its acts, its rules and its sockets, "there, and nowhere else". What the chapter owns, as relayed: how an inside is locked and its key made public or delivered privately; references; media and the bake; what a relay does by rule; what a client does with an act whose specification it does not implement. A pointer, or a lower layer answering "shown" of what rests on it, is not listed.

Marks: *traced* (a line quoted, with its number); *counted* (a list shown); *inferred* (my reading, certain, likely or unsure). What another chapter says is known here only from the line's own citation or from L7's list, and is said so.

### §1 Purpose

- **P1. 1045, "the chains of objects"** (the purpose sentence). Unsure. Two claims: the frame's, since chains ride on inside key 3, part of every act's shape, and per L7's C5 the frame uses "chain" and "predecessor"; Envelopes', as the part that "defines what all chains share" (1057). Against the frame's claim, L7 records that a Text act and an Agreements act may not carry `objects`, so "reads the same for every act" fails literally. M7's question 9 kept the words "until the sweep moves them". The relayed ownership does not name chains. Traced; inferred unsure. Question 2.

### §2 Definitions

- **P2. 1051, "A word in bold is defined where it first appears …"** Unsure. A convention of how the whole MIR is written, which would be the frame's; it may be said in each part by design. I did not read the others to see. Inferred unsure.
- **P3. 1053, "**The act's two parts.** Every act has an outside, a locked inside and a signature (the frame, §3)."** The frame's, certain: it states the shape of every act and cites the frame for it; L7's C2 records that the frame states it in other words. Traced; inferred certain.
- **P4. 1055, "**Envelope**: the actual packet of bytes; Envelopes is the layer."** Unsure. The frame's by the test (a Text act's bytes are a packet too); Envelopes' by placement, which L7's C3 records R1 made on his word. "Envelopes is the layer" is the chapter's own. A shared definition the frame and its first user both claim. Traced; inferred unsure.
- **P5. 1056, "**Content key**: the key that locks one inside or one media object …"** Unsure, shared. Its first half (one inside) is every act's lock, the frame's by the test; its second (one media object) is the bake's, the chapter's. One definition for two things (L7's C4). Traced; inferred unsure.
- **P6. 1057, "Each part that defines an object defines its chain's rules; this part defines what all chains share (§4.5)."** Unsure, with P1: a rule for every part with chains (the frame's claim), or the chapter's claim to chains. Traced; inferred unsure.
- **P7. 1072, "**Media type**: … a cMIP, kind 0, whose field 2 declares task 5 (Development, §3) …"** Likely Development's: what a cMIP's kinds are and what its field 2 declares is Development's format, said here in detail beside the citation. Words a cMIP's author needs beside the socket (the bake's field 0); if moved, a pointer stays. For calibration, the scribe expected the declarations slot's kinds said here: found, here and at 1131 (P24). Traced; inferred likely.
- **P8. 1074, "A relay is named by its operator's identity, and has no identifier of its own (rule 26; Identity, §4.4)."** Unsure: relays are the chapter's ("what a relay does by rule"); how anything is named by an identity may be Identity's, which the line cites. Said again as rule 26 (R28). Traced; inferred unsure.
- **P9. 1078, Invalid: "its locked bytes do not hash to the locked hash, or its opened inside does not match the inside commitment (the frame, rule 3)".** The frame's, certain: the frame's rule, for every act. Traced; inferred certain.
- **P10. 1078, Invalid: "a text field that is not canonical (rule 5; Text, rule 1)".** Text's, certain (with P28). Traced; inferred certain.
- **P11. 1078, Invalid: "an everyday act with no `prev`, or with two entries in it (the frame, rule 4)".** The frame's, certain. Traced; inferred certain.
- **P12. 1078, Invalid: "an act of Identity, or an encryption key, that is private, save a private link (rule 8)".** Likely Identity's for Identity's acts (with P31); the encryption key's half is the chapter's, or Identity's (P23). Traced; inferred likely.
- **P13. 1078, Invalid, last sentence: "Where a rule the verifier can apply shows an act invalid, that is the answer, whatever else in the act the verifier cannot read (the frame, §5) …"** Likely the frame's (§5), with Text's rule 1 for its example; L7's C6 records both already state it. Traced; inferred likely.
  *(1078's clause "a public act whose content key does not open its inside (rule 7)" goes with P30; its encryption-key version and length clauses are the chapter's own.)*
- **P14. 1079, "**Not an act**: bytes that do not decode as deterministic CBOR in the shape of the frame, §3 …"** The frame's, certain: it answers bytes before any layer is reached, and the line names the frame's shape and its rules 1 and 2. His wording of 14 December: the ledger, "Bytes outside the shape of an act are answered "not an act"", he: "Not an act yes". M7's question 10 asks the same from the frame's side. Traced; inferred certain.
- **P15. 1080, "The same test, under its own specification, answers an act of every other layer and of every cMIP …"** (the second sentence of "Not an Envelopes act"). The frame's, certain: it binds every layer and cMIP; L7's C7 records that the frame's §5 "Not an act of that layer" states it. The first sentence (types 2, 3, 5; fields 7, 8) is the chapter's own. Traced; inferred certain.
- **P16. 1081, Unchecked: "the line a position or a running summary is checked against (the frame, rule 4)".** The frame's, certain. Traced; inferred certain.
  *(1081's other cases: "a scheme it does not implement" goes with P27, "the specification an act names, which it does not implement" with P46, "a private act's key" with P34; "the act or media a key delivery names" is the chapter's own.)*
- **P17. 1081, Unchecked, last sentence: "An act naming as its specification an act that is no specification (Development, §2 and rule 10) is unchecked to every verifier …"** Likely Development's (what a specification is) or the frame's (an answer for every verifier); not the chapter's. For calibration, the scribe expected "no specification" said here and in Identity: found here, and again in rule 30 (1290; R30); the Identity side is unchecked (X6). Traced; inferred likely.
- **P18. 1082, "**Valid**: an act in this part's shape and formats …"** Likely: the word "shape" is now the frame's; the formats are the chapter's. M7's question 6 leans "the frame's shape and this part's formats". Traced; inferred likely. Question 7.
- **P19. 1084, "**Fork**: two acts naming the same predecessor in the same chain (rule 15) …"** Unsure, with P1. Its second case, the encryption key's chain, is the chapter's, or Identity's (P23). Traced; inferred unsure.
- **P20. 1086, "**As shown**: every answer about which act of a chain is latest, or whether anything came after, is given as shown (the frame, §5, rule 1)."** Likely the frame's: a rule the frame gives every such answer, stated for this part. Traced; inferred likely.
- **P21. 1088, "What a client shows of a bake whose size does not match its media (rule 22), or of a key delivery whose key does not open what it names (rule 11), is the client's showing, and no answer of a verifier …"** Unsure. Its two cases are the chapter's; the principle that a client's showing is no verifier's answer reads the same for every layer, which would be the frame's. I did not check whether the frame says it. Traced; inferred unsure.

### §3 The data each act carries

- **P22. 1092, "Every act of this part names, inside, the specification that defines its type (the frame, §3) …"** Likely the frame's for the rule; the name `ENVELOPES` and its computing are the chapter's own. Traced; inferred likely.
- **P23. The encryption key (type 4) as a whole: 1061, 1131 to 1152, 1174, 1208, 1216, 1298.** Unsure. Envelopes' claim: it exists to be sealed to (the chapter's "delivered privately"), and its type number is the chapter's. Identity's claim: it is "a public key an identity publishes" and "is changed with the signing key" (1061); it must be public as Identity's acts must (1208); it is "of Identity's kind" and carries no text (1174); its chain is read and its forks resolved "as Identity reads the routes act that counts" (1216); its theft is settled by the rotation of Identity's rule 34 (1298); and 1047 reads Identity "for signers, keys and bindings". Traced; inferred unsure. Question 5.
- **P24. 1131, "in the form Identity defines for keys and in the same number space (Identity, §3): founding number 4 is X-Wing …"** Unsure: the scheme number space is Identity's (it numbers 1 to 3); giving number 4 to a sealing scheme is the chapter's. Within it, "Numbers 1 to 3 are signature schemes and are never encryption keys" is likely Identity's fact, said here as a limit; and "A scheme may also be named by the fingerprint of a key-exchange specification, of which Development gives no kind (Development, §6)" is likely Development's (its kinds), the declarations slot's kinds a second time (P7). Traced; inferred unsure.
- **P25. 1188, "**No line**, beyond the frame's list: the nonce, the salt, the locked hash and the inside commitment, the content key, …"** Likely the frame's for those five fields, which every act carries and no act gives a line (L7's C11); the rest is the chapter's own. Traced; inferred likely.

### §4 The validity rules

- **P26. 1194, "Every act names, inside, the specification that defines its type, by fingerprint, and a type number within it (the frame, §3). Every tag used by MOR begins with `MOR/` (the frame, §3)."** The frame's, certain: both sentences bind every act, and per L7's C12 the frame states both; nothing of the chapter's own. Traced; inferred certain.
- **P27. 1198, "**Rule 4. The signature scheme.** An act's signature and scheme are checked as Identity says …"** Not the chapter's, certain. Whose: likely Identity's (schemes, its rule 9); per L7's C13 the frame's signing bullet and Identity's §3 and rule 9 already state it. Traced; inferred certain (not own), owner likely Identity.
- **P28. 1200, "**Rule 5. Canonical text.** Every text field MUST be canonical text (Text, rule 1) …"** Text's, certain: per L7's C14, Text's rule 1 states it with its MUST and answer, and Text's §2 defines a text field as this rule does. Traced; inferred certain.
- **P29. 1202, "**Rule 6. Hints never decide.** A hint MUST NOT be used for any validity decision (the frame, §3) …"** Likely the frame's for the rule; "a bake's fetch hints (field 6)" is the chapter's own. Per L7's C15 the frame's hint bullet cites this rule for its own sentence, so a move would mend that citation. Traced; inferred likely.
- **P30. 1206, "**Rule 7. A public act carries the key that opens it.** …"** Unsure. The frame's by the test (a public Text act whose key does not open it is invalid too; L7's C16); the chapter's by the relayed ownership, "how an inside is locked and its key made public". Traced; inferred unsure. Question 1.
- **P31. 1208, "**Rule 8. Identity acts are public.** Every act of Identity … MUST be a public act, save a private link (Identity, rule 17) …"** Likely Identity's for Identity's acts (it cites Identity's rule 17); the encryption key's half is the chapter's, or Identity's (P23). Its last sentence, "They go through the same lock as every act, with their key attached, so that every act has one shape", is likely the frame's (every act's shape). Traced; inferred likely.
- **P32. 1210, "**Rule 9. A new key for every object.** *Client conformance.* …"** Unsure, shared as P5: an inside's key (every act's, the frame's) and a media object's (the chapter's); one MUST NOT for both. Traced; inferred unsure.
- **P33. 1216, "A fork behind an act the owner's later rotation kept is settled by that rotation."** Unsure: rotation is Identity's; whether this is Identity's rule seen from here or the chapter's own, this chapter does not show. Traced; inferred unsure.
- **P34. 1222, "**Rule 10. A private act counts only once opened.** …"** Unsure, as P30: every act's (the frame's by the test; L7's C19 records the frame's "Public and private" bullet states its first sentence), and "delivered privately" in the relayed ownership. Traced; inferred unsure. Question 1.
- **P35. 1240, "**Rule 15. Forks.** Two valid acts naming the same predecessor in the same chain are a **fork** …"** Unsure, with P1. Its second sentence ("Whether a fork is normal or a conflict, and what resolves it, is defined by the part that defines the object") is, per L7's C22, the frame's Fork bullet in other words. Traced; inferred unsure.
- **P36. 1242, "**Rule 16. Order.** A chain's order records when acts were added to it …"** Unsure, with P1; its second sentence, "Every "before" in the core is read inside one named chain, by reference to a specific act (the frame, §3)", speaks of the whole core and is likely the frame's. Traced; inferred unsure.
- **P37. 1252, "Nothing forces propagation; delivery is the signer's interest (Identity, rule 12)."** Likely Identity's: it states Identity's rule 12 with its citation. Traced; inferred likely.
- **P38. 1252, "Clients SHOULD deliver an act that concerns a counterparty to that counterparty's inbox route where one is declared …"** Unsure: inbox routes are Identity's (cited); "How acts reach people" is this section's own heading, though the relayed ownership does not name a client's delivery. Traced; inferred unsure.
- **P39. 1254, "The first hop from an identity to its home is not the core's: an identity is shared with a pointer to its home, in Identity's where-it-lives form, whose hints decide nothing …"** Likely Identity's: homes and that form are Identity's, and the sentence restates the form's rule on hints. Traced; inferred likely.
- **P40. 1256, "*Included commentary. Content is found per identity and per route: an identity's content of a scope is at the outbox routes it declares for that scope (Identity) …*"** Likely Identity's for the routes clause; "whatever gathers them for a reader is a relay's service or a cMIP's" is the chapter's own. Traced; inferred likely.
- **P41. 1262, rule 21, "… and before counting a delivery of it as made (Agreements)."** Unsure: what counts as a delivery made is Agreements'; the check against the work hash is the chapter's. Words an Agreements cMIP's author needs beside the rule; if moved, a pointer stays. Traced; inferred unsure.
- **P42. 1266, "**Rule 23. Money sent to a bare bake is its uploader's.** Said through the fields Money has: …"** Likely Money's. It is written in Money's fields (a pointer or vault, Money's rule 5; Money's routing, rule 3; an invoice's `serves`, Money's §3), and its last sentence ("A payment made through an agreement goes as that agreement's Terms and cMIP say") is Agreements'. The chapter is layer 2, Money layer 3, and 1047 says "no rule here needs an act of a layer above". What would stay the chapter's: "a bake decides nothing of money", and the term "bare bake" (1071). Traced; inferred likely. Question 3.
- **P43. 1268, "*Included commentary. Whoever uploads a bake, someone else's work included, receives the payments sent to that bake …*"** Likely Money's, with rule 23; its last clause, "what others hold over the work shows beside it only through Agreements", Agreements'. Traced; inferred likely.
- **P44. 1274, in rule 24: "Each stop lives where its act lives: what ends an act of another layer is that layer's part".** Likely the frame's: a principle for every layer. "A bake is never withdrawn" and "taking a bake's bytes off homes and relays is their own policy" are the chapter's own. Traced; inferred likely.
- **P45. 1278, rule 25: "A relay takes in the acts, media and sealed containers lodged with it, relays them and lets clients fetch them (the frame, §7)."** Likely the frame's: 1074 says "the three verbs are the frame's (§7)", and this sentence states them. "Nothing a relay says is trusted unless it is signed" is the chapter's own. Traced; inferred likely.
- **P46. 1290, "**Rule 30. Nothing under a specification the client lacks.** …"** Unsure. The frame's by the test: it binds every layer and cMIP, and per L7's C25 the frame's §2 states its first sentence word for word with its MUST NOT, its §3 and §5 the third. The chapter's by the relayed ownership. Within it, two sentences are likely Development's whatever is chosen: the act naming no specification (Development, §2 and rule 10), and "A later format is a new specification, with a new name (Development, rule 4)". Traced; inferred unsure. Question 1.
- **P47. 1292, "**Rule 31. Adopted by opt-in.** A client MAY fetch a specification it lacks …"** Likely Development's: it states Development's rule 11 with one MAY (L7's C26). Traced; inferred likely.

### §5 The tasks handed to cMIPs

- **P48. 1302, "Task 11 is asked another way: through the anchoring an act of a layer above names, as that layer's part says (Agreements' Terms by `anchoring` …)"** Unsure. By the test a layer owns its sockets, and the place task 11 is asked is Agreements' Terms; no field of Envelopes asks it. The chapter's claim: the frame's one numbering gives task 11 here (cited, the frame, §6), and anchoring proves that an act existed, which concerns every act. Its clause "the Module naming in its field 5 the anchoring cMIP it works under (Development, rule 9)" is likely Development's format, words a cMIP's author needs beside the socket. Traced; inferred unsure. Question 4.
- **P49. 1309, "**Anchoring.** The anchoring cMIP fills task 11; … The cMIP says what an anchoring is …"** Unsure, with P48: the core rules here ("Anyone may anchor any act …"; "anchorings on Modules that cannot be compared order nothing") are the chapter's if task 11 is, Agreements' if the socket decides. For calibration, the scribe expected that no one chapter says what an anchoring is: in this chapter, so: "The cMIP says what an anchoring is", and "What a point is, this part does not say: it is the Module's". Traced; inferred unsure.

### §6 Open technical parameters

- **P50. 1317, "**The running-summary test vectors** (the frame, §3): `S(0)` to `S(11)` and a three-act sequence, given with this part's conformance vectors …"** Likely the frame's: the running summary moved to the frame (M7's report), and its vectors with it by the test; L7's C24 records where the frame's vectors are given as a choice. Traced; inferred likely.
- **P51. 1320, "**Length bounds**: none beyond the formats' and the encoding's depth (the frame, rule 2); homes and relays set their own."** Unsure: the encoding's depth is the frame's, for every act; "homes and relays set their own" is the chapter's. Traced; inferred unsure.

**Tally, counted.** Certain (10): P3, P9, P10, P11, P14, P15, P16, P26, P27, P28. Likely (19): P7, P12, P13, P17, P18, P20, P22, P25, P29, P31, P37, P39, P40, P42, P43, P44, P45, P47, P50. Unsure (22): P1, P2, P4, P5, P6, P8, P19, P21, P23, P24, P30, P32, P33, P34, P35, P36, P38, P41, P46, P48, P49, P51.

Shared definitions the frame and its first user both claim, for the eighth reader: P4 (envelope), P5 (content key), P1 and P6 (chains), each marked unsure.

---

## Part 2. What is said twice

A repeat is the same rule, definition or fact stated again. Where two places differ in whom they bind, in their answer or in their scope, the item says so and is marked unsure. A citation is not a repeat. Nothing is cut.

### Inside a paragraph (3)

- **R1. 1309: "what an act is anchored on is a Module under it, the anchoring Module" and, two sentences on, "each thing acts can be anchored on is a Module under it".** Certain. The first says it better (it names the anchoring Module). Kept only the first, nothing of the rule is lost; the comparison "as rails are Modules under the payment cMIP (Money, task 6)", carried by the second, would need a place in it.
- **R2. 1290 (rule 30): "It answers such an act **unchecked**, naming the specification"; "a verifier that does not implement the specification answers unchecked"; "an act under it is unchecked to a client that has not adopted it, never invalid".** Unsure: the first binds a client, the second a verifier, the third a later format; the answer is the same each time. The first says it best (it names the specification). Lost by keeping only it: the contrast "wherever that specification is implemented", which the second carries, and "never invalid".
- **R3. 1206 (rule 7): "A public act's content key sits on its outside (key 5), and MUST open its inside" and "The locked bytes and their key travel together: anyone can open a public act."** Unsure: the second may be the consequence, not the rule again. The first is the rule; "anyone can open a public act" would be lost.

### Inside a section (20)

§1:

- **R4. 1045, "the field by which an act of this part finds its text (the frame, §4)" and 1047, "Every act of Envelopes finds its text as §3 says".** Unsure: purpose and pointer. 1047 says where; 1045 says that. Lost by keeping only 1047: the item in the purpose's list.

§2:

- **R5. 1063, "made public, addressed to no one, it makes what it names public" and 1065, "**Going public**: making a private act or media public by a public key delivery that names it."** Certain. 1065 says it better (it is the defined term). Lost by keeping only 1065: "addressed to no one".
- **R6. 1078 to 1084, the answer bullets, each gathering rules stated in §4 (rules 5, 7, 8, 10, 11, 15, 30).** Unsure: by design ("Of what each is said here", 1076) each bullet gathers what gives one answer; the rules say it with their obligation words. Neither is better; they serve two ways of reading (by answer, by rule). Lost by keeping only the rules: the view by answer. Counted: the rules named. See question 8.

§3:

- **R7. 1119, "size of the media once unlocked, in bytes (rule 22)" and 1127, "The size (field 3) is that of the media once unlocked".** Certain. The CDDL comment says it better (it points at rule 22). Lost: nothing; the prose's second half, "a relay measures the locked bytes it stores for itself", is not repeated.
- **R8. 1121, "the media's content key, for public media" and 1127, "For public media, the key sits in field 5."** Certain. The prose says it better, joined to the case of media not public. Lost: nothing.
- **R9. 1131, "a 1216-byte public key"; 1134, "4: X-Wing, a 1216-byte public key"; 1142–1143, "an X-Wing key (scheme 4) of another length than 1216 bytes makes the act invalid".** Certain for the first two; the third adds the answer and says it best. Lost by keeping only the third: the reader of the scheme's description (1131) meets the length later.
- **R10. 1131, "a 1120-byte ciphertext" and 1161, "ct: bstr .size 1120".** Unsure: one describes the scheme, the other fixes a field. Both needed while the scheme's description stays whole.
- **R11. 1138, "the encryption-key act it replaces (absent only for version 1)" and 1142, "as is version 1 carrying field 1, or a later version without it" (invalid).** Unsure: the second adds the answer, and says it better. Lost by keeping only it: the field's description in place.
- **R12. 1146, "with 2, the bake whose media key it is" and 1148, "the key of the media the bake describes".** Certain, one CDDL block. 1146 says it in the field it modifies. Lost: nothing.
- **R13. 1157, "no key of its own, no signature" and 1168 (step 3), "The container carries no key of its own and no signature".** Certain. Step 3 says it better (with "nothing … relies on it", rule 12). Lost by keeping only step 3: the note beside the format.
- **R14. 1092, "The tags of this part are `MOR/work` and `MOR/sealed/wrap`" and 1168, "The core's one tag for the container is `MOR/sealed/wrap`".** Unsure: the second adds "nothing is hashed under `MOR/sealed`". 1092 is the list, 1168 the reason. Lost by keeping only 1092: that clause.
- **R15. 1174, "the encryption key … finds no text and carries none" and 1188, "**No line** … an encryption key's fields".** Certain: an act that carries no header lines has no line for its fields. 1174 says it better. Lost: nothing.
- **R16. 1184, "A key delivery finds its text through the act it names in field 0" and 1186, "a key delivery's field 0 is its route to a text (C4)".** Unsure: 1186 says it to say field 0 is no C5 entry; its scope differs. Lost by keeping only 1184: the reason field 0 is not a C5 entry.

§4.3:

- **R17. 1214, "Its key reaches each recipient in a sealed container: with the act itself, or in a key delivery for an act the recipient fetches elsewhere"; 1220, "A private act reaches its recipients inside a sealed container, with its content key (§3)"; 1224 (rule 11), "A private act MUST reach its recipients in a sealed container that carries its content key, or have its content key delivered by a key delivery that does."** Certain, three times. Rule 11 says it best (its MUST). Lost by keeping only rule 11: "for an act the recipient fetches elsewhere", which says when a key delivery is used.
- **R18. 1218, "A key delivery (type 1) names the act whose content key it carries, or the bake whose media key it carries … Sent privately, it is a private act addressed (`to`) to its recipient, and travels in a sealed container locked to that recipient's encryption key that counts; sent to a bare key, it carries no `to` …" and 1224 (rule 11), "A key delivery MUST name the act or bake whose key it carries; a private one MUST be addressed to the recipient whose encryption key its container is locked to, or, for a bare key, carry no `to`."** Certain. Rule 11 says it better (its MUSTs). Lost by keeping only rule 11: "that counts" (which of the recipient's keys).
- **R19. 1218, "Anyone holding a key may deliver it"; 1226, "a key once delivered can be delivered on, or made public, by whoever holds it"; 1230, "The signer, or anyone holding the key, publishes a public key delivery …".** Likely: the same fact three times, though 1226 is a stated cost and its scope differs (it says what cannot be stopped). 1218 says it most plainly. Lost by keeping only 1218: the stated cost, which the rules guard; so 1226 at least would stay.
- **R20. 1218, "Made public, addressed to no one, it makes the act or media it names public" and 1230, "**Going public later.** … one act turns a private act, or locked media, public, with no copy and no new fingerprint".** Certain. 1230 says it better ("no copy and no new fingerprint"). Lost: nothing.
- **R21. 1214, "A relay carries a sealed container as opaque bytes, and sees only its recipients, none for a delivery to a bare key, and its size" and 1220, "The container's outside gives its recipients, which are its address".** Unsure: 1214 binds what a relay sees; 1220 says what the outside is. 1214 says more. Lost by keeping only 1214: "which are its address", the subject of the ledger's entry of 26 November, "A sealed container: the core gives the address, not a name".

§4.8:

- **R22. 1260, "After unlocking, a reader checks the plaintext against the work hash" and 1262 (rule 21), "A client MUST check unlocked media against the work hash before …".** Certain. Rule 21 says it better (MUST, and when). Lost: nothing.
- **R23. 1266 (rule 23) and 1268 (its commentary): who receives a bare bake's payments.** Unsure: the commentary is labelled and adds "someone else's work included". The rule says it; the commentary its consequence. Lost by keeping only the rule: that a bake of someone else's work pays its uploader, said plainly.

### From one section of this chapter to another (18)

Listed apart (question 6).

- **R24. 1047, "An act of Envelopes is checked by this part's rules, by Text's and by Identity's (the frame, §2)" and 1082, "passes the rules this part applies to it, Text's and Identity's (the frame, §2)".** Certain. 1082 says it where the answer is defined. Lost by keeping only 1082: §1's statement of what this part reads.
- **R25. 1047, "An act of Envelopes MAY carry `for` (the frame, §4): Envelopes reads nothing in it, and answers shown, naming the agreement (the frame, §2)" and 1085, "**Shown**: of an act of this part that carries `for`, naming the agreement".** Certain. 1047 says more ("Envelopes reads nothing in it"). Lost by keeping only 1047: the answer in the answers' list.
- **R26. 1071, "says one thing: that its signer lodged these bytes"; 1260, "it says only that its uploader lodged these bytes, and never claims the work"; 1274, "that its uploader lodged these bytes stays true".** Certain, three sections. 1260 says it best ("never claims the work"). Lost by keeping only 1260: the definition's words in §2, and rule 24's reason.
- **R27. The encryption key's version: 1078 ("an encryption key of version 0, of version 1 carrying field 1 or of a later version without it"); 1141–1143 (the CDDL comment); 1216 ("carrying its version plus one, as the routes acts do").** Certain, three places; the length rule twice (1078, 1142–1143). 1141–1143 says it best, beside the format. Lost by keeping only it: the answer in §2's list (R6) and the chain's reading in §4.3.
- **R28. 1074, "A relay is named by its operator's identity, and has no identifier of its own" and 1280 (rule 26), "a relay is named by its operator's identity and has none of its own".** Certain, near word for word. Rule 26 says it better (it adds that statements are signed). Lost: nothing; 1074 cites rule 26.
- **R29. 1074, "a home and the routes, an inbox among them, are Identity's …; a keeper is a relay in a role Agreements' part gives" and 1280, "Homes and keepers are relays in particular roles (Identity; Agreements, rule 5.8.1), and the relay at an inbox route is a relay in another".** Likely. Rule 26 says it more plainly. Lost: nothing.
- **R30. 1081, "An act naming as its specification an act that is no specification (Development, §2 and rule 10) is unchecked to every verifier, naming that act" and 1290 (rule 30), the same sentence.** Certain, near word for word. Rule 30 is the rule; 1081 adds the reason ("no client has adopted it, and none can"). Lost by keeping only rule 30: that reason.
- **R31. 1080, "The same test … answers an act of every other layer …" and 1290 (rule 30), "An act whose type its specification does not define, or whose payload is not in the format … is **not an act of that layer** wherever that specification is implemented".** Likely; rule 30 adds the condition "wherever that specification is implemented" and says it more exactly. Lost by keeping only rule 30: nothing of 1080's own (types 2, 3, 5; fields 7, 8), which is its first sentence.
- **R32. 1254, "Whether a relay accepts deliveries, from whom, at what price and for how long, and whether it passes acts on to other relays, is the relays' own business, not the core's" and 1286 (rule 29), "What a relay keeps, whose deliveries it accepts, for how long and at what price is the relay's own, not the core's."** Certain. Rule 29 is the rule; 1254 adds "whether it passes acts on". Lost by keeping only rule 29: that clause, and "spam control, metadata privacy and gossip are cMIPs'".
- **R33. 1254, "how a relay program states what it does is Development's (the frame, §7; Development, §3, "A relay program")" and 1284, the same words with the same citations.** Certain, word for word. 1284 says more (a relay's statement of what it holds is no act). Lost: nothing.
- **R34. 1254, "How a client finds the key deliveries and sealed containers addressed to it is transport's, which is not specified" and 1319, "How a client finds the key deliveries and sealed containers addressed to it, and how a home or relay is queried: transport's, which is not specified".** Certain. 1319 says more. Lost: nothing.
- **R35. 1092, "this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text" and 1315, the same words.** Certain, word for word. §6 lists open values; 1092 introduces the name where it is used. Lost by keeping only §6: the introduction in place.
- **R36. 1092, "Every act of this part names, inside, the specification that defines its type (the frame, §3)" and 1194, "Every act names, inside, the specification that defines its type, by fingerprint, and a type number within it (the frame, §3)".** Certain; 1194 binds every act and says more (P22, P26). Lost: nothing of the chapter's own.
- **R37. 1131, "The version MOR names is that draft's revision 11, fixed by the SHA-256 of its text as released, `XWING`, written here at the freeze (§6)" and 1316.** Likely, as R35: the parameter list repeats where the value is used. Lost by keeping only §6: the value's place in the scheme's description.
- **R38. 1084, "**Fork**: two acts naming the same predecessor in the same chain (rule 15)" and 1240 (rule 15).** Likely, by design (R6). Rule 15 says more.
- **R39. 1084, "of the encryption key's chain, two acts naming one predecessor, resolved as Identity resolves a fork of the routes chain (§4.3)" and 1216, "Two valid encryption-key acts naming one predecessor, or two of version 1, are a **fork** … resolved as a fork of the routes chain is".** Certain. 1216 says more ("or two of version 1"). Lost: nothing.
- **R40. 1088 and rules 11 and 22: "a key delivery whose key does not open what it names (rule 11)" with 1224, "one that does not is ignored, and shown so by the client"; and "no answer of a verifier" with 1264, "no answer of a verifier changes by it".** Likely, two pairs. The rules say it with their scope. Lost by keeping only the rules: §2's sentence gathering them.
- **R41. 1270, "Segmentation, chunk fingerprints, streaming and live media are defined by the media type the bake names" and 1306 (task 5's row), "the cMIP defines segmentation, chunk fingerprints, streaming and live media for its type".** Certain, the same list. The table says it where the task is defined. Lost by keeping only the table: 1270's "the fields of the bake then describe the whole, or a manifest of the parts", and its sentence on live streams.

---

## Part 3. What I could not place (7)

- **X1. 1053, the heading "The act's two parts".** It names three things (outside, locked inside, signature), and after M7 heads an envelope, a content key and a chains line (M7's report, "Neither list nor note took"). A heading out of step with what it heads, not a misplacement I can name.
- **X2. 1057, a bullet in the list of definitions that defines no word** ("Each part that defines an object defines its chain's rules …"). Whose it is, P6; whether it belongs in a list of definitions, I cannot place.
- **X3. 1061, "It is changed with the signing key".** Said only in the definition; no rule of §4 states it. I cannot tell whether it is Identity's rotation seen from here or a rule of this chapter not written.
- **X4. §4.6 "References" (1244–1248), and the relayed ownership.** The ownership relayed for this sweep gives the chapter "references" and "how an inside is locked"; M7 cut both from the purpose sentence (its report, "Clauses cut"), and the chapter holds no rule on references (17 to 20 "not written"). The purpose keeps "the chains of objects" and "the field by which an act … finds its text", which the relayed list does not name. Which list the sweep reads by, I cannot settle (question 1).
- **X5. §4.4 "Sequences" (1232–1234) holds only "Rule 13 is not written".** An empty section kept for its number; nothing to place.
- **X6. "No specification" said in Identity.** Expected by the scribe here and in Identity; here twice (1081, 1290; R30). I did not read Identity, so its side is unchecked.
- **X7. 1081, "the act or media a key delivery names, so that whether its key opens it cannot be told".** No rule number is given; rule 11 (1224) is the nearest. I cannot tell whether a rule is meant.

---

## Questions for the MOR lead

One at a time, the largest first, each with my lean. None is for Nobody, allegedly: a list decides nothing.

1. **Where the frame's test and the relayed list of what Envelopes owns disagree, which governs?** Rules 7, 9, 10 and 30 (P30, P32, P34, P46) are the frame's by the test (they read the same for every act and every cMIP) and the chapter's by the list ("how an inside is locked and its key made public or delivered privately"; "what a client does with an act whose specification it does not implement"); and the list names "references", of which the chapter now holds none (X4). *Lean:* the test, which the brief calls "the one test"; the list reads as the chapter's opening from before M7 cut it.

2. **Are chains the frame's or Envelopes'?** (P1, P6, P19, P35, P36; and 1098, how two `objects` entries read.) *Lean:* unsure, for the eighth reader; if the frame uses "chain" and "predecessor" undefined, as L7 records, the definition is the frame's and each part keeps its own chains' rules, as 1057 already says.

3. **Is rule 23, with its commentary, Money's?** (P42, P43.) *Lean:* Money's; Envelopes keeping "a bake decides nothing of money" and the term "bare bake", with a pointer.

4. **Is task 11 handed by Envelopes, or by the chapter whose act asks it?** (P48, P49.) *Lean:* where the socket is, Agreements' Terms, since a layer owns its sockets; unsure, because the frame's one numbering places it here.

5. **Is the encryption key (type 4) Envelopes' or Identity's?** (P23, P24, P33.) *Lean:* Envelopes', since it exists to be sealed to; its version, fork and theft rules keep pointing at Identity's, as they do.

6. **Are repeats from one section of a chapter to another this lister's or the eighth reader's?** The brief names "inside a paragraph, and inside a section". *Lean:* this lister's, being inside one chapter; listed apart here (R24 to R41) so either can take them.

7. **"Valid: an act in this part's shape and formats" (1082, P18).** *Lean:* M7's: "the frame's shape and this part's formats".

8. **Are §2's answer bullets that gather §4's rules (R6, R38, R40) repeats?** *Lean:* no, a design ("Of what each is said here"), kept; only their clauses that are another chapter's (P9 to P13, P16, P17) are for the mover.
