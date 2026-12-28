# Pass S3: the copies side by side

The scribe's working file for pass S3, item by item of Work 1: every copy of a thing said twice, quoted whole from the base (`docs/mir/next/MIR.md` on `origin/main`, sha256 `abb30be2d51c710f979208e2d12df102dd463e1f23cb422cbe6f4b01e914d71c`), with its base line; then where the copies agree word for word, where they differ, and what was done. The edits themselves are in `pass-3-edits.md`; the report is `report-pass-3.md`. Nothing here is a decision about the protocol: where copies differ in what they say, the difference is reported and the text left as it was.

## 1.1 The numbered line

Three copies of one construct, each a part's:

- line 675: “Routes: a verifier follows the routes chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts. Two routes acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation.”
- line 906: “Encryption keys: a verifier follows an identity's encryption-key chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts, and the key it carries is the identity's counting encryption key (§2). Two encryption key acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 33 and 34).”
- line 1086: “A verifier follows a payee's payee pointer chain from version 1, each act naming the one before it in `previous` and carrying its version plus one, all signed for one `payee`; the latest act of an unbroken, unforked chain counts, and its `rails` are the flow. Two payee pointer acts naming one `previous`, or two of version 1, are a fork: a client uses the last act before the fork and displays the fork to the payee, who resolves it by rotating; a fork behind an act the payee's later rotation kept is resolved by that rotation (Identity, rules 33 and 34).”

**Agree, word for word, in all three**: “a verifier follows” … “chain from version 1, each act naming the one before it” … “and carrying its version plus one”; “the latest act of an unbroken, unforked chain counts”; “Two … acts naming one” … “or two of version 1, are a fork”; “a client uses the last act before the fork”; “who resolves it by rotating”; “a fork behind an act the … later rotation kept is resolved by that rotation”.

**Agree in Identity and Envelopes only**: “from that point, from the start for two of version 1, so that none counts”; “and warns the owner”; “the owner's later rotation”. Envelopes and Money alone cite “(Identity, rules 33 and 34)”; Identity's copy stands in Identity and cites nothing.

**Differ**:

- Identity: “the routes chain”; “Two routes acts naming one predecessor”; “so that none counts;” with no “from there”.
- Envelopes: “an identity's encryption-key chain”; “, and the key it carries is the identity's counting encryption key (§2)” (a specific: what is read of the act that counts); “Two encryption key acts naming one predecessor”; “so that none counts from there;”.
- Money: “a payee's payee pointer chain”; “in `previous`” (a specific: the field); “, all signed for one `payee`” (a specific); “, and its `rails` are the flow” (a specific: what is read of the act that counts); “Two payee pointer acts naming one `previous`”; “are a fork:” with no “from that point, from the start for two of version 1, so that none counts”; “displays the fork to the payee” where the other two say “warns the owner”; “the payee's later rotation” where the other two say “the owner's later rotation”.

**Done**: the construct is written once in the frame's §3, subsection Numbered lines, in the words Identity and Envelopes share, with Envelopes' “from there” and its pointer to Identity's rules 33 and 34, and “line” for “chain” (the frame's §3 defines a chain as a line named by its root's act id; a numbered line is named by no root and lies in no `objects`, as Envelopes' and Money's conventions say). Each part keeps its specifics: Identity, that the routes acts are the line and field 1 names the act before; Envelopes, field 1 and that the key of the act that counts is the counting encryption key; Money, `previous`, one `payee`, the `rails` of the act that counts, and that a client displays a fork to the payee, who resolves it by rotating. Three differences are judged not to change the rule's meaning, and are reported for the lead: (a) Identity's “so that none counts” against Envelopes' “so that none counts from there”, both after “a fork from that point” and both before “a client uses the last act before the fork”; (b) Money's copy has no “from that point … so that none counts”, saying the same by “the latest act of an unbroken, unforked chain counts” and “a client uses the last act before the fork”; (c) Money's “displays the fork to the payee” against “warns the owner”: Money's words are kept in Money, and the frame's “warns the owner” now also reaches Money's line by the pointer, so Money's line is both warned of and displayed. None of the three copies carries MUST, MUST NOT, SHOULD or MAY.

Not touched, said twice still: Envelopes' §2 definition of the encryption key (line 805) and Money's §2 definition of the payee pointer (line 1002) each say “in a numbered chain, each act replacing the one before it”; they are definitions of the part's own act and point nowhere; listed under said twice, left.

## 1.2 The everyday act

Identity's definition, which the five copies restate:

- line 325: “**Everyday act**: every act of an identity but its chain acts. It is signed with the signing key, carries `signer`, `binding` and `prev`, and lies in one of the identity's sequences (the frame, §3, Sequences).”

The five copies:

- line 716: “It is an everyday act of its signer (Identity, §2), signed with the signing key, and lies in one of the signer's sequences.”
- line 814: “Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences.”
- line 1016: “Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences.”
- line 1207: “Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences; each is public or private as its signer chooses (the frame, §3).”
- line 1572: “It is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences.”

**Agree**: Envelopes, Money, Agreements and Development are word for word the same up to “sequences”: “an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences”. Text's copy lacks “carrying `signer`, `binding` and `prev`” and says “and lies in” for “and lying in”: it says less, nothing other. Every word after “(Identity, §2)” is Identity's definition (line 325), and that the signing key signs an everyday act is Identity's rule 7.

**Differ**: Agreements adds “; each is public or private as its signer chooses (the frame, §3)”, which stays. Text and Development say “It is” (one type); the others “Each is”.

**Done**: each copy becomes “It is an everyday act (Identity, §2).” or “Each is an everyday act (Identity, §2).”, Agreements keeping its clause after the semicolon. “of its signer” goes with the rest, as the brief's target wording has it; Identity's definition says whose act it is.

## 1.3 Scheme 3

- line 277: “Scheme 3 is named and not given, and its number is never reused; the numbers do not change.”
- line 357: “Scheme 3 is named and not given, and its number is never reused (the frame, §9).”
- line 360: “3 is named and not given, and a hash, the fingerprint of a specification, names no scheme of an identity's key, so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid (the frame, §3; rules 1 and 27)”
- line 955: “Scheme 4 is named in the number space Identity's schemes use, after scheme 3, which is named and not given.”

**Agree**: “named and not given” in all four; “and its number is never reused” in the frame and in Identity's table paragraph (line 357).

**Differ**: the frame adds “; the numbers do not change” (its own, kept). The form line (360) says of 3 only “named and not given”, as the brief wants it, and goes on to what Identity alone says: a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid. Envelopes (955) says “which is named and not given” as a relative clause of its own sentence about scheme 4's number.

**Done**: the frame keeps the sentence; line 357 becomes “Scheme 3 is named and not given (the frame, §9).”, the frame saying that the number is never reused; the form line gets the pointer after “3 is named and not given” and loses nothing; Envelopes becomes “after scheme 3 (the frame, §9).”, the frame saying what scheme 3 is.

## 1.4 The fingerprint fixed at the freeze

- line 276: “**The fingerprints of this document.** The fingerprint over the whole document is the root. Each of its seven chapters, the frame among them, has a fingerprint computed from the chapter's own text by the recipe Development's part gives; an act names its chapter at field 0 of the inside. Development's part states to the byte where each chapter begins and ends. The values are fixed at the freeze.”
- line 781: “- **The fingerprint of this part** is fixed at the freeze, by the frame's recipe (§9); an act of Text names it at field 0 of the inside.”
- line 954: “- **This part's fingerprint** is fixed at the freeze, by the frame's recipe (§9); an act of Envelopes names it at field 0 of the inside.”
- line 1138: “- **The fingerprint `MONEY`** is fixed at the freeze, by the frame's recipe (§9); an act of Money names it at field 0 of the inside, and a declaration of this part names it as its specification.”
- line 1516: “- **The fingerprint `AGREEMENTS`** is fixed at the freeze, by the frame's recipe (§9); an act of this part names it at field 0 of the inside.”

**Agree**: the four parts say, word for word, “is fixed at the freeze, by the frame's recipe (§9); an act of … names it at field 0 of the inside”, which the frame's §9 says once of every chapter: a fingerprint computed by the recipe Development's part gives, named at field 0 of the inside, the values fixed at the freeze.

**Differ**: Money names its value, `MONEY`, and adds “, and a declaration of this part names it as its specification” (a specific, kept); Agreements names `AGREEMENTS`; Text and Envelopes name no value. Identity's §6 has no such bullet, and Development's §6 none in this form (Development's rule 26 gives the recipe itself): the brief's “each part's §6 opening bullet” is four bullets.

**Done**: each becomes “**The fingerprint of this part** (the frame, §9); an act of … names it at field 0 of the inside.”, Money and Agreements keeping their value after a colon, Money its declaration clause.

## 1.5 The route to a Text act

- line 182: “The route is each layer's: an act of Money by its own `text`, or through the act it serves, answers or closes; Terms by `body`; a Statement through the Terms it names; an act of Envelopes by the field its format gives; an act of Development by its field 9.”

Against each part's route bullet:

- line 1025: “A payee pointer reaches its Text act by `text`. An invoice reaches it through the act its `serves` names, by that act's own route (Agreements), and otherwise by `text`. A receipt reaches it through the invoice its `answers` names, and otherwise by `text`. An invoice end reaches it through the invoice its `closes` names.”
- line 1210: “Terms reach their Text act by `body`: the Text act that carries the words. A Statement reaches it through the Terms its `terms` names.”
- line 970: “A bake reaches its Text act directly, by `text` at field 9 of its payload; a key delivery reaches it through the act it names at field 0, by that act's own route, and where that act is a Text act, that is the text reached; an encryption key reaches none, and needs none (the frame, §4).”
- line 1576: “a specification act reaches its Text act by field 9, directly.”

| the frame's enumeration | the part's bullet | agree |
| --- | --- | --- |
| an act of Money by its own `text`, or through the act it serves, answers or closes | Money, §3: a payee pointer by `text`; an invoice through the act its `serves` names, otherwise by `text`; a receipt through the invoice its `answers` names, otherwise by `text`; an invoice end through the invoice its `closes` names | yes; the part says more |
| Terms by `body`; a Statement through the Terms it names | Agreements, §3: Terms by `body`; a Statement through the Terms its `terms` names | yes |
| an act of Envelopes by the field its format gives | Envelopes (§8 in the base, §3 after the split): a bake by `text` at field 9; a key delivery through the act it names at field 0; an encryption key reaches none | yes; the part says more |
| an act of Development by its field 9 | Development, §3: by field 9, directly | yes |

**Done**: the frame's §4 keeps its rule and says, for the enumeration, “The route is each layer's: each part names, in its §3, the field by which its acts reach their Text act.” No words move: every part's bullet says at least what the enumeration said of it. Envelopes' route sentence stood in its §8 kind-line bullet (line 970), the one misplacement S1 left to this pass; it is split off, verbatim, into a bullet of its own at the end of Envelopes' §3 conventions, headed “The route to a text.”, the kind line staying in §8.

Said twice within Agreements, left: rule 5.2.4 (line 1360) opens “Terms reach their Text act by `body`; a Statement reaches it through the Terms its `terms` names (§3, the route)”, restating the §3 bullet with a pointer to it; the rule then says what the bullet does not. Listed under said twice, left.

## 1.6 Anything else said twice

Each pair was read side by side; none is word for word the same with a place that can point, so none is deduplicated. Listed with the difference:

- line 278: “**The lock** is one scheme, XChaCha20-Poly1305, and the shape of an act has no field that names another.”
- line 956: “**The lock for media** is the one lock of the core, XChaCha20-Poly1305, as for an act's inside…”
  The frame's §9 names the lock of the core; Envelopes' §6 says the media are locked with the same lock and how. Different statements.
- line 255: “An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).”
- line 279: “**How an act is anchored**, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).”
  The clause “how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)” stands in the frame's §6 and as a bullet of its §9 list of open parameters, and again in Agreements' §6 (line 1519). §9's bullet is the list's entry for the parameter; §6's sentence defines “anchored”, and the lead's pending proposal about “anchored” touches it (docs/lead/notes/2026-12-28-after-s2.md). Left.
- line 180: “no `for` is made in its signer's name only, and MUST NOT later”…
  Agreements' 5.6.3 (line 1402) carries the same MUST NOT sentence with one word's difference; a normative sentence is not reworded in this pass, and the two are one rule stated where each layer needs it. Left.
- line 215: “A verifier MUST NOT report that value moved except on”…
  Money's rule 9 (line 1106) says the same and adds Money's words about the Module's answer. Left.
- line 226: “A cMIP MAY add rules and MUST NOT relax the core's”…
  Development's rule 20 (line 1727) carries the same MAY and MUST NOT sentence with Development's own continuation. Left.
- lines 723, 828, 848, 862, 1029, 1043, 1057, 1073, 1267, 1311, 1584: “Signed with the signing key; adds to the signer's sequence.” opens eleven format descriptions. Each is the format's own line, under its own heading, and several go on differently (“A public act…”, “an everyday act of its signer, who is anyone holding…”). A pointer would be longer than the sentence. Left.
- lines 782, 962, 1145, 1522, 1766: each part's §6 bullet on bounds says “the frame sets none on an act (§3, No length bound)” with the part's own list of what it bounds or does not. Pointers already. Left.
- lines 805 and 1002: “in a numbered chain, each act replacing the one before it” in Envelopes' and Money's §2 definitions. Definitions of each part's own act; after this pass the construct is the frame's §3, Numbered lines, which these two could point to. Left for the lead.
- lines 824, 1024, 1209, 1575: “`refs`, `hint`, `for` and `to` as the frame gives them”; each part's statement of what it reads of the common fields, with its own continuation. Left.
- lines 680 and 950: “the socket is required by the format, so it is never empty”, of Identity's name claim (task 2) and Envelopes' media type (task 5): two sockets, two statements. Left.
- lines 533, 886, 894, 909, 913 (“Not written here: the frame states it”) and 876, 902 (“Not written here: the frame states them”): tombstones, which stay by the brief.
- the Text act's definition: the preface's primer says what a Text act is for a first reader, Text's §2 defines it, the frame's §4 `text` says what it carries. By design (the preface stays as it is). Left.
- the thief with the signing key: Identity's rule 13, Envelopes' rule 15 and Money's rule 2 each carry a stated cost about a thief who holds the signing key until the owner rotates; three costs of three rules, in different words. Left.
- the relay identifier: the frame's §7 and §9, Envelopes' rule 26 and Agreements' keepers each say in their own words that a relay is named by the fingerprint of its program; none word for word. Left.
- an encryption key carries no header lines: said in Envelopes' §3 format line (862), rule 8, §8 and the frame's Appendix B, each in its own words. Left.
