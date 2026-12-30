# The Money chapter, read by a stranger, second read

Read at commit `dcde58a7` (`dcde58a7150de1757c5a1a4db41133a91279ad3e`, on `origin/main`): `docs/mir/next/MIR.md`, 1,946 lines, sha256 `f2360d9632eebc0d248657861a5296f1a95ee023f18f2a11169678932efec74d`, checked before reading. This is a reading, and no decision: Nobody, allegedly, decided nothing in it, and it edits nothing in the document.

It is a record of work by a stranger session, written for the lead. The session used that one file and nothing else. It read the frame, Identity, Text, Envelopes and Money in that order, and Agreements only where Money points: Agreements' opening, its §1 to §3 and the opening of its §4, rules 5.5 to 5.7, and its table of tasks, for tasks 18 and 20. It proposes nothing of Agreements. It did not open Development, which the brief does not list, though Money points there for a rail Module's fields 5, 11 and 13 and for a unit's specification. Where Money hands a form to Development, this reading says so and leaves the form unfilled. Every line number below is the file's at that commit. In plain words: a reader new to the text tried to say, from the text alone, how Money's acts are built and checked. The last part lists where the text did not let them.

## 1. The pointer and the two pots

A payee pointer is the public act, type 0, by which a payee states "its entries that change with the signing key" (line 1018): its `rails`, field 3, are those entries "in order of preference", each a rail Module named by fingerprint with "the rail's own data that only that rail Module reads" (line 1053), and a payee's pointers form one numbered line by `version` and `previous`, the latest act of which, "while it is unbroken and unforked", is the pointer that counts, its `rails` being the flow (lines 1066–1080, 1143). A payer's client works out where to pay before it pays, from the payee's identity chain and pointer: where the chain holds a routing declaration, the cMIP it names answers task 16 from "the bytes the payer sees" (the amount and its unit, the rail, the invoice and what it serves) with "one entry of the payee's pointer or vault", and where it holds none, "the answer is the flow, by default: the counting payee pointer's `rails`, in their order of preference", and the client "MUST pay there and nowhere else" (rule 3, lines 1149 and 1190). The vault is the other pot: one or more entries, each a unit, a rail Module and a source, "what the rail Module needs to obtain a fresh receiving address for each payment", declared under kind 0 of `MONEY` in the payee's genesis or a rotation, and so "changed only with the chain key" (lines 1019, 1033–1037, 1054, 1145). A thief holding the signing key "can publish a payee pointer and point the flow elsewhere until the owner rotates", and "a payment made to its entries in that window went where the thief pointed"; once the owner's rotation leaves that pointer out or disowns it, a receipt to it states two facts and counts toward nothing, the invoice it answers "stays not settled without the payee's invoice end", and the rest is "a dispute for people to settle" (rule 2's stated cost and rule 5, lines 1146 and 1153). The thief cannot reach the vault, the routing declaration or the custody declaration, which the chain key alone writes, so money that a routing declaration sends to the vault stays "beyond the reach of the signing key" (lines 1145–1147); the stated cost does not add that the same signing key signs the payee's invoices and invoice ends (types 6 and 7, rules 7 and 14), so that until the rotation the thief can also ask for payments in the payee's name and close the payee's open invoices.

## 2. A receipt, checked

The document gives an order of checks in two places: the frame's opening of an act (line 144) and Identity's twelve steps (lines 522–537). Money gives no order of its own. Nor does it say which failure is named first where two are found; Agreements has such a rule ("One fault, one rule", line 1436). Steps 1 to 4 below follow those two orders. Steps 5 to 12 follow Money's rules in their numbering, moved only where a rule itself says it needs another's answer first, and each move is said. "Where from: not said" marks a step where the document says what the verifier needs and not where it comes from.

**Step 1. The bytes, opened** (the frame, §3, Opening, line 144; Text, rules 1 and 7 to 13). The verifier reads the receipt's own bytes. A receipt is "private by default" (line 1086), so it also needs the receipt's content key. It checks, in this order: that the outside is in its shape; that SHA-256 of the locked bytes is the locked hash; that the key opens the locked bytes with the nonce; that the tagged hash `MOR/inside` of what they open to is the inside commitment; and that the inside is deterministic CBOR in its shape, with every text string canonical.

- *not an act*, where the outside or the inside is outside its shape, or nested too deep: the bytes are "outside the shape of an act", and the answer "is said with no layer's name" (lines 144, 198).
- *invalid*, where the locked hash, the key or the commitment do not agree, or a text string is not canonical: "the act's own bytes show that it cannot count as what it claims to be" (lines 100, 197).
- *unchecked*, where the receipt is private and the verifier lacks the key: it "holds the act in part" (line 175).

Where from: not said for the key, for a verifier that is not a recipient. Envelopes says how a key reaches recipients, in a sealed container or by a key delivery (rule 6, line 912). Identity counts "the inclusion proofs and content keys it was handed" among a verifier's inputs (line 698). Neither says where a verifier finds them, and the core "defines no transport" (line 274). The same holds of the receipt itself.

**Step 2. The format** (Money §3, Type 2, lines 1084–1104; the frame, lines 145 and 199). The verifier reads the payload as the receipt's closed map. Fields 0, 1, 4 and 10 are required, and fields 2, 3 and 5 to 9 are never written. Field 0 is a hash, field 1 a byte string, field 4 an `amount`, field 10 one of the three cases of `paid`, fields 11 and 12 hashes, and field 13 a `rail`.

- *not a Money act*, for "a key not listed, without field 0, 1, 4 or 10, with a value of another kind or length, or with a field 10 that is none of the three cases of `paid`" (line 1104): the act's shape holds and the type's format does not (line 199).

**Step 3. The signature and its key** (the frame, line 77; Identity, rules 5 and 7, lines 522 and 541). The verifier reads the signature, the outside's `signer` and `binding`, and the chain act `binding` names, with the home receipts that make it count. It checks that the scheme is 1, that the key is the signing key that chain act set, that the signature is valid over the act id, and that the chain act counts.

- *invalid*, where the scheme is 3 or a hash (line 141), or where the scheme or the key is not what the chain act set, a failure "read before the others" (line 541): the act's own bytes against the act they name.
- *unchecked*, where the binding is not held, or names a rotation that does not count yet, "naming the rotation and the receipts lacking" (line 541).
- *not valid*, where it names a rotation that can no longer count, or the rotation carrying an end or a later one (line 541).

Where from: the chain comes from the signer's homes (Identity, §2, line 335). But the frame says "The first hop to an identity's acts is not the core's" (line 279).

**Step 4. Its place in its line** (the frame, §3, Sequences, lines 151–152; Identity, rules 16 to 18, lines 566–570). The verifier reads `prev`, `position` and `summary`, and the signer's sequence from its first act, against the kept tips of the signer's later rotations.

- *invalid*, where `prev` is missing or has more than one entry (line 151).
- *not valid*, where a rotation left the receipt out or disowned it (Identity, rule 17; Money's row, line 1220).
- *unchecked*, where the line below a kept tip is not rebuilt (line 151; Identity's rows, lines 688 and 692).
- *valid as shown*, as far as this step goes, where its `binding` names the latest chain act, "which no rotation has yet judged" (line 568).

Where from: the signer's homes hold "the acts of its sequences" (line 335), reached by the same first hop.

**Step 5. The two common fields** (the frame, §4, lines 187 and 189; Money §3, line 1064; rule 4). First, `for`, inside field 11, where it is written.

- *shown*, naming the agreement, since what it rests on is Agreements' (lines 187, 202, 1231).
- *not valid*, where the act `for` names is held and does not begin an agreement (line 187).

Second, the route to a text. The receipt reaches its Text act "by `text` where it carries one, and otherwise through the invoice its `answers` names". The invoice reaches its own by its `text`, or through the act its `serves` names, "by that act's own route (Agreements)" (line 1064). So the verifier reads the Text act, or the invoice, and possibly the act of Agreements and its Terms.

- *not valid*, where the receipt carries neither `answers` nor `text`, since it then "reaches no Text act and is not valid" (line 1102), or where a route reaches no Text act. This is the frame's word for it (line 189), though the first case shows from the receipt's own bytes.
- *unchecked*, where the route runs through an act the verifier does not hold, "or holds and cannot open" (line 1064).

Where from: not said for the Text act or the invoice. An agreement's acts are fetched from its keepers where its Terms name them (line 42), which this reading did not follow.

**Step 6. What `paid` names** (rule 5, its last sentences, line 1153; rule 16 for the third case, line 1181). In the numbering, rules 13 and 16 come after rules 6 and 9. This step, which takes in rule 16's third case, and the next, which is rule 13, are moved before them because task 6 "accepts the invoice answered, if any; an amount; and the entry paid, as `paid` names it" (line 1189). The verifier reads the act `paid` names. For case 0, that is a payee pointer and the rail at the given position of its `rails`. For case 1, it is a genesis or a rotation and the entry at the given position of its vault. For case 2, it is the receipt refunded and its refund route.

- *not valid*, where the act is held and "is not of the kind its case says, a chain act that carries no vault declaration, or a position its list does not have" (line 1153), or, for case 2, a receipt refunded that "carries no refund route that counts" (line 1181). These are read from acts beyond the receipt's own bytes, the reason rule 5 gives for not valid.
- *unchecked*, where the act is not held (lines 1153, 1181).

Where from: a chain act comes from the payee's homes. For a payee pointer, not said: Identity's rule 25 lists what a home serves besides the chain (line 586), and a payee pointer is not among them. For a receipt refunded, not said.

**Step 7. What `answers` names** (rule 13, line 1173). The verifier reads the invoice `answers` names.

- *not valid*, where it is a held act that is no invoice.
- *unchecked*, where the invoice is not held, "for everything that rests on the invoice".
- *shown*, where the receipt carries no `answers`: it "states a payment and answers nothing; it is shown so", which the table makes the answer shown (line 1235).

Where from: not said.

**Step 8. The socket: which Module, under which cMIP** (rule 6, line 1157; task 6, line 1189). The verifier reads `rail module`, field 0, and that rail Module's specification. The specification's field 5 names the payment cMIP, field 11 the rail's kind, and field 13 what its proof binds (line 1012). Those fields are Development's, and this reading did not open them.

- *unchecked*, where the verifier "does not implement the rail Module, or the payment cMIP it names", "for the receipt's proof and for everything that rests on it" (line 1157): it lacks a Module or a cMIP (line 200).
- *not valid*, where the receipt's "`rail module` names no rail Module" (line 1163).

Where from: not said. A specification "is found by its fingerprint", and the core keeps no registry (line 237).

**Step 9. The proof** (rules 9 and 10, lines 1163 and 1165). The verifier reads `proof`, field 1, and asks the Module, handing it the invoice and the entry from steps 6 and 7. The Module answers in "the rail's four words", "given with the Module's fingerprint and the trusted party it rests on", and its answer "states the amount moved and the entry reached".

- the Module's valid: "the proof holds", and the verifier goes on.
- the Module's invalid: "the receipt counts for nothing, not valid, shown with the Module's word".
- the Module's pending or unknown: "the receipt is unchecked, the Module's word named".
- *not valid*, where the receipt's `amount` "is not the amount the Module's answer states, in value or in unit".

Rule 10 adds a duty: where the rail's proof rests on a trusted party, "a verifier MUST carry the name with every answer that rests on the proof". Where from: the trusted party's confirmation travels inside the proof, in the Module's form. Where the Module's code comes from is not said.

**Step 10. Who is paid** (rule 5 (a) to (c), line 1153, with rules 1 to 3; tasks 16 and 17, lines 1190–1191). This step comes after step 9 because (a) reads "the entry the rail Module's answer states as paid (rule 9)".

- (a) reads `rail module`, the entry `paid` names and the Module's stated entry, and, for a vault entry, the entry's unit against the receipt's: *not valid* on failure.
- (b) reads the pointer or vault declaration `paid` names, "the payee", and the payee's pointer line and identity chain, to see that the entry was "counted by rules 1 and 2 as the chain stood for that payment". Its answers:
  - *not valid* on failure.
  - *not shown* where "the acts held do not order the payment against a later payee pointer, or a rotation that changed the vault or left the pointer out", "the order named as the reason". The rail's proof is "what would show it", and "no anchoring".
  - *shown*, where the payee is an agreement, "on whether it is the agreement's own".
  - "two facts" and no word, where a rotation left out or disowned the pointer or the entry. The table writes shown (line 1233).
- (c) reads the payee's routing declaration and asks task 16 "from the bytes the payer sees", or takes the flow by default: *not valid* where the entry is not "the one rule 3 gives"; *unchecked* where the verifier does not hold the routing cMIP (line 1149).
- Custody: "Which receipt counts after a change of the chain key, for a vault, is task 17's answer". The answer is *unchecked* where the custody cMIP is not held. Where the chain holds no custody declaration, "this part states both facts", with no word.

Why not valid here and not invalid: "since each is read from acts beyond the receipt's own bytes (the frame, §5)" (line 1153). Where from: the payee's chain comes from its homes. Its later pointers: not said. The routing and custody cMIPs are found by fingerprint: not said where. And for "the payee" itself, the document does not say from which field it is read (the last part, item 12).

**Step 11. Which side brought it in** (rules 11 and 12, lines 1167–1171). The verifier reads the receipt's signer against the `payee` and the `payer` of the invoice it answers, or its `for` where the payer is an agreement. It also reads any other receipt of the same payment, since "the rail Module says which payment a proof is".

- *not valid*, for three receipts: one that states otherwise than the proof on what field 13 says the proof binds; the payee's receipt where it contradicts the payer's on a purpose the proof does not bind; and one whose amount is not the Module's.
- *shown*, for the payee's contrary receipt, "shown beside it" (the table, line 1234).
- *not shown*, for the purpose where no receipt is the payer's or two of the payer's disagree: the verifier lacks nothing and the acts do not establish it (line 201).

Where from: other receipts of the same payment, not said.

**Step 12. A refund route** (rule 16, line 1181), where field 13 is written. The verifier reads the signer against the invoice's `payer`.

- *shown*, counting for nothing, where the receipt is not the payer's, or where the payment "has no payer in MOR" (rule 12).

**Step 13. The answer.** Where every step passes, the receipt is *valid*, the frame's word for an act that "passes every check the core makes from bytes" (line 195). Money's table has no row for it (part 5). That answer rests on which pointer counts, which is "answered as shown" (lines 1143, 1241). A valid receipt that answers an invoice settles it only when the payee's invoice end names it in `settled by` and it moved at least the invoice's amount, in the invoice's unit (rule 15, line 1179).

## 3. The bytes, written out

Money's §3 gives the payloads. The act around a payload is the frame's §3, on which Money's §3 leans ("A public act", "Private by default", lines 1068 and 1086), so it is written out once first. The example has two identities, a payee P and a payer Q:

- P publishes a payee pointer PP.
- P sends Q an invoice I that serves S, an act of Agreements.
- Q pays on PP's first rail and brings in the receipt R1, naming a refund route.
- P pays a refund to that route and brings in R2.

"Outside the format" below means what puts the bytes outside: for the act's shape, the answer is *not an act*; for a payload, *not a Money act*. Faults that leave the bytes in their format (*invalid* or *not valid*) are named beside, and where one comes from §4 rather than §3, that is said.

**The act around every payload** (lines 94–146).

- An array of three items, `[ outside, locked, signature ]`.
- The outside, a map with integer keys:
  - 0 `signer`, a hash;
  - 1 `binding`, a hash, the chain act that bound the signing key;
  - 2 inside commitment, a hash, tag `MOR/inside`, over the encoded inside;
  - 3 locked hash, a hash, plain SHA-256 of the locked bytes;
  - 4 nonce, a byte string of 24 bytes;
  - 5 content key, 32 bytes, on a public act only;
  - 6 `to`, a non-empty array of hashes, where the signer names recipients.

  Fields 2, 3 and 4 are required (line 108). Fields 0 and 1 are carried by every everyday act (line 332).
- The locked bytes, a byte string: the encoded inside, locked by XChaCha20-Poly1305 with the content key and the nonce, then its 16-byte tag (line 120).
- The signature, `[ 1, key, sig ]`: scheme 1, a 32-byte x-only key, and a 64-byte BIP-340 signature over the act id (lines 77, 141, 361).
- The inside, a map:
  - 0 `spec`, here `MONEY`;
  - 1 `type`;
  - 2 `prev`, an array of no hash or one;
  - 4 `payload`, the map given for each act below;
  - 5 `position`, an unsigned integer;
  - 6 `summary`, a hash;
  - 10 `salt`, 16 bytes;
  - optionally 3 `objects`, 8 `refs`, 9 `hint` and 11 `for`; 7 is never written.

  Fields 0, 1, 4 and 10 are required (line 122), and 2, 5 and 6 are required by Sequences on every act outside an identity chain (line 151).

These put bytes outside the shape, answered *not an act* (lines 94–98, 144):

- bytes that are not one deterministic CBOR item;
- a key not listed, a required key missing, or a key that is not an unsigned integer;
- a value of the wrong kind or length;
- a tag, a float or a simple value where the field does not say `any`;
- nesting past 128 levels.

A `prev` with more than one entry, or none written, is *invalid* (line 151). In a payload, a key the type does not list, a required key missing, or a value of the wrong kind or length is *not a Money act* (lines 145, 1032). A hash is a byte string of exactly 32 bytes (lines 96, 99). An absent field is not written, and is never written as `null` (line 97). What a missing `signer` or `binding` is on an act of Money is not said (the last part, item 1).

**PP, a payee pointer with two rails** (type 0, lines 1066–1082), signed by P.

- Outside: field 0 is P; field 1 is the chain act of P that bound its signing key. Field 5 is present, since "a private one is invalid" (line 1068). No `to`.
- Inside: `type` 0. No `for`, P being an identity. Money reads nothing in `objects`, `refs` or `hint` (line 1063).
- Field 0, `payee`, a hash: P. Outside the format if absent or not 32 bytes. *Invalid*, by rule 1 and not by §3, if it is not the signer (line 1143).
- Field 1, `version`, a `uint`: 1. Outside the format if absent or not an unsigned integer. *Invalid* if 0 (line 1080).
- Field 2, `previous`: not written, this being version 1. At version 2 or later it is a hash. Written at version 1, or missing at a later version, it makes the pointer *invalid*, not outside the format, since line 1082 does not count field 2 among the fields whose absence is outside the format (lines 1076, 1080, 1082).
- Field 3, `rails`, `[+ rail]`: `[ [ M1, A1 ], [ M2, A2 ] ]`, each rail exactly two items, a hash and a byte string (line 1053). Outside the format if absent, empty, not an array, holding an item not of that form, or holding one rail twice (lines 1053, 1082).
- Field 4, `text`, a hash: T1, the Text act, made before the pointer (line 189). Outside the format if absent or not 32 bytes.
- Any other key: outside the format.

Not filled: `MONEY`. M1 and M2, the fingerprints of rail Modules, which are Development's specifications. A1 and A2, "the rail's own data that only that rail Module reads" (line 1053).

**R1, a receipt that pays the first rail** (type 2, lines 1084–1104). Q signs it: Q is the payer I names, so its refund route counts (rules 11 and 16).

- Outside: field 0 is Q, field 1 Q's binding. No field 5, a receipt being "private by default" (line 1086); its key reaches its recipients with it in sealed containers (Envelopes, rule 6, line 912). Field 6, `to`, is `[ P ]`; no answer rests on it (line 177).
- Inside: `type` 2. No `for`.
- Field 0, `rail module`, a hash: M1, the rail Module at position 0 of PP's `rails`. Outside the format if absent or not 32 bytes. *Not valid* if it is not the Module of the entry `paid` names (rule 5(a)), or if it names no rail Module (rule 9).
- Field 1, `proof`, a `bstr`. Outside the format if absent or not a byte string.
- Fields 2, 3 and 5 to 9: not written; outside the format if written (lines 1094, 1096).
- Field 4, `amount`, `[ U, v ]`: exactly two items, a hash (the unit's act id) and an unsigned integer (line 1052). Outside the format if absent or of another form. *Not valid* if it is not the amount the Module's answer states, in value or in unit (rule 9).
- Field 10, `paid`: `[ 0, PP, 0 ]`, the first case: the pointer, and the position of its first rail, counted from 0 (line 1055). Outside the format if absent, or "none of the three cases" (line 1104): a first item other than 0, 1 or 2; a case 0 or 1 without exactly three items; a case 2 without exactly two; a hash not 32 bytes; a position not an unsigned integer. *Not valid* if PP is held and is not a payee pointer, or has no rail at position 0 (rule 5).
- Field 11, `answers`, a hash: I. Outside the format if not 32 bytes. *Not valid* if I is held and is no invoice; *unchecked* if it is not held (rule 13).
- Field 12, `text`: not written, since R1 reaches a Text act through I (line 1064). Were fields 11 and 12 both absent, the receipt would be *not valid*, not outside the format (line 1102).
- Field 13, `refund route`, a `rail`: `[ M3, A3 ]`, exactly two items. Outside the format if of another form.

Not filled: `MONEY`. M1, which is read from PP. The `proof`, "in the form the payment cMIP and that rail Module define" (line 1093). U. v, "the one the rail Module's answer states" (line 1095). M3 and A3.

**I, an invoice to Q, served by S** (type 6, lines 1106–1122), signed by P.

- Outside: field 0 is P. No field 5, the invoice being "private by default" (line 1108). Field 6, `to`, is `[ Q ]`.
- Inside: `type` 6. No `for`.
- Field 0, `payee`, a hash: P. Outside the format if absent or not 32 bytes. *Invalid*, by rule 7, if it is not the signer (line 1159).
- Field 1, `amount`, `[ U, a ]`. Outside the format if absent or of another form.
- Field 2, `payer`, a hash: Q. Outside the format if not 32 bytes. Nothing in Money checks what it names, and "nothing else of this part rests on it" (line 1161).
- Field 3, `serves`, a hash: S, "the act of Agreements that makes this invoice due" (line 1117). Outside the format if not 32 bytes. *Shown*, naming S; *unchecked* where S is not held (rule 8).
- Field 4, `text`: not written. I reaches a Text act through S, "by that act's own route (Agreements)" (line 1064): a Statement reaches it through the Terms its `terms` names, and Terms by `body` (line 1300).

Not filled: `MONEY`, U and a. Also not filled: which act of Agreements "makes this invoice due" (line 1117). Money names no type or kind for it, and its comparison line reads it as Terms or "an act made within Terms" (line 1258).

**R2, the refund receipt** (type 2). P signs it here, having paid the refund; either side may bring the proof in (rule 11).

- Outside: field 0 is P. No field 5. Field 6, `to`, is `[ Q ]`.
- Field 0, `rail module`: M3, the Module of R1's refund route.
- Field 1, `proof`: the proof of the refund on M3's rail.
- Field 4, `amount`, `[ U2, r ]`: the unit and the value the Module's answer states. Money sets no tie between U2 and U.
- Field 10, `paid`: `[ 2, R1 ]`, the third case, exactly two items. Outside the format with a third item. *Not valid* if R1 is held and "carries no refund route that counts"; *unchecked* if R1 is not held (rule 16).
- Field 11, `answers`: not written here. The refund receipt "MAY answer an invoice whose `serves` names the act of Agreements that makes the refund due" (line 1181).
- Field 12, `text`: T2, which R2 needs, since it answers no invoice (line 1102).
- Field 13: not written. A refund route counts only in the payer's receipt, and a receipt that answers no invoice "has no payer in MOR" (lines 1170, 1181).

Not filled: as for R1, the proof, U2 and r. Also, for (a), whether M3 must be the route's Module: rule 16's "conditions (a) and (b) are met by the route" (line 1181) does not say (part 6, the fifth sentence).

**A vault with one entry** (lines 1033–1049). This is a declaration in P's genesis at field 4 or in a rotation at field 8 (Identity, lines 392 and 411), signed with the chain key.

- `[ MONEY, 0, [ [ U, M4, S4 ] ] ]`. This is Identity's `declaration = [ spec: hash, kind: uint, value: any / null ]` (line 373). Its value is Money's `entries`, "one of these forms itself, with no map around it" (line 1048), and its one entry is a `vault-entry`, `[ unit: hash, module: hash, source: bstr ]` (line 1054).
- Outside its form: "a value that is not a list, a list of no entry, a list with an entry twice, or an entry that is not exactly a hash, a hash and a byte string" (line 1049). Such a declaration is "read as none". From that chain act on, the payee has no vault, and "this part faults nothing in" the chain act (line 1048). `null` in the value's place removes the vault. One fault is the chain act's own: the pair `MONEY`, 0 written twice in one chain act puts that chain act outside Identity's format (line 373).

Not filled: `MONEY`, U and M4. S4, the source, "in the rail Module's own form" (line 1054).

**A routing declaration** (lines 1039, 1044, 1049).

- `[ MONEY, 2, [ C, params ] ]`: C is a hash, the cMIP that fills task 16. `params` is any value, `null` for a cMIP that takes none. The value is exactly two items.
- Outside its form: "a value that is not exactly two items, or whose first is not a hash"; "what the parameters hold is never outside the form, since only the cMIP reads them" (line 1049). Such a declaration is read as none, as the vault is.

Not filled: C, and the parameters only C reads. One consequence: with no routing declaration, the default is the flow (rule 3), so a receipt to the vault entry above would fail rule 5(c). The vault is reached only where C answers with it.

**Every field or value whose form this reading could not fill:**

- `MONEY`, "fixed at the freeze" by Development's recipe (lines 283, 1195).
- The unit's act id and its smallest part, which are Development's (line 1016).
- Every rail Module's fingerprint, and its fields 5, 11 and 13, which are Development's.
- A rail's `address`, a receipt's `proof` and a vault entry's `source`, each in the rail Module's form (lines 1053, 1093, 1054).
- A receipt's value, which is the Module's answer's (line 1095).
- The routing cMIP and its parameters.
- Whether a payment on a rail carries a payment commitment, and over what: "the payment cMIP's and its rail Modules'" (line 1197).
- The act of Agreements an invoice serves, whose type or kind Money does not give (line 1117).

## 4. Agreements at Money's edge

**What an act of Money made for an agreement is.** It is a payee pointer, an invoice, a receipt or an invoice end that carries `for`, the frame's common field at inside field 11. `for` names the agreement's root, "the act id of the Terms act that begins it" (lines 187, 1272). In rule 4's words, "the act carries `for` naming the agreement, and nothing more of it" (line 1151). A payee pointer or an invoice so made "names in `payee` that agreement's root, and one that carries `for` and whose `payee` is not the root `for` names is invalid" (line 1151). A pointer made for an agreement "carries in `for` the root its `payee` names" (line 1063). Agreements' own opening stands over all of it: "Agreements is not to be used bare. What an agreement does is always a cMIP's answer." (line 1264).

**Who signs it.** It is signed by "whoever acts for the agreement" (line 1151). In Agreements' word, that is a delegate, "whoever makes an act for an agreement, under a power" (line 1280). The delegate signs with their own key, since "a person's acts are signed by that person's own keys, whatever any Terms say" (line 187). Money checks only that the bytes agree with themselves:

- for a pointer, that `payee` is its signer "or, where the pointer carries `for`, the root `for` names" (rule 1);
- for an invoice, that one "whose `for` names the root its `payee` names is not invalid for its signer" (rule 7);
- for an invoice end, that one "made for the invoice's agreement by another signer is shown" (rule 14);
- for a receipt, that it is signed by the payee or the payer, "a side that is an agreement making it for the agreement" (rule 11).

Money never checks that the signer may act.

**What Money answers of it.** In rule 4's words, "this part answers from its own facts, who signed, the amount, the entry paid and whether a receipt meets an amount, and answers shown for the rest, naming the agreement: settled, closed or invalid in an agreement's name is never this part's alone" (line 1151). For an invoice made for an agreement, "settled or not settled is computed from this part's facts, and whether it counts in the agreement's name is shown, naming the agreement" (line 1179). For a receipt to an agreement, rule 5(b) "reads that the pointer names the agreement and is made for it, and answers shown on whether it is the agreement's own" (line 1153).

**What it leaves to Agreements.** Whether the act counts in the agreement's name, "through the power its Terms give (the frame, §4; task 20)" (line 1151). Agreements' rule 5.5.1(b) says when (line 1495):

- the act counts "where that agreement's Terms are complete and not dissolved (rule 5.4), and a power of those Terms, of the act's sort, answers valid";
- of an act of another layer, the verifier "MUST leave that layer's own answer beside it, marked as that layer's";
- "Where the Terms give no power of that sort, … an act of another layer is not valid";
- "Of two acts of another layer, of one type, made for one agreement, which counts in its name is the power's cMIP's answer; where both count, both are shown, and no rule of this part chooses".

The sort of a power over an act of Money is a pair, the layer's specification and the act type, and such a power is "for every act of that type made for this agreement" (lines 1343, 1387). Money also leaves to the agreement:

- where a payment to it lands, "set by the rules that agreement designs, through its Terms and the cMIPs they name: this part specifies no single way" (line 1151);
- what stands in place of the three declarations, which is "its Terms'" (line 1151);
- who writes its first pointer, "the power's answer (Agreements, 5.5.1)" (line 1151);
- whether anything is owed under an invoice, task 18 (rule 8, line 1161);
- whether an invoice end may close an invoice "with no transaction", which is "a condition of the agreement the invoice serves" (rule 14, line 1177).

One thing does not fit the frame's direction. Money's purpose says "An act of Money is checked by this part, by Envelopes', Text's, Identity's and Agreements' and by the frame, and by nothing else", and what it reads of Agreements is "which of an agreement's pointers count in its name and how a fork of them is resolved (rule 4), and the act an invoice serves and whether anything is owed under it (rule 8; task 18)" (line 1006). Rule 4 ends "This part shows such pointers and takes Agreements' answer" (line 1151). The frame says a layer checks an act "by nothing above", and "Of what rests on a layer above, it answers shown" (line 62). Money's purpose says that too: "Of what rests on an agreement, this part answers shown" (line 1006). But to be checked by Agreements' rules, and to take Agreements' answer, is more than to show it. This reading cannot tell which holds (the last part, item 2).

**When `payer` names an agreement.** The payer is then "the agreement by its root" (line 1011; field 2, line 1116). The payer's receipt is one "made for that agreement (rule 4), Agreements deciding whether it counts in its name" (rule 11, line 1167), and "which receipt is the payer's is told by its signer, or by its `for` where the payer is an agreement" (rule 12, line 1170). So what the payer's receipt alone does passes to a receipt that someone makes for that agreement:

- it decides the purpose where the proof does not bind it (rule 11);
- it is the one receipt in which a refund route counts (rule 16);
- it alone "shows that the money arrived" where the payee brought in no receipt (rule 11).

Two things this reading could not settle. First, a refund to an agreement is bounded, if at all, by "the payer's routing cMIP's (task 16)" (line 1181), but "the three declarations are an identity's" (line 1151), so an agreement has no routing declaration to name that cMIP. Second, Agreements' task 18, to which rule 8 points, says "the payer is the identity the invoice names in `to` (Money, §2 and rule 12)" (line 1593). Money names the payer in the invoice's field 2, `payer`, an identity or an agreement (lines 1011, 1116, 1170). The two texts disagree; this reading reports it and does not resolve it.

**When an agreement's payee pointer forks.** For an identity, a fork of its pointer line is displayed to it and "the payee's rotation resolves it" (rule 1, line 1143; the frame, line 164). An agreement is no identity: it has no identity chain, and so no rotation of its own. Rule 4 gives the other way (line 1151): "a fork among pointers that so count is the agreement's to resolve, by a resolve made for it (Agreements, 5.7.2 and 5.7.4): the pointer the resolve continues counts from the resolve on, the other tips are set aside, and with no resolve no pointer counts from the fork (rule 1)". Agreements' rule 5.7.2 names this fork (line 1511): "The third is of a line of acts of another layer made for the agreement, a payee pointer line among them (Money, rule 4): two such acts that count in the agreement's name (rule 5.5.1) and name the same `previous` are a fork of that line; one that does not count is no tip." It goes on: "An act not at the keepers is no tip (rule 5.9.2); an act not anchored where the Terms name a record is no tip, and two anchored acts are no fork (rule 5.9.5)." Rule 5.7.4 says such a fork "is resolved only through such a power", a power of sort `resolves`; "with none, the fork stands, and what that means for the line is its layer's (Money, rule 4)" (line 1515). Read together, these say three things:

- a pointer made by someone without the power makes no fork;
- under Terms that give no `resolves` power, no pointer counts from a fork on, and neither text gives another way out;
- under Terms that name a record, two anchored pointers are "no fork". Money's row on forks (line 1238) does not say this, and neither text says what counts then (the last part, item 11).

This reading did not follow rules 5.9 or 5.12.

## 5. The answers table against the rules

**Rows whose rule says another word, or no word.**

1. "shown | a receipt to a pointer that was left out or disowned | rule 5" (line 1233). Rule 5 gives no word: the receipt "states two facts … and this part states both and no more: it neither counts the receipt toward anything nor answers not valid for the disowning" (line 1153). The row also says "a pointer" where the rule says "a payee pointer act, or a vault entry".
2. "shown | the payee's contrary receipt beside the payer's | rule 11" (line 1234). Rule 11's word for that receipt is not valid: it "is not valid and is shown beside it" (line 1167), as the row at line 1217 also gives. The rule's "shown" is what a client displays, and the table makes it a second answer for the same receipt.
3. "shown | a receipt answering no invoice | rule 13" (line 1235). Rule 13 says the receipt "states a payment and answers nothing; it is shown so" (line 1173), that is, displayed so. The rule does not give the receipt's own answer, which by the other rules may be valid.
4. "unchecked | whatever rests on any of these | the frame, §5, unchecked" (line 1228), beside "settled and not settled | of an invoice, as rule 15 says" (line 1240). Rule 15 answers not settled, not unchecked, where an invoice end names "a receipt the verifier does not hold, or one whose proof is unchecked" (line 1179). The frame makes the first unchecked (line 200), and the rows at lines 1222 and 1224 make the second unchecked. The frame also says "An answer that depends on an unchecked answer is unchecked" (line 200), and that an act not held "never becomes a yes, and never a no" (line 90).
5. "fork | two payee pointer acts naming one `previous`, or two of version 1 | rule 1" (line 1238). Rule 1 itself says "unforked" and "A client displays a fork of the line". For pointers made for an agreement, rule 4 counts only pointers "that so count", and Agreements makes "one that does not count … no tip" and "two anchored acts … no fork" (line 1511). The row carries neither.
6. "fork | two invoice ends closing one invoice | rule 14" (line 1239). The rule says so ("are a fork, shown", line 1177), but its fork is not the frame's (third list, item 2).

**Rules whose answer has no row.**

1. Not a Money act: the four formats, and the forms of `rails` and of a vault's list (lines 1032, 1053, 1082, 1104, 1122, 1137). Identity's and Text's tables have that row for their layer (lines 680, 802); Money's has none.
2. Valid: there is no row for a valid payee pointer, invoice, receipt or invoice end, though rule 15 asks for "a receipt that is valid under rules 5, 9 and 11" (line 1179) and Text's table has such a row (line 798).
3. Rule 14: "an invoice end by anyone else closes nothing" (line 1177). No word, and no row.
4. Rule 5 on custody: "where the chain holds none, the socket asks nothing, and this part states both facts" (line 1153, and again in §6, line 1200). No word and no row, though the frame says a verifier "MUST give one of these words and no other" (line 193).
5. Rule 16's receipt refunded, "where it is not held, unchecked (rule 5)" (line 1181). The row of acts named and not held (line 1225) lists "the invoice, the pointer act or the chain act", and no receipt.
6. Rule 11: "the payer's receipt alone shows that the money arrived" (line 1167). No row, and no word is said.
7. The frame's `for`: "where the act `for` names is held and is not one that begins an agreement, the act is not valid" (line 187). Money's table carries `for` only as shown (line 1231).
8. Rule 4: "with no resolve no pointer counts from the fork" (line 1151). No row says what is answered of the tips: shown (line 1237), fork (line 1238), or not valid.
9. A route to a text through an act not held (line 1064). The row at line 1227 names only "a route through an act held and not opened". An invoice not held and an act served not held have rows (lines 1225, 1226). A Text act named at `text` and not held falls to the frame's unchecked, with no row of Money's.

**Words Money uses that the frame's §5 does not list, or uses otherwise.**

1. "closed" (lines 1023, 1151, 1177). It is not on the frame's list, and §2 says it "is no third answer beside settled and not settled". Yet rule 4 counts "settled, closed or invalid in an agreement's name" together, and rule 14 gives "closed and not settled".
2. "fork", of two invoice ends closing one invoice (lines 1177, 1179, 1239). The frame's fork is two acts naming the same predecessor in one line (lines 88, 203), and the frame's five kinds of line (line 87) do not include `closes`. Nothing says what shared act the two tips have, or what resolves them. Rule 15 gives "this rule's answer for each, beside the fork, and no invoice end wins".
3. "shown" as display, beside "shown" as the frame's answer (lines 1151, 1153, 1159, 1161, 1179). The display uses:
   - "shown with the Module's word" (line 1163);
   - "is shown beside it" (line 1167);
   - "it is shown so" (line 1173);
   - "a fork, shown" (line 1177);
   - "is shown and counts for nothing" (line 1181).

   The table turns three of the display uses into answers (lines 1234–1236).
4. The rail's four words, "valid, invalid, pending or unknown" (lines 1014, 1163). Money keeps them apart as the frame asks (line 219), but two of them are frame words with other meanings here: the Module's invalid gives the frame's not valid (line 1163), not invalid.
5. "counts for nothing" (lines 1153, 1163, 1181). The frame says it of an invalid act (line 197). Money says it of receipts that are not valid, and of a refund route.
6. "a dispute for people to settle" (line 1146). The frame's disputed is "an answer of Agreements only" (line 204). Money gives no such answer, as it should, but the stated cost reads as one.

## 6. The five sentences understood least

**1. Line 1149.** "A verifier MUST take the routing answer as task 16 gives it (§5), one entry of the payee's pointer or vault, from the bytes the payer sees; where the payee's chain holds no routing declaration, the socket is empty and the answer is the flow, by default: the counting payee pointer's `rails`, in their order of preference."

- Taken to mean: with no routing declaration, any rail of the counting pointer is an entry rule 3 gives. The order of preference guides the payer's client, so a receipt to the second rail passes rule 5(c).
- Could also mean: the default, like task 16, gives one entry, the first rail in order of preference, so that a receipt to any other rail fails (c) and is not valid. Or it could mean the first rail the payer could use, which no verifier can know.

On every reading, a receipt to a vault entry fails (c) under the default.

**2. Line 1153.** "Which receipt counts after a change of the chain key, for a vault, is task 17's answer, through the custody declaration (§5); where the chain holds none, the socket asks nothing, and this part states both facts; a verifier that does not hold the cMIP the custody declaration names answers unchecked for the receipt."

- Taken to mean: when a rotation replaces the vault, the custody cMIP judges a receipt naming an entry of the old vault. With no custody declaration, the verifier states the payment and the replacement and gives no verdict; §6 repeats this (line 1200).
- Could also mean several other things. "Which receipt counts" may choose among several receipts, of one payment, or to the old entries and the new. The words "a change of the chain key" may mean every rotation, since each reveals and replaces the chain key (Identity, line 326), or only one made after the chain key was lost or taken. And "both facts" may be the payment and the change, or the two receipts.

**3. Line 1153.** "Where `paid` names a payee pointer act, or a vault entry, that a rotation left out or disowned (Identity, rule 17), the receipt states two facts, the payment the rail Module proves and the standing of the pointer or the entry as Identity gives it, and this part states both and no more: it neither counts the receipt toward anything nor answers not valid for the disowning; the invoice it answers stays not settled without the payee's invoice end (rule 15), and what rests on it under an agreement is Agreements'."

- Taken to mean: for a pointer, what it says. For a vault entry, an entry of a vault declaration that a later rotation replaced or removed. Identity's rule 17 leaves out and disowns acts of sequences (line 568), and a vault entry stands in a chain act, which no rotation leaves out.
- Could also mean: a vault declared in a rotation that lost to a competing rotation, which is "not valid" by Identity's rule 30 (line 598). Or a vault in a rotation that an escape endorsement abandoned (line 639). Or nothing for a vault at all, the words "or a vault entry" being carried over from the pointer.

**4. Line 1167**, within rule 11's procedure. "… on the purpose where the proof does not bind it, the payer's receipt decides, and the payee's contrary receipt is not valid and is shown beside it; where no receipt is the payer's, the invoice naming no `payer`, the purpose is not shown, and no refund route counts (rule 16) …"

- Taken to mean: each receipt's side is read from the invoice that receipt answers (rule 11's second sentence). Where the payer so read signed one of the two receipts, that receipt's `answers` is the purpose.
- Could also mean: the two receipts are read against one invoice. But where they disagree on purpose, they answer different invoices, which may name different payers, or none. Then "the payer's receipt" and "the invoice naming no `payer`" name no single invoice: a receipt could be the payer's by its own invoice and not by the other's.

**5. Line 1181.** "A payment to a refund route is read by rule 5 as if the payer had named the route as its own entry, the payer standing, for the refund, as payee of the refund: conditions (a) and (b) are met by the route, and (c) does not apply, the routing answer of rule 3 not bounding it; whether anything bounds it is the payer's routing cMIP's (task 16)."

- Taken to mean: the route stands where an entry would. Condition (a) is still checked against it: the refund receipt's `rail module` must be the route's Module, and the Module's stated entry must be the route. Condition (b) holds because the route is in the payer's own receipt. Condition (c) is not asked.
- Could also mean: (a) and (b) count as met without any check once `paid` names a receipt with a counting route, so that a refund receipt on any rail passes. And "whether anything bounds it" could mean that the payer's routing cMIP may refuse a refund route, or that it may name where a refund lands instead.

## What could not be answered from the document

Each item is a question the text would have to answer for a verifier to be written from it, with the line where the gap is. Questions that turn on Development, which this reading did not open, are not counted here: a rail Module's fields 5, 11 and 13, how a specification is known to be a rail Module, and a unit's smallest part.

1. **A missing `signer` or `binding`.** The outside requires fields 2, 3 and 4 (line 108). The table puts field 0 on "every act but the one that begins an identity" and field 1 "as Identity says" (lines 112–113), and Identity makes such a departure invalid for its own acts (line 377). For an act of Money, is a missing `signer` or `binding` outside the shape, so not an act, or invalid?
2. **The direction.** Does Money's answer on which of an agreement's pointers counts, and so rule 5(b) for a receipt to it, wait on Agreements' answer? Rule 4 says Money "takes Agreements' answer" (line 1151), and Money's purpose says "An act of Money is checked by this part, by Envelopes', Text's, Identity's and Agreements' and by the frame" (line 1006). Or is the answer only shown, as the frame's direction says: "by nothing above", and "Of what rests on a layer above, it answers shown" (line 62)? Money's purpose says that too: "Of what rests on an agreement, this part answers shown" (line 1006).
3. **The previous hop.** What is "the previous hop", which a rail Module's field 13 may say its proof binds (line 1012), and what does a verifier do with it? No other sentence of Money names it.
4. **Fields that name a held act of the wrong kind.** What is answered in these cases? Money says it only of `answers`, `closes` and `paid` (lines 1153, 1173, 1177).
   - `text` names a held act that is no Text act (lines 1078, 1099, 1118).
   - `serves` names a held act that is no act of Agreements (line 1117; rule 8).
   - A pointer's `previous` names a held act that is not the payee's earlier pointer, or one whose version is not one less (lines 1076, 1080, 1143).
   - `settled by` names a held act that is no receipt (lines 1133, 1179).
5. **Order and precedence.** In what order does a verifier run Money's checks? And which answer does it give where a receipt fails one check, which gives not valid, while another check is unchecked? For instance, rule 5(b) may fail while the rail Module is not implemented, which rule 6 makes unchecked "for everything that rests on it" (line 1157). Money gives no order (lines 1139–1181). Identity gives one (line 522), and Agreements gives "One fault, one rule" (line 1436).
6. **The last pointer before a fork.** Where a payee's pointer line forks, does the pointer before the fork still count for rule 5(b) and (c)? The frame says "none counts from there; a client uses the last act before the fork" (line 164), and rule 1 counts "the latest act of that line while it is unbroken and unforked" (line 1143).
7. **A payment made through an agreement.** Take a payment to an identity whose invoice serves an act of Agreements. Which answer gives the entry for rule 5(c): the payee's routing cMIP, whose task 16 reads "the invoice and what it serves" (line 1190), or "that agreement's Terms and the cMIPs they name", where rule 2 says "A payment made through an agreement goes" (line 1145)? And what makes a payment "made through an agreement"?
8. **The default entry.** With no routing declaration, does rule 5(c) accept any rail of the counting pointer, or only the first "in their order of preference" (line 1149)? Task 16 "produces one entry" (line 1190), and (c) asks for "the one rule 3 gives" (line 1153).
9. **Condition (c) for an agreement.** How is rule 5(c) checked for a payee that is an agreement? Rule 3 sends it to rule 4 (line 1149), and rule 4 says "this part specifies no single way" (line 1151). Is (c) shown, skipped, or asked of a cMIP the Terms name, and under which task?
10. **After a resolve.** Rule 4 says "the pointer the resolve continues counts from the resolve on" (line 1151). This leaves three questions:
    - How is a payment ordered against the resolve, which is an act of Agreements?
    - What does rule 5(b) give for a payment made to a tip while the fork stood?
    - What does the next pointer name in `previous` after the resolve: the continued tip, or the resolve, as Agreements allows within a signer's line (line 1515)?
11. **Anchored pointers.** Where an agreement's Terms name a record, Agreements says "two anchored acts are no fork" (line 1511). Money's rule 1 and its row (line 1238) read two pointers naming one `previous` as a fork, and no answer of Money may rest on an anchoring (rule 5, line 1153; the frame, line 170). Which of two such pointers counts?
12. **The payee of a receipt.** Against which "payee" does rule 5(b) check the pointer or vault that `paid` names (line 1153)? A receipt has no `payee` field. Is it the `payee` of the invoice `answers` names? Is it what the proof binds, where field 13 says the proof binds the payee (rule 11)? Or, for a receipt answering no invoice, is it simply whoever `paid` names?
13. **The forms rule 5 compares.** Several forms are not given (lines 1153, 1163, 1165, 1167, 1190):
    - In what form does a rail Module's answer state "the entry reached" (an address, a position, an address derived from a vault source), so that a verifier can compare it with `paid` (rule 5(a))?
    - In what form does it say which payment a proof is, so that a verifier can compare it with another receipt (rule 11)?
    - In what form does task 16 give "one entry" for (c)?
    - In what form is a trusted party named, a name a verifier "MUST carry … with every answer that rests on the proof" (line 1165)?
14. **Ordering by the proof.** Rule 5 says the order of a payment against a later pointer or a rotation is shown by "the rail Module's answer under task 6 (rule 9)" (line 1153). Neither rule 9 (line 1163) nor task 6 (line 1189) says that the Module's answer states any order against an act of MOR. What in the answer does, and in what form?
15. **A vault entry left out.** What makes "a vault entry, that a rotation left out or disowned (Identity, rule 17)" (line 1153)? Rule 17 reaches acts of sequences, and a vault entry stands in a chain act (part 6, the third sentence).
16. **No custody declaration.** What does a verifier answer of a receipt to a vault entry the chain has since replaced, where the chain holds no custody declaration (lines 1153, 1200)? Money's §6 says "this part states both facts and decides nothing", which gives no word, and a verifier "MUST give one of these words" (line 193). May such a receipt settle an invoice?
17. **A change of the chain key.** When is task 17 asked: after every rotation, each of which reveals and replaces the chain key (line 326), only after one that changes the vault, or only after one made because the chain key was lost? And how does its answer sit beside rule 5(b), which already asks whether the vault entry counted "as the chain stood for that payment" (lines 1153, 1191)?
18. **A receipt to an agreement's pointer.** Rule 5(b) answers shown "on whether it is the agreement's own" (line 1153). Is such a receipt then "valid under rules 5, 9 and 11" for rule 15 (line 1179), so that Money's facts can ever settle an invoice made for an agreement?
19. **A receipt neither side brought in.** Rule 11's first sentence reads "A receipt is signed by whoever brings the proof in, the payee or the payer" (line 1167). Rule 12's stated cost says "anyone holding a push rail's public proof can bring it in as a receipt" (line 1171). Is a receipt signed by a third party valid, and can it settle an invoice?
20. **Whose payer.** Two receipts of one payment may answer different invoices, naming different payers or none. Whose `payer` then decides which receipt is "the payer's", and which invoice is "the invoice naming no `payer`" (line 1167; part 6, the fourth sentence)?
21. **A receipt made for an agreement as a side.** Is a receipt made for the payer agreement or the payee agreement that side's receipt, for rules 11 and 16, on its `for` alone? Or only once Agreements answers that it counts in the agreement's name (lines 1167, 1170, 1181)?
22. **An invoice end by anyone else.** What word does a verifier give of an invoice end signed neither by the invoice's signer nor for the invoice's agreement, which "closes nothing" (line 1177): invalid, not valid, or valid and closing nothing?
23. **Two invoice ends.** Two invoice ends may close one invoice and answer differently, one settling it and one not. What single answer does a verifier give of the invoice, when rule 15 gives "this rule's answer for each, beside the fork, and no invoice end wins" (line 1179) and the frame asks for "one word of this list" (line 193)? Does anything resolve that fork?
24. **Not settled or unchecked.** Where an invoice end names a receipt not held, or one whose proof is unchecked, rule 15 answers not settled (line 1179). The frame makes an answer that depends on an unchecked answer unchecked (line 200), and says an act not held "never becomes a yes, and never a no" (line 90). Money's own table gives unchecked for "whatever rests on any of these" (line 1228). Which does a verifier give?
25. **The refund route's conditions.** For a refund receipt, are (a) and (b) checked against the route, with its Module as the refund receipt's `rail module` and its address as the entry the Module states? Or are they taken as met (line 1181; part 6, the fifth sentence)?
26. **A refund to an agreement.** What bounds a refund route when the payer is an agreement? Rule 16 leaves it to "the payer's routing cMIP's (task 16)" (line 1181), and "the three declarations are an identity's" (line 1151).
27. **Which amount.** Which amount does task 6 accept as "an amount" (line 1189): the receipt's, which rule 9 makes the Module's, or the invoice's? And which amount and rail are "the bytes the payer sees" for task 16 (line 1190) when the receipt answers no invoice?
28. **The payer in task 18.** Agreements' task 18 says "the payer is the identity the invoice names in `to` (Money, §2 and rule 12)" (line 1593). Money names the payer in the invoice's field 2, `payer`, an identity or an agreement by its root (lines 1011, 1116, 1170). Which field does a body's cMIP read? This reading reports the disagreement and proposes nothing of Agreements.
