# Agreements, from scratch: the encoding, third edition

27 November 2026. Written by the scribe's session M8, from encoding 2 and draft 26; brought to draft 26 as the scribe's session P1 left it by the scribe's session P2 (wave five); to draft 26 as the scribe's session P3 left it, by P3; to draft 26 as the scribe's session P5 left it, by P5; to draft 26 as the scribe's session P6 left it, by P6; to draft 26 as the scribe's session P7 left it, by P7; to draft 26 as the scribe's session P8 left it, on the model of 28 November (no versions; the ending condition; the closing pointer; the keeper as a where), by P8; to draft 26 as the scribe's session P9 left it (the word "valid"; the MOR lead's eight answers of 17:20), by P9, its quotations only; and to draft 26 as the scribe's session P11 left it (the clean pass of 29 November), by P11: its E-rules brought to draft 26's numbers, no byte and no key changed; and to draft 26 as the scribe's session P12 left it (the header pass of 29 November), by P12: its quotations, notes and open items brought along, no byte and no key changed; and to draft 26 as the scribe's session P13 left it (who may contest; five marks), by P13: five marks and E2, no byte and no key changed; and to draft 26 as the scribe's session P14 left it (the lead's three answers on who may contest), by P14: E2, no byte and no key changed; and to draft 26 as the scribe's session P15 left it (the form pass of 29 November), by P15: its quotations, case numbers and open items 25 to 28, no byte and no key changed; and to draft 26 as the scribe's session P16 left it (the MOR lead's answers to P15's thirteen, 30 November), by P16: E2, no byte and no key changed; and to draft 26 as the scribe's session P18 left it (2 December: `under` gone, only agreements acted for, the power whose sort names another layer's act type), by P18: its quotations and notes, no byte, key or E-rule changed; for the MOR lead to take or change; not a decision. Where each change comes from is in `draft-26-trace.md`, under "M8", "P2", "P3", "P5", "P6" and "P7", and, for P8, in `draft-26-report.md` and section 12 below. Then, on draft 26 as P16 left it (commit 6e9f0723), by a session under the codemeister: the codemeister's bytes, as the MOR lead answered them on 30 November (`docs/lead/notes/2026-11-30-answers-impact-sheet.md` on main, his answers to section 4 of `docs/code/impact-form-pass.md` on branch `claude/agreements-impact-sheet-4czo79`, "C" below being that sheet's part 3), each the lead's, to check: the keys and values no rule of draft 26 reads retired, four keys given, E27 written, and the open items marked (section 11; section 12, the codemeister's entry). Bytes change, and so does a checker's answer: an act carrying a retired key, which passed, is rejected. Then, to draft 26 as the scribe's session P17 left it (the MOR lead's answers to P16's five and to the impact sheet's 2, 5, 19 and 22, 30 November), by P17: E2, and the wording the codemeister left for the scribe (section 12, the last entry), no byte, key or E-rule changed. Then, on draft 26 as P18 left it (commit bbcdb0a0), by a session under the codemeister: the codemeister's bytes after P18 (the report, "For the codemeister", items 1 to 4; the MOR lead's answer 9 of 2 December, `docs/lead/notes/2026-11-30-answers-p15.md` on main, "P18's nine"), each the codemeister's, to check: Statement key 5, `under`, retired; `for` in one form, an agreement's root; a power's sort may be a pair naming another layer's act type (E14); E28 written (section 11, items 29 to 34; section 12, its last entry). Bytes change, and so does a checker's answer: an act carrying key 5, or a `for` naming a signer, which passed, is rejected; a power whose sort is such a pair, which was rejected, passes. Then, to draft 26 as the scribe's session P19 left it (2 December: the MOR lead's answers to P18's nine, to H5's Q5 and to PR 544's one question written in; `docs/lead/notes/2026-12-02-ground-for-p19-and-mo4.md` on main, the lead's, to check), by P19: E2, a note beside E28, section 11's item 33 noted, and this record (section 12, the last entry); no byte, key or E-rule changed. Then, on draft 26 as the scribe's session P20 left it (commit 3d887056), by a session under the codemeister: answers already given placed in the words (the report, "For the codemeister", items 2, 3 and 6, in `draft-26-report.md`, "What P20 changed"), each the codemeister's, to check: `anchoring` where this text said `clock`; the note for a pair's `spec` not held, or not opened, naming 5.2.6; "with several acts" in section 9's step 8; E28 naming the stand-in's cost; item 33 saying one thing; key 5's old form in the retired table (section 12, the last entry). No byte, key, CDDL form or E-rule changed.

## In plain words

Draft 26 (`draft-26.md`) says what each act of Agreements carries: Terms say what is agreed; a Statement is anything else said within an agreement (an assent, a counter signature, a contest, a resolve, or a kind a cMIP defines). This text says how each is written as bytes, so that two verifiers written apart agree on every act. It is `encoding-2.md` brought to draft 26, and changes only what draft 26 changed: the words of Terms are a Text act, named by its act id; the place is now the keeper, and Terms may name one keeper or several; the set of acts was a new kind of value (retired on 30 November, section 2, "Retired keys and values"); the report has gone to the MICS, with its bytes; and the checker's order of the cases of invalid is draft 26's, with one case more. `encoding-2.md` stays as it was; acts written under its spec hashes are not acts of this encoding. As the scribe's session P8 left draft 26, an agreement has no versions: its Terms are never replaced, it lives until its ending condition is met, and a new agreement's Terms may carry a closing pointer to an old one. No byte changes for it: the fields a replacement used are kept, as open items, for the codemeister to keep or retire (section 11, items 14 to 18). *P11.* As the clean pass left draft 26, Terms no longer carry `receiver`, `control`, `calls` or `data`, a Statement no longer carries `agreement` or `answers`, the contest is no longer a fixed kind or sort, the set of acts is gone, and `in_force` is renamed `completion` (K2). No byte or key changes for it: each key no rule now uses is kept, as open item 19, and the renamed field keeps key 6 (open item 20), for the codemeister. *P12.* As the header pass left draft 26, the contest is a kind of Statement again, made within any agreement (5.14.1); Terms may carry the price, `amount`, in Money's terms (5.9.2), with no key written here (open item 21); a role's sort and `what` are its spot cMIP's parameters (5.10.1), so a role's keys 0 and 1 rest on no rule (open item 23); and a Statement whose route reaches no text is invalid (5.2.4; §4.4, case 9; open item 24). No byte or key changes for it. *The codemeister's bytes, 30 November.* Every key and value kept above "for the codemeister" is retired, all at once, and never given again under `SPEC_DRAFT_26` (section 2, "Retired keys and values"); the Terms gain key 20 (the keepers' socket, K9), key 21 (`closing_pointer`) and key 22 (`amount`), and a Statement key 12 (`role`); the checker gives case 9 among the acts held (E27). *The codemeister's bytes after P18, 2 December.* A Statement's key 5, `under`, is retired, never given again under `SPEC_DRAFT_26`; `for` holds an agreement's root and nothing else (E11); a power's sort may be a pair, `[spec, type]`, naming another layer's act type (E14), and a new rule, E28, says what is asked of it.

The acts are written in the act format MOR already has (Envelopes, Part three): every act has an outside, which relays see, and a locked inside, which holds its specification, its type, its payload, and its place in its signer's sequence. A Terms act and a Statement are ordinary everyday acts, signed by one signer, under draft 26's own spec hash. Their payloads are small maps with numbered fields, in deterministic CBOR, closed: a field this text does not give makes the act rejected. A report is no longer written here: it is the MICS's act type, and its bytes are the MICS's (section 6).

Every list that is a set is written in one order, so that two people who mean the same thing write the same bytes. A socket (a field where a cMIP plugs in) is the cMIP's spec hash and its parameters; an empty socket is the field left out. Parties are a list; authors, and an assent's `role`, point into it by position. The words are not in the Terms: the Terms carry the act id of the Text act that holds them.

**What these texts do not give, and a writer must still take elsewhere.** The act around the payload: its outside, its lock, its `prev`, position and running summary (Envelopes, Part three, "The act", "Sequences", "The running summary"); the signer's identity, its genesis, and the binding that ties the signing key to it (Identity, sections 1 and 2, and Part three); `tagged_hash` and canonical text (Identity, "Encoding and conventions"). The Text act that carries the words (Text, rule 14, and its Part three). A cMIP's spec hash (Development). A report, and a call's meaning (the MICS's report block). An amount's unit and value (Money).

A checker reads an act's bytes and answers **pass**, **rejected** (no Agreements act: it never reaches the grammar rules), **invalid** (an act whose bytes, or the acts held beside it, show that it cannot count, with the grammar rule named), **unknown**, **cannot open** or **not this encoding**, naming the rule. It does not give the grammar's answers (in force, fork, unchecked and so on): that is the grammar verifier's.

Where draft 26 leaves a byte to this text and the choice has not been made, this text gives the readings and picks none: each is marked **open**, with the readings side by side, and listed in section 11 and in the trace. Where encoding 2 made a choice marked **[lead]** and draft 26 does not change it, the choice is kept, still marked **[lead]**; section 11 re-reads each.

## 1. How to read this text

The rules of this text are numbered E1 to E28, as in encoding 2: a rule keeps its number where it says the same thing; E21 and E22 (the report and its lines) are gone, and their numbers are not given again; E25 is new; E12 (the receiver) and E16 (a call) are retired, and their numbers are not given again; E26 is never given; E27 is new (the codemeister's bytes, 30 November); E28 is new (the codemeister's bytes after P18, 2 December). Section 12 lists every change. A rule of draft 26 is cited by its number in draft 26 (5.2.2, §4.3). An Envelopes, Identity or Text rule is cited by its MIR. MUST and MAY are used as in RFC 2119. Formats are in CDDL, with the conventions of Identity, Part three, "Encoding and conventions" (closed maps; `? n => x` optional; `hash` is `bstr .size 32`; `[+ x]` one or more; `[* x]` zero or more; `[2* x]` two or more; every `tstr` canonical text).

Draft 26 has three answers for an act that does not hold, and this text keeps them apart:

- **rejected**: the checker's word for bytes that are **not an Agreements act** (draft 26, §3.6, §4): bytes that never reach the grammar rules. The core calls such an act **invalid** as an act: outside its specification's format (MICS, "Common conventions"), or refused by the act format. "Rejected" is the checker's verdict and no answer of the grammar. A checker names the rule of this text (or of the act format) that gives the form at fault (draft 26, §4.4, "One fault, one grammar rule", case 1).
- **invalid**: draft 26's word for an act of this encoding that shows, by itself or with the acts held, that it cannot count (§3.6, "Invalid"; §4.4, cases 2 to 9). A checker names the grammar rule.
- **left unread**: a value draft 26 says is not read and changes nothing. 5.2.3 lists them all: an entry of `relies_on` that is not a fingerprint. A checker gives a note for each of these its bytes show. *P12: 5.2.3 no longer lists a `what` on a role of sort future: 5.10.4 left draft 26, a role's sort and `what` going to its spot cMIP's parameters (5.10.1; open item 23).* *P11: draft 26's 5.2.3 no longer lists a call in Terms that do not hold its task: calls are no longer draft 26's (open item 19).* *Draft 26 as P8 left it no longer lists a power of sort `replaces` or the answer of `in_force` in a Terms act that carries `replaces`: no rule of it now reads either (section 11, open items 16 and 17).*

## 2. The act

**E1. An everyday act** (draft 26, §2: the act, Envelopes). Every act of this encoding is an everyday act of the act format in force (Envelopes, Part three, "The act"; Identity: every act other than a genesis, a rotation and a chain signature). Its outside MUST name its signer (field 0) and the binding of its signing key (Identity, rule 5); it is signed by that key over the act id. It MAY be public or private, and MAY be addressed (`to`) as any act. Bytes the act format refuses are rejected, named by the act format's rule (Envelopes rules 1, 2, 3, 5 and 13). A signature that does not verify over the act id with the key it carries is rejected (E1). A signature scheme the checker does not implement makes the act **unknown**, where no other rule fails (Identity, "Signature schemes"). *The checker verifies the signature with the key the act carries. That the key is the signer's at that point of its chain is the identity chain's to show (Identity, "Verification procedures"), and is not checked from one act's bytes.*

**Its place in the signer's sequence.** Its inside MUST carry `prev`, a position and a running summary, as every everyday act does (Envelopes rule 13): the act is the next of **all** its signer's everyday acts, whatever specification they are under (a Text act carrying words included), not of its acts in one agreement. `prev` names the signer's act before it, and is `[]` only for the signer's very first everyday act; the position counts from 1; the running summary is `S(p − 1)`, over every act before it (Envelopes, "The running summary"). The checker refuses an absent `prev`, or one of two entries, and checks nothing else of the sequence, as Envelopes says (position and summary are judged where a whole line is held). *A writer who copies a first act's `[]`, 1 and 32 zero bytes into a later act forks their own sequence: the signer's sequence is one line, kept across every act it signs, on every device. The payload's `previous` (E17) is another line: the signer's acts within one agreement (5.7.1). Both are written.*

**E2. Spec hash and type.**

| Act | Spec hash | Type |
| --- | --- | --- |
| Terms | draft 26's, `SPEC_DRAFT_26` | 0 |
| Statement | draft 26's, `SPEC_DRAFT_26` | 1 |

A spec hash is computed as the core computes a MIR's from its file (Development rule 26; `Spec::mir_file_hash` in the core library): `tagged_hash("MOR/spec", {0 => 4, 9 => text})`, where 4 is the kind of a MIR in Development's numbering, and `text` is the file's content with its final line break removed if it has one (only one; nothing else is removed), which must be canonical text. **[lead]**

- `SPEC_DRAFT_26`: of `docs/agreements-from-scratch/draft-26.md` as the scribe's session P20 left it on branch `claude/draft-26-outline-vbtvu7`, the pass of 8 December after P19 (the MOR lead's answers to P19's nine, to the Dubsar Suite's batch of 16:15 and to the evening of 2 December; his decision "No clock on MOR: there is anchoring") (311 lines, 82,327 bytes): `7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a`, computed as this rule says, by the core library's `Spec::mir_file_hash` on the file (the same binary gives P19's `07d1fb04…` on the file as P19 left it). The plain sha256 of the file's bytes, which is not the spec hash, is `44af221f50a943ed26e0f3a9c5ba4778bb21ae1521779d9ff58389cfb4745b56` (`sha256sum draft-26.md`). One changed byte of the file changes both. The values P19 gave (`07d1fb04…` and `976f7ffd…`) name the text before P20, and no longer. The values P18 gave (`3be8a033…` and `8f542923…`) name the text before P19, and no longer. The values P17 gave (`ff4f4700…` and `f116472d…`) name the text before P18, and no longer. The values P16 gave (`ef76c34a…` and `62bf3960…`) name the text before P17, and no longer. The values P15 gave (`4c76eac0…` and `23b920aa…`) name the text before P16, and no longer. The values P14 gave (`c60cc43f…` and `58ad8a2f…`) name the text before the form pass, and no longer. The values P13 gave (`10ae12ae…` and `8d69e98a…`) name the text before P14, and no longer. The values P12 gave (`ca20d55f…` and `a9c61452…`) name the text after the header pass, before P13, and no longer. The values P11 gave (`55f50959…` and `92840aa4…`) name the text before the header pass, and no longer. The values P9 gave (`76cc16a4…` and `d9b9b2fb…`) name the text before the clean pass, and no longer. The values P8 gave (`a20fcbf1…` and `b8bde4c9…`) name the text before P9, and no longer. The values P7 gave (`eb8bfb87…` and `afadb7d5…`) name the text before P8, and no longer. The values P6 gave (`eff0648f…` and `5d63d56f…`) name the text before P7, and no longer. The values P5 gave (`783f6821…` and `a0ee4064…`) name the text before P6, and no longer. The values P3 gave (`60c0b84e…` and `c770b324…`) name the text before P5, and no longer. The values N1 gave (`04bae25c…` and `09ba9ce5…`) and M11's (`e9e5b683…` and `6ee29fc2…`) name the text before wave five, and no longer.

**Said aloud.** The hash is of the file **as published on its branch**. A writer uses the hash as given here, never one recomputed from a copy of their own: one changed byte in a copy is another specification. Acts written under a hash stay that text's, whatever is written later; a later draft is a new specification with a hash of its own, and nothing written under this one is updated. Encoding 2's hashes (draft 25's, `dd90f8af…`, and the report block's fourth proposal's, `7b65c60f…`) and encoding 1's name other specifications: an act under them is **not this encoding**.

Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected. An act under any other spec hash is **not this encoding**. *A report is not one of draft 26's act types (draft 26, §2: the report block is the MICS's; P11: §4.3's paragraph on the report left draft 26): it is written under the MICS's hash and type, by the MICS's bytes, and this checker answers a report **not this encoding**.*

**E3. No `objects`, no `acks`.** An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected. Its line (a signer's line within an agreement, by `previous`) and everything it names are in its payload, where draft 26 reads them (5.13.1). It MAY carry `refs` and a `hint` (Envelopes rules 6 and 20). **[lead]** **`refs` and `prev` are knots** (draft 26, 5.13.1: "the layer below's `prev` and `refs`"; "a verifier reads the fields of every layer of the core (§2)"): each fingerprint in them is a naming, which the grammar verifier reads for "shown after" as it reads one in a field of the payload (5.13.3). The checker reads `prev` only as E1 says (present, of one entry or none) and does not read `refs`: whether one act is shown after another is the grammar's, not the checker's (section 9). A `hint` names no act and is no knot.

**E4. A closed map.** Each payload, and every map within it (a role), is a closed map whose keys are the small unsigned integers its format lists. A key it does not list, or one that is not an unsigned integer, makes the act rejected. *Draft 26 says the same (§4, its opening; §3.6): a field §4 does not give makes the act not an Agreements act, and is never left unread (5.2.3).*

**Retired keys and values** (the MOR lead's answer 1 of 30 November, to check: "Yes, all at once, before any vector of encoding 3 is written again; a retired key never given again"; C, section 3, rows 16, 17, 19 and 23). Each key, value, rule number and reading below rests on no rule of draft 26, and is taken out of the CDDL and the rules of this text. Its rule: **never given again under `SPEC_DRAFT_26`**; no later choice writes it again, with any meaning, under this spec hash. An act carrying a retired key is **rejected** (E4), where encoding 3 before 30 November passed it; a power of sort 4, a value and not a key, is rejected under E14, the rule that gives a power's form (section 9, "One fault, one rule"). *After P18 (2 December)*: two rows more, each the codemeister's, to check, on the same rule, never given again under `SPEC_DRAFT_26`: a Statement's key 5, `under` (the report, "For the codemeister", item 1; draft 26, §1: "One field is no longer given: `under`, which a Statement carried beside `for`"), rejected under E4; and the form `[0, signer: hash]` of `for` (item 2; the MOR lead's answer 9 of 2 December: "E11 keeps `[2, root: hash]` only; the codemeister's"), rejected under E11, the rule that gives `for`'s form.

| Retired | What it was | Now |
| --- | --- | --- |
| Terms key 0 | `replaces` | rejected (E4) |
| Terms key 1 | `agreement` | rejected (E4) |
| Terms key 10 | `receiver` (E12); the receiver moved to Money (the MOR lead's answer 1: "Keys 10 and 14 included … Money draft 15 (pull request 509) gives its own fields") | rejected (E4) |
| Terms key 14 | `control` (K6), moved to Money | rejected (E4) |
| Terms key 15 | `calls` (E16) | rejected (E4) |
| Terms key 16 | `data` (K8) | rejected (E4) |
| Terms key 17 | `resolves`, in Terms | rejected (E4) |
| Terms key 18 | `continues`, in Terms | rejected (E4) |
| A Statement's key 0 | `agreement`, once required | rejected (E4); no longer required (E20) |
| A Statement's key 7 | `answers` | rejected (E4) |
| A Statement's key 5 | `under`, the Terms giving the power (after P18). Its form, as encoding 3 gave it before it was retired (at commit bbcdb0a0, section 5): `? 5 => hash,             ; under: the Terms giving the power (header: A2)`, a byte string of exactly 32 bytes, the act id of a Terms act; in deterministic CBOR, the key `05`, then `58 20` and the 32 bytes. Kept so that a rejected act carrying it can be written byte for byte (the codemeister's, to check; the report, "For the codemeister", item 6) | rejected (E4); never given again |
| `for`'s form `[0, signer: hash]` (E11) | an act made in a signer's name (after P18) | rejected (E11); tag 0 is never given again in `for`, and tag 2 is kept |
| A role's key 0 | its sort (0 done, 1 received, 2 holding, 3 fits, 4 future) | rejected (E4) |
| A role's key 1 | its `what` | rejected (E4) |
| Power sort 4 | `replaces` | rejected (E14) |
| E12 | the receiver's form | the number is not given again |
| E16 | a call's form, one call per task | the number is not given again |
| E7's defaults for `data` and `control` | the defaults of keys 16 and 14 | none |
| E19's bullets on a resolving update | a Terms act with `resolves` and `continues`, and the presence of keys 0, 1, 17 and 18 | none: those keys are rejected (E4) |
| The notes of item 17 (section 11) | a power of sort `replaces`, left unread; `in_force` in Terms that carry `replaces`; `resolves` with no `continues` in Terms | not given |
| Invalid case 4 (5.4.2, as before the clean pass) | a party named by role, and no `in_force` | not given: such Terms pass this step |
| The receiver's note (5.1.4, as before the clean pass) | a receiver's position beyond the parties | not given |
| The set of acts (section 3 before 30 November; the codemeister's earlier choices 1 to 3: the label `MOR/act-set`, the ids concatenated, a rule E26) | one value computed from a list of act ids | no field holds one; E26 is never given |

## 3. The kinds of value

Draft 26, §4.1: "Each field holds one kind of value". Each kind is written once, here.

**E5. A fingerprint** (draft 26, §3.1, **Fingerprint**; 5.2.1) is `hash`: a byte string of exactly 32 bytes. A fingerprint field that holds anything else is rejected, save where draft 26 says it reaches the grammar rules (§4.1's two exceptions: E7, E8, and an entry of `relies_on`; E10's sort and `what` are retired, section 2). What each fingerprint is of, and over which bytes, is in this table. A verifier cannot tell two kinds of fingerprint apart by their bytes: the field says which it is.

| Named | Its fingerprint | Over |
| --- | --- | --- |
| an act: a Terms act, a Statement, a Text act, a report, a payment; the root | its act id, `tagged_hash("MOR/act", outside)` | the act's encoded outside, which commits to its locked inside; the signature is not part of it (Envelopes, "How it fits together") |
| the root of an agreement (a party `[2, root]`; `for`) | the act id of its first Terms act | as any act |
| the words (`body`'s first item) | the act id of the Text act that carries them (5.2.2) | as any act |
| a cMIP (in a socket, a K7 kind, a power's K7 kind) | its spec hash, `tagged_hash("MOR/spec", content)` | its specification's encoded content, as Development gives it for its kind (E2's map is that content for a MIR's text) |
| another layer's specification (`spec`, a power's pair, E14) | its Text act id (draft 26, §4.2, `powers`: "that layer's specification, by its Text act id"); while E28's stand-in stands, its spec hash, as the act format's `spec` holds it (E28) | as any act; the spec hash, as a cMIP's |
| an envelope (`envelope`) | the bake's act id (Envelopes' bake: draft 26, §4.2, `envelope`) | as any act |
| the act of the envelope's chain cited (`envelope_at`) | that act's id: the bake's, where the Terms cite the bake (then `envelope` and `envelope_at` are equal, draft 26, §4.2); a transfer's otherwise | as any act |
| a settlement (`settlement`) | the act id of the Money act that is the settlement (a receipt or a claim), the act both sides can see; never the payment's own id, where the two are different acts (draft 26, 5.9.1; 5.11.7 as before the clean pass) | as any act |
| a signer (a party) | the identity hash | its genesis |
| an earlier agreement (`closing_pointer`, Terms key 21) | its root: the act id of its Terms act | as any act |
| a unit (`amount`'s first item, Terms key 22) | the act id of the unit's Text act, as Money draft 15 gives it | as any act |

*The set of acts* (draft 26 before the clean pass, §3.1) is retired, with the codemeister's earlier choices 1 to 3 (the MOR lead's answer 1 of 30 November, to check; C, section 3, row 19): draft 26 has no set of acts, and no field holds one. Its recipe, its label and its joining are not written here; E26, the rule it would have had, is never given (section 2, "Retired keys and values").

**E6. An identifier** (draft 26, §4.1: "an identifier (of a signer, a keeper or an anchoring)") of a keeper or of an anchoring is `hash`. Anything else is rejected, under E6. *The codemeister's, to check (the report, "For the codemeister", item 2): `anchoring` where this rule said `clock`, quoting §4.1 as P19 left it ("an identifier (of a signer, a keeper or a clock)"); the label moves no byte.*

- **A keeper's identifier** (5.8.1: "each by its identifier as a relay"; §4.2, `keeper`: "which Identity and Envelopes give"). A keeper is a relay, so its identifier is **the relay's own identifier**, which Identity and Envelopes give (draft 26, §4.2): the MOR lead's answer 9 of 30 November, to check, which takes the codemeister's lean against C's ("a keeper is a relay ("A keeper is a relay: lodge, relay, fetch"), so its identifier is the relay's own, given by Identity and Envelopes (draft 26, §4.2), with the operator's identity hash as a labelled stand-in until their rewrites"). Neither text gives a relay an identifier yet. **Until their rewrites give it**, the 32 bytes are the identity hash of the relay's operator (the act id of the operator's genesis, as a signer is named, E5), **labelled a stand-in**: they name who operates the relay, not the relay. Two relays of one operator are two keepers (answer 9: "Two relays of one operator are two keepers."). *What that means for the stand-in: two relays sharing one operator cannot be told apart by it. Both have the same 32 bytes, so Terms cannot name both as keepers (the same identifier twice is rejected under E18), and a K9 cMIP that counts keepers by these bytes counts them as one. A note for the Identity and Envelopes rewrites: the relay's own identifier must tell two relays of one operator apart.*
- **An anchoring's identifier** (5.8.5: "What an act is anchored on is the Module's, and how an anchoring is identified is the anchoring task's (Development, task 11)"; §4.2, `anchoring`: "the Module named under the anchoring task (Development, task 11), by its identifier (header: A4)"). Kept as encoding 2 wrote it for what it then called a clock: key 9, 32 bytes, **[lead]**, and key 9 stands as written. What the 32 bytes are the identifier of is the anchoring task's (5.8.5); draft 26's §7 still lists "How Terms name their anchoring" as open. *The codemeister's, to check (the report, "For the codemeister", item 2): `anchoring` where this bullet said `clock`; key 9's bytes and this rule unchanged. Before, kept as the record: "A clock's identifier", quoting 5.8.5 as P19 left it ("What a clock is, and how it is identified, is for the layer that gives it"), the 32 bytes "the layer's that gives the clock".* *P20 (8 December): draft 26 has no clock (the ledger, "No clock on MOR: there is anchoring", 2 December). The field is `anchoring` (§4.2: "the anchoring this agreement's acts are anchored to: the Module named under the anchoring task (Development, task 11), by its identifier (header: A4)"), key 9, 32 bytes, unchanged; §4.1 reads "an identifier (of a signer, a keeper or an anchoring)"; 5.8.5's sentence quoted above now reads "What an act is anchored on is the Module's, and how an anchoring is identified is the anchoring task's (Development, task 11)"; §7 lists "How Terms name their anchoring". The label's change moves no byte. E6's wording, and every other place this text says `clock`, are the codemeister's at the next encoding pass (the report, "For the codemeister"); this note changes no byte, key or E-rule.*

**E7. A socket** (draft 26, §3.1, **Task**; §4: "Every socket holds a cMIP by fingerprint, with its parameters") is a cMIP and its parameters, written as the act format writes them for a vow:

```cddl
socket = [ cmip: any, params: any ]   ; exactly two items
```

`params` is any value, which only that cMIP reads; a cMIP that takes none is given `null` (its parameters are still written: there is one form). **[lead]** An **empty socket is the field left out**: draft 26's defaults (5.4.1 for `completion`, key 6; 5.5.2(e) for `condition`, key 13; 5.8.3 for the keepers' socket, key 20) then apply. A socket that is not an array of exactly two items is rejected: a socket written as a bare text address is rejected, not invalid (§4.1: "a socket that is not written as a socket at all … not Agreements acts"). In Terms, a `cmip` that is not a fingerprint, in that place of a socket, does not make the act rejected: it reaches the grammar rules, and the Terms are **invalid** (5.2.1).

**E8. The body** (draft 26, §4.2, `body`; 5.2.2) is the words, named by the act id of the Text act that carries them, and the socket of the cMIP that reads them (task K1):

```cddl
body = [ words: any, socket ]   ; words: the Text act's act id (E5)
```

Anything other than an array of two items, the second a socket, is rejected. `words` that are not a fingerprint make the Terms **invalid** (5.2.1). The checker reads no words: what `words` names is tested only among the acts held (E25). The body's cMIP (task K1) is given the act id in `words` as its input (draft 26, §6, K1's row: "the Text act `body` names, by its act id (5.2.2)").

**E9. A party** (draft 26, §3.2, **Party**) is named in one of three ways, told apart by its first item:

```cddl
party = [0, signer: hash]   ; a signer, by identity hash
      / [1, role]           ; a role (E10)
      / [2, root: hash]     ; an agreement, by its root
```

Anything else is rejected, under E9: a party `[0, "A"]` (a signer not named by a fingerprint) is rejected under E9, the rule that gives a party's form, and not under E5 (section 9, "One fault, one rule").

**E10. A role** (draft 26, 5.10.1; §4.1; §4.4, case 3).

```cddl
role = {
  ? 2 => socket,    ; spot socket (task K5)
}
; keys 0 (sort) and 1 (what) retired, never given again under SPEC_DRAFT_26 (section 2)
```

A role that is not a map is rejected; so is a key other than 2 (E4), keys 0 and 1 among them, and a spot that is not a socket (E7). The spot socket is optional in the bytes because draft 26 reads its lack as **invalid**, not as rejected (§4.4, case 3: "its spot's cMIP lacking (§5.10), or not named by fingerprint (§5.2)"): a role with no spot socket lacks its cMIP, and the Terms are invalid (5.10.1). A spot whose `cmip` is not a fingerprint makes them invalid (5.2.1). What the spot asks of whoever fills it, a sort or a `what` among it, is in the spot's parameters, which only its cMIP reads (5.10.1: "What the spot asks of whoever fills it is in those parameters, which only that cMIP reads (§4)"); the encoding writes nothing there (E7). Keys 0 and 1 are retired (the MOR lead's answer 1 of 30 November, to check; C, section 3, row 23).

**How a role is named**: by its position in `parties` (E13; an assent's `role`, Statement key 12, section 5). A role carries no label. **[lead]**

**E11. In whose name** (`for`; draft 26, §4.3, `for`; 5.1.2):

```cddl
who = [2, root: hash]   ; the agreement the act is made for, by its root; tag 0 (a signer) retired (section 2)
```

One form: the agreement, by its root, with E9's first item for an agreement. Anything else is rejected, under E11: `[0, signer: hash]` among it, and a role, which is never written here. **The form `[0, signer: hash]` is retired**, never given again under `SPEC_DRAFT_26` (section 2, "Retired keys and values"): draft 26's §4.3 gives `for` as "the root of the agreement the act is made for: the agreement in whose name it counts, where §5.6 says so; never a signer", and 5.6.1(b) "`for` names an agreement, never a person". **The tag 2 is kept**, so that no act written before changes its bytes: a `for` that named an agreement is written as it was. The codemeister's, to check (the report, "For the codemeister", item 2; the MOR lead's answer 9 of 2 December: "E11 keeps `[2, root: hash]` only; the codemeister's"); section 11, item 30.

*P18 (2 December): draft 26's §4.3 now reads `for` as "the root of the agreement the act is made for: the agreement in whose name it counts, where §5.6 says so; never a signer", and 5.6.1(b) "`for` names an agreement, never a person" (his "No one acts in a person's name", `docs/decisions.md`). The form `[0, signer: hash]` rests on no rule of draft 26 since P18, and `under` (key 5) on none: both for the codemeister (the report, "For the codemeister"); no byte is changed here.* *The codemeister after P18: both retired (above; section 2; section 5).*

**E12.** *Retired* (the receiver's form; the MOR lead's answer 1 of 30 November, to check). The receiver left draft 26 for Money; Terms key 10 is rejected (E4), and the number E12 is not given again (section 2, "Retired keys and values").

**E13. Authors** (draft 26, §4.2, `authors`; 5.3.1) are positions in `parties`:

```cddl
authors = [+ uint]   ; sorted, each once (E18)
```

Positions count from 0. An entry that is not an unsigned integer is rejected. A position beyond the list, or one naming a party named by role or as an agreement, makes the Terms **invalid** (5.3.1: "Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, are **invalid**").

**The signer.** The act's signer, named on its outside (E1), is its first author, whether or not `authors` names it (5.3.1: "The signer of a Terms act is its first author, whether or not `authors` names them: `authors` names the other authors, and MAY name the signer too"). `authors` MAY hold the position of the party `[0, signer]` (E9) that names the signer, and need not. No Terms are invalid for leaving their signer out of `authors` (5.3.1). The Terms act is its signer's assent to those Terms (draft 26, §4.3, **An author's first act**: "The act that publishes Terms is its signer's assent to them"); no byte marks it, and no other act of the signer's is asked for it.

**A signer who is no party.** Where the act's signer is the `signer` of no party `[0, signer]` in `parties`, the Terms are **invalid**, at §4.4's case 5, after the authors (section 4, item 4; section 9, step 7.4). This is the MOR lead's reading 6 of 20:41 (`docs/lead/notes/2026-11-27-readings-for-p2.md`): "A Terms act signed by someone who is not a party is invalid." Draft 26 now names it so (5.3.1: "so are Terms whose signer is not one of the parties they name as signers"; §4.4, case 5).

**E14. A power** (draft 26, §4.2, `powers`; §5.6) is its sort and its rule:

```cddl
power = [ sort: 0 / 1 / 2 / 3 / hash / layer-type, rule: socket ]
; 0 assent, 1 counter_signature, 2 contest, 3 resolves; hash: a K7 kind's cMIP;
; layer-type: an act type of another layer (below; E28)
; sort 4 (replaces) retired, never given again under SPEC_DRAFT_26 (section 2)

layer-type = [ spec: hash, type: uint ]   ; exactly two items: that layer's specification; the act type, numbered within it
```

Anything else is rejected, a sort written as text included, and sort 4 (§4.1: "a power's sort that is neither one of its words, nor a fingerprint among them, nor the pair that names another layer's act type"; the pair, below). Sort 4, `replaces`, is retired (the MOR lead's answer 1 of 30 November, to check): draft 26 has no such sort (§4.2, `powers`: "`assent`, `counter_signature`, `contest`, `resolves` (a resolve, §5.12), or a K7 fingerprint"). **Sort 2, `contest`, is kept**, as encoding 2 wrote it: draft 26 keeps `contest` as a word of its own among the sorts (§4.2) and the kinds (§4.3), and 5.14.1 reads it (C, section 3, row 22; section 11, item 22). **[lead]** **What a power is for** (§4.2, `powers`): sort 0, 1 and 2 for a Statement of that kind; sort 3, `resolves`, for a resolve, a Statement of kind 3, `resolve` (E15; 5.12.5); a hash, for every Statement whose K7 kind's `cmip` is that hash, whatever its parameters; a pair, for every act of that type made for this agreement (§4.2, `powers`: "A power whose sort is another layer's act type is for every act of that type made for this agreement"), matched as E28 says. Two entries of one sort, with different rules, are two entries of the set (E18): an act they are for binds where any one of their rules says yes (§4.2; 5.6.1(b)). Which power a verifier reads is the grammar's; the checker reads none.

*P18 (2 December): §4.2 `powers` now also gives a sort that is "an act type of another layer, named as a pair: that layer's specification, by its Text act id, and the act type (§4.1)", and §4.1 lists the pair among the kinds of value, "never a bare fingerprint (encoding 3, E14)"; such a power "is for every act of that type made for this agreement (§4, its opening; 5.1.2, 5.6.1(b))". The pair's form in bytes, and its E-rule, are the codemeister's (the report, "For the codemeister"); the CDDL above is as the codemeister left it, and an act of another layer is never an act of this encoding (E2).* *The codemeister after P18: the pair's form is written above, and its rule is E28.*

**The pair** (the codemeister's, to check; the report, "For the codemeister", item 3; section 11, item 31). A sort that names an act type of another layer is `layer-type`, an array of exactly two items:

- `spec`: that layer's specification (§4.2, `powers`: "named as a pair: that layer's specification, by its Text act id, and the act type"), 32 bytes. What the 32 bytes are while Development names no specification by its Text act id is E28's stand-in.
- `type`: the act type, in the one form the act format gives an act's `type`: an unsigned integer, numbered within its specification. Identity draft 16 gives every act "a locked inside (spec, type, prev, objects, payload, position, summary, acks, refs, hint, salt)" and numbers each of its act types ("Inside: `spec`, `type` 0 and `payload`", its genesis); the inside's CDDL, which Identity leaves the Envelopes MIR to complete, writes it `1 => uint` ("type, numbered within that spec", Envelopes draft 12, Part three).

**A bare hash is a K7 kind's cMIP; an array is the pair.** The checker tells a sort's forms apart by its CBOR major type alone: an unsigned integer (major type 0) is one of the words, a byte string (major type 2) a K7 kind's cMIP, an array (major type 4) the pair. The pair is never a bare fingerprint (§4.1: "never a bare fingerprint (encoding 3, E14)"). **Rejected under E14**: a pair of any length but two; a pair whose first item is not a byte string of 32 bytes; a pair whose second item is not an unsigned integer. What else is asked of a pair, and how an act is matched against it, is E28's.

**E28. A sort naming another layer** (draft 26, §4.1; §4.2, `powers`; §4, its opening; 5.1.2; 5.6.1(b)). The codemeister's, to check (the report, "For the codemeister", items 3 and 4; section 11, items 32 to 34). For each power whose sort is a pair (E14):

- **Another layer, never this one.** A pair whose `spec` is `SPEC_DRAFT_26` itself, the 32 bytes E2 gives, is **rejected**, under E28: the pair names another layer's act type (§4.1: "a pair naming another layer's act type, for a power's sort (§4.2)"; §4.2, `powers`: "or an act type of another layer, named as a pair"). An act of this text is a Terms act or a Statement, and a power for a Statement has its sort among the words and the K7 kinds (E14); §4.1's table makes a sort that is "neither one of its words, nor a fingerprint among them, nor the pair that names another layer's act type" not an Agreements act. The checker compares `spec` with E2's value, and with no other value.
- **What `spec` names, among the acts held.** Whether `spec` names a Text act the checker cannot tell from the bytes of the Terms (E5: "A verifier cannot tell two kinds of fingerprint apart by their bytes: the field says which it is"). Handed several acts, it looks for an act held whose act id is `spec`:
  - **Not held**, or held and **cannot be opened**: the act passes, with a note, **unchecked**, naming 5.2.6 and the 32 bytes of `spec`, and whether that act is not held or held and not opened, as E25 and E27 give theirs (5.2.6: "Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words."; §4.4, case 2: "there is no case: the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification."). The checker does not check it. The codemeister's, to check (the report, "For the codemeister", item 3, the one expected move; the MOR lead's answer 1 to the codemeister's three of 17:47, 2 December, `docs/lead/notes/2026-12-08-answers-evening-of-2-december.md` on main). *Before, kept as the record:* the note named §4.2 (`powers`), and which rule it named was a question, §4.4's case 2 as P19 left it reading "Where such an act is not held, or cannot be opened, there is no case: for `body`, the note of what is lacking names 5.2.5".
  - **Held, opened, and a Text act** (as E25 tells one): nothing is found.
  - **Held, opened, and not a Text act** (as E25 tells one: an act under another spec hash, of another type, or with a payload Text does not give, or an act Text's own grammar rules make invalid): the Terms are **invalid**, under 5.2.6, at §4.4's case 2 (5.2.6: "Where the act it names is held, opens and is not a Text act, the Terms are **invalid**, as 5.2.2 says of `body` (§4.4, case 2)."). Each power whose pair names such an act is one case, listed in the order of `powers`, after E25's (section 9, step 7.1). The codemeister's, to check (the report, "For the codemeister", item 2, "What P19 changed"). *Before: "draft 26 gives no answer", no answer and no note, open (section 11, item 33); P19's note below is kept as the record.*
- **"Of that type": the match.** An act of another layer never reaches this checker: it is not this encoding (E2). The grammar verifier matches it against the pair by the act's own `spec` and `type`, the inside's keys 0 and 1 (Envelopes draft 12, Part three: "spec: the MIR or cMIP defining the type"; "type, numbered within that spec"), and reads its `for` (§4, its opening: "is read by these grammar rules for its `for` only (§4.3)") in that layer's bytes. The pair's `type` matches where the two unsigned integers are equal. **A stand-in, labelled so:** until the change to Development names a specification by its Text act id (the ledger, "A specification is a Text act, named by its id", 27 November, 14:47–14:52; E25, `TEXT`), the pair's `spec` is compared, byte for byte, with the act's `spec` field, a spec hash; while the stand-in stands, a writer puts that layer's spec hash in the pair's `spec`. **Its cost** (the codemeister's, to check; the report, "For the codemeister", item 6; accepted by the MOR lead, his answer 3 to the codemeister's three of 17:47, 2 December): while a pair's `spec` is a spec hash and not a Text act id, 5.2.6's step (the second bullet) finds no held act in real use, and every pair gets the "not held" note. *What replaces it:* once Development names every specification by its Text act id, the pair's `spec` is that id, as §4.2 says, and the verifier matches it against the Text act id of the specification the act's `spec` names, as Development then gives it.

*P20 (8 December): draft 26's 5.2.6 now also says "a Text act invalid under Text's own grammar rules is no Text act here, as 5.2.2 says of `body`" and "Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words"; §4.4's case 2 ends "there is no case: the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification" (the MOR lead's answer 3 to P19's nine and his answers to the codemeister's three of 17:47, 2 December, to check). The first bullet's quotation of case 2 ("for `body`, the note of what is lacking names 5.2.5") is of draft 26 as P19 left it. The note for a pair's `spec` not held moving from §4.2 to 5.2.6 is the codemeister's, the one expected move at the next re-signing; no byte is changed here.*

*P19 (2 December): draft 26 now answers the second bullet's last case. 5.2.6: "**A specification is a Text act.** The specification a power's sort names in its pair (§4.1, §4.2) is a Text act, named by its id. Where the act it names is held, opens and is not a Text act, the Terms are **invalid**, as 5.2.2 says of `body` (§4.4, case 2)." And §4.4's case 2 reads "then the act `body` names (5.2.2), and the act each power's pair names as a specification (5.2.6), in the order of `powers`, held and not a Text act. Where such an act is not held, or cannot be opened, there is no case: for `body`, the note of what is lacking names 5.2.5." (The MOR lead's answer to PR 544's one question, `docs/lead/notes/2026-11-30-answers-impact-sheet.md` on main, to check, by the ledger's "A specification is a Text act, named by its id".) The checker's answer for that case, its place in section 9's steps and "One fault, one rule", and whether E28's second bullet gives it, are the codemeister's (the report, "For the codemeister"); no byte is changed here.*

**E15. A Statement's kind** (draft 26, §4.3, `kind`):

```cddl
kind = 0 / 1 / 2 / 3 / [ cmip: hash, params: any ]   ; assent, counter_signature, contest, resolve, or a K7 socket
```

Anything else is rejected, a K7 kind whose `cmip` is not a fingerprint included: the grammar rules give no invalid case for a Statement's kind (§4.4's list has none), so that is a field of the wrong kind. Kind 3, **resolve**, is the act that resolves a fork and nothing more (§3.1, **Statement**; §4.3; E20). **Kind 2, `contest`, is kept**, as encoding 2 wrote it: §4.3's `kind` reads "`assent`, `counter_signature`, `contest`, `resolve` (the act that resolves a fork, §5.12), or a socket (task K7)" (C, section 3, row 22; section 11, item 22). **No kind number is given to a kind that would dissolve an agreement**: such a kind is a K7 cMIP's (5.5.2(e): "a kind that does is a K7 cMIP's"; C, section 3, row 18; section 11, item 18). A K7 kind is its cMIP, whatever its parameters: a power's K7 kind (E14) matches it where its hash is the socket's `cmip`. **[lead]**: a K7 kind is a socket, with parameters, as "every socket holds a cMIP by fingerprint, with its parameters" (§4).

**E16.** *Retired* (a call's form; the MOR lead's answer 1 of 30 November, to check). `calls` left draft 26 for the MICS's report block; Terms key 15 is rejected (E4), and the number E16 is not given again (section 2, "Retired keys and values").

**E17. `previous`** (draft 26, §4.2, §4.3, `previous`; 5.7.1) is written as the act format writes `prev`:

```cddl
previous = [] / [hash]   ; [] for none: the signer's first act in this agreement
```

Anything else is rejected. It is always written, in Terms and in Statements (§4.2, §4.3: "`previous` | yes"). It names the signer's act before this one **within the same agreement** (5.7.1), whatever kind it is, but for a resolve of a fork of a line, which names **the shared act** both tips follow (5.12.4), not either tip. A signer's line starts afresh in each agreement (5.7.1): a Terms act writes `[]`. *P8: a Terms act written as a resolving update is no longer draft 26's (§4.2 no longer gives `resolves` or `continues` to Terms); the codemeister's answer 1 of 08:40 stands for a Statement of kind `resolve`.* **The author's first act** (§4.3, "An author's first act"): the Terms act is its signer's first act within its agreement, so that signer's next act there, whatever it is, names it, or the act after it, in `previous`; never `[]`. A party with no act in the agreement yet writes `[]`. *That Terms act is its signer's assent (§4.3: "The act that publishes Terms is its signer's assent to them: it is the assent counted in that signer's name, and the signer does not assent to them again"; the ledger's "Publishing the Terms is the publisher's assent", 27 November, 20:49–20:50). No byte of `previous` changes for it.*

**E18. Lists** (draft 26, §4.1, §4.2, §4.3).

- **No empty list.** A list field holds one or more entries. A list with nothing in it is left out: absent means none (no power, no keeper, nothing relied on, nothing closed). An empty list is rejected. The one exception is `previous` (E17), which writes "none" as `[]`, as `prev` does.
- **Sets are sorted.** `authors`, `relies_on`, `powers`, `resolves`, the keeper field (key 8) and `closing_pointer` (key 21) are sets: their entries are in the bytewise lexicographic order of their deterministic encodings (byte by byte, a shorter encoding first where it is a prefix of a longer one), and each entry appears once. An entry out of order, or twice, is rejected. Order carries no meaning in them. **[lead]** *`resolves` is written as the list of the tips' ids (5.12.4), sorted as a set is. `closing_pointer` is written as the roots of the agreements it attempts to dissolve, sorted, each once: "Each closing pointer is one attempt, read alone" (5.5.2(a)), so their order carries nothing (C, earlier choice 14).*
- **The keeper field** (key 8, section 4) is always a list, and a set: its identifiers sorted as the sets above, each keeper once. Draft 26 gives the keepers no order (5.8.3: "a count or a set of the keepers named, never an order"). **[lead]** A keeper list that is present and empty is rejected under this rule, as any empty list is: the MOR lead's answer 1 to the codemeister of 20:41 (`docs/lead/notes/2026-11-27-readings-for-p2.md`): "A keeper list that is present and empty is E18's fault." Draft 26 names it in §4.1's table, which §4.4's case 1 points to: "a `keeper` present and holding no keeper (encoding 3, E18)".
- **One list keeps the writer's order**, because positions in it are named: `parties` (by `authors`, and by an assent's `role`, Statement key 12). The same party twice in `parties` (the same bytes) is rejected (§4.2, `parties`): a spot that several fill is **one role, filled more than once** (5.10.2), not two identical roles. A signer named directly and the same signer able to fill a role are two different entries.
- **Named in two fields.** An act named in `relies_on` that another field of the same act also names is read once, as one naming, and is not rejected (§4.3, `relies_on`), with one exception, below.
- **Closed and relied on.** One root in both `closing_pointer` (key 21) and `relies_on` (key 5) of the same Terms is rejected under this rule: the act says, in its own bytes, that the agreement is no longer valid and that it still stands (5.13.2: "A naming in `relies_on` says that what it names still stands, and is relied on; a naming in `closing_pointer` says the opposite (5.5.4)"). The MOR lead's answer 5 of 30 November, to check ("As leaned: rejected under E18").

**E19 and E20** are the presence rules of Terms and of a Statement (sections 4 and 5).

**Canonical text.** Every text string anywhere in an act, a socket's parameters and a Statement's content included, is canonical text: the act format already makes an act invalid whose inside holds one that is not (Envelopes rule 5).

## 4. Terms (type 0)

```cddl
terms = {
  ? 2 => [+ party],        ; parties, in the writer's order (header: A1)
  ? 3 => [+ uint],         ; authors: positions in parties
  ? 4 => body,             ; body: [words, socket]; words: the Text act's act id (E8) (header: C4; D1 for its socket)
  ? 5 => [+ any],          ; relies_on: fingerprints; an entry that is not one is left unread (5.2.3) (header: C5)
  ? 6 => socket,           ; completion (K2), renamed from in_force (P11), key unchanged; absent: 5.4.1's default (header: D1)
  ? 7 => [+ power],        ; powers: [sort, rule] (K3) (header: D1)
  ? 8 => keeper,           ; keeper: one keeper or several, by identifier (E6): always a list, sorted (below) (header: A7)
  ? 9 => hash,             ; anchoring, by identifier (E6) (header: A4)
  ? 11 => hash,            ; envelope: the bake's act id (header: A5)
  ? 12 => hash,            ; envelope_at: the act of the envelope's chain these Terms cite (header: C5)
  ? 13 => socket,          ; condition (K4): the ending condition; absent: every known party (5.5.2(e)) (header: A3, D1)
  19 => [] / [hash],       ; previous
  ? 20 => socket,          ; the keepers' socket (K9): only beside key 8; absent: every keeper named (5.8.3) (header: A7)
  ? 21 => [+ hash],        ; closing_pointer: the roots it attempts to dissolve, sorted, each once (E18) (header: C5)
  ? 22 => amount,          ; amount: the price, Money draft 15's form (below) (header: A6)
}
; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 1, 10, 14, 15, 16, 17, 18

amount = [ unit: hash, value: uint ]   ; Money draft 15's form: unit, the act id of the unit's Text act; value in its smallest part
```

The keys 2 to 19 follow the order of draft 26's table (§4.2) as it stood before P8, which is draft 25's; keys 20, 21 and 22 are new, and no retired key is given again (the MOR lead's answer 6 of 30 November, to check: "keys 12, 20, 21 and 22 written fresh"; answer 1: "a retired key never given again"). Keys 0, 1, 10, 14, 15, 16, 17 and 18 are retired (section 2, "Retired keys and values"). The marks "(may be the header's: see Development)" P11 placed on keys are replaced by the header's line for each field, as draft 26's §4 has them; `authors` (key 3) has none (the ledger, "No authors line", 29 November, 11:50).

**Key 8, the keeper field** (draft 26, §4.2, `keeper`; 5.8.1: "one keeper or several, each by its identifier as a relay"). One form, a list always:

```cddl
keeper = [+ hash]              ; one keeper is a list of one; sorted, each keeper once (E18)
```

One keeper and several are written the same way. A bare `hash` in key 8, or any form but a list of identifiers, is rejected under E6, the rule that gives the keeper's form; an empty list, one out of order, or one keeper twice, under E18. **[lead]** The keepers named are no socket (§3.4, **Keeper**: "not a cMIP, so the keepers named are not a task; the cMIP beside them is (K9)"), each entry is an identifier (E6), and the list is a set (E18). Draft 26 names a socket beside the keepers (§4.2, `keeper`: "Beside them, a socket (task K9): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3)"): it is written under a key of its own, key 20 (below), and key 8 stays a bare list. A keeper is not an anchoring: key 8 never stands for key 9 (draft 26 defines the two apart, §3.4; 5.8.4). *(`anchoring` where this line said `clock`: the codemeister's, to check; the report, "For the codemeister", item 2.)* A keeper is not an act.

**Key 20, the keepers' socket** (task K9; draft 26, §4.2, `keeper`; 5.8.3; §6, K9). The MOR lead's answer 6 of 30 November, to check; C, earlier choice 15.

- It is a socket, as E7 writes one: `[cmip, params]`. Empty is the field left out, and 5.8.3's default applies: "Where that socket is empty, an act must be at every keeper named."
- It is written only beside key 8. Key 20 without key 8 is **rejected** under E19 (the MOR lead's answer 2 of 30 November, to check: "both rejected (E20, E19)").
- Its `cmip` not a fingerprint makes the Terms **invalid** under 5.2.1, at §4.4's case 2, after each power's socket ("What Terms show by themselves", item 1, below).
- What it answers is K9's: "a count or a set of the keepers named, never an order" (5.8.3). The list in key 8 is a set whose order means nothing (E18), so no ordered list of keepers enters these bytes.

**Key 21, `closing_pointer`** (draft 26, §4.2, `closing_pointer`; 5.5.4: "Terms MAY carry, in `closing_pointer`, one or more closing pointers, each naming an earlier agreement by its root"; §7, "The closing pointer's field"). The MOR lead's answer 6 of 30 November, to check; C, earlier choice 14.

- `[+ hash]`: the roots of the agreements these Terms attempt to dissolve, each the act id of that agreement's Terms act (E5), sorted, each once (E18). An empty list, one out of order, or a root twice is rejected under E18; an entry that is not 32 bytes, under E5.
- It is a knot (5.13.1), and the only field whose naming attempts to dissolve another agreement (§4.2). A root in key 21 and in `relies_on` (key 5) of the same Terms is **rejected** under E18 (the MOR lead's answer 5 of 30 November, to check; E18, "Closed and relied on").
- Whether a pointer dissolves the agreement it names is the grammar's (5.5.4), from other acts: the checker reads no more of it.

**Key 22, `amount`** (draft 26, §4.2, `amount`; 5.9.2: "Terms MAY carry, in `amount`, the price, in Money's own terms: a value in Money's value form, in its unit, named by fingerprint (Money, §2)"; §7, "The price's field"). The MOR lead's answer 6 of 30 November, to check: "key 22's form is Money draft 15's `amount`".

- Its form is Money draft 15's, `amount = [ unit: hash, value: uint ]` (`docs/money-redraft/MIR-money-draft-15.md`, at commit d0f77ae1, branch `claude/money-draft-15-udhm0j`, pull request 509: "unit: the act id of the unit's Text act; value in its smallest part"). The form follows Money's text as it stands at that commit; Money draft 15 is under review.
- It is held once (5.9.2: "It is held once"): one `amount`, not a list. Anything other than an array of exactly two items, a 32-byte `unit` and an unsigned `value`, is **rejected** under E19, the rule of the Terms' fields.
- How the Terms point to Money's sockets for settling it (5.9.2: "For how it is settled, it points to Money's sockets") has no byte here.

**E19. Presence** (draft 26, §4.2's "Required" column). Draft 26's §4.2 requires `parties`, `authors`, `body` and `previous` of every Terms act. The bullets on keys 0, 1, 17 and 18 and on a resolving update are retired with those keys (section 2, "Retired keys and values").

- `previous` (19) is required.
- `parties`, `authors` and `body` (2, 3, 4) are required in every Terms act.
- `envelope_at` (12) is written exactly when `envelope` (11) is; one without the other is rejected (§4.2, `envelope_at`).
- The keepers' socket (20) is written only beside `keeper` (8); key 20 without key 8 is rejected (the MOR lead's answer 2 of 30 November, to check).
- `amount` (22) holding anything but Money draft 15's form (section 4, key 22) is rejected.
- Every other field is optional.

**What Terms show by themselves** (the checker answers **invalid**, the rule named), in draft 26's order (§4.4, "One fault, one grammar rule", cases 2, 3 and 5; cases 6, 7, 8 and 9, and the second part of case 2, need other acts or a cMIP's answer: section 7, section 9; the codemeister's, to check):

1. Case 2, 5.2.1: the body's `words` (an act id is a fingerprint: 32 bytes, E5), then the `cmip` of the body's socket, of `completion` (key 6), of `condition`, and of each power's socket (in the order of `powers`), then of the keepers' socket (key 20), is not a fingerprint (§4.4, case 2; 5.2.1: "every cMIP named anywhere in a Terms act MUST be named by fingerprint"; the keepers' socket after each power's socket, C, earlier choice 15).
2. Case 3, for each role in `parties`, in their order: 5.10.1, its spot socket lacking, or 5.2.1, its spot's `cmip` not a fingerprint (E10).
3. *Retired*: case 4, 5.4.2 (as before the clean pass), is not given (section 2, "Retired keys and values"; the MOR lead's answer 1 of 30 November, to check). Draft 26 no longer gives case 4 (§1, **Numbering**).
4. Case 5, 5.3.1: an author is beyond the parties, or names a party named by role or as an agreement (E13), in the order of `authors`. Then, as 5.3.1 now says (the MOR lead's reading 6 of 20:41, `docs/lead/notes/2026-11-27-readings-for-p2.md`), the act's signer named by no party `[0, signer]` (E13, "A signer who is no party"). Leaving the signer out of `authors` is no case (5.3.1).
5. Case 7, 5.8.4: Terms that do not supply what a cMIP they name declares it needs. A cMIP declares it in its own published text, and a verifier reads it from that act (5.8.4). No byte of a Terms act says what a cMIP it names declares: the case is the grammar verifier's, not the checker's (section 9, step 7.7; C, earlier choice 11).

*Envelopes' rules for Terms that name an envelope are Envelopes': a checker of these bytes does not give them.*

**Notes the checker gives** (the act passes): an entry of `relies_on` that is not a fingerprint, left unread (5.2.3). The notes on a `what` of sort future, on a receiver's position, and the three of item 17 are retired, and not given (section 2, "Retired keys and values").

## 5. Statement (type 1)

```cddl
statement = {
  1 => hash,               ; terms: the Terms act it is made within (header: C4, C5)
  2 => kind,               ; E15 (header: C3; D1 where it is a socket)
  ? 3 => any,              ; content: as the kind requires; never for 0, 1 or 3
  ? 4 => who,              ; for: the agreement, by its root (E11) (header: A2)
  6 => [] / [hash],        ; previous
  ? 8 => [+ any],          ; relies_on: an entry that is not a fingerprint is left unread (header: C5)
  ? 9 => hash,             ; settlement: the Money act it is tied to (header: C5)
  ? 10 => [+ hash],        ; resolves: the list of the tips' ids; exactly for kind 3 (header: C5)
  ? 11 => hash,            ; continues: one of the entries of 10; exactly for kind 3 (header: C5)
  ? 12 => uint,            ; role: the role's position in the parties of the Terms key 1 names; only in kind 0, an assent
}
; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 5, 7
```

A Statement is made within the agreement whose Terms its key 1, `terms`, names (draft 26, §3.1, **Agreement**: "every Statement whose `terms` names it"). Key 0 (`agreement`), once required, and key 7 (`answers`) are retired (section 2, "Retired keys and values"); so is key 5 (`under`), after P18: an act made for an agreement carries `for` alone, "and the power is read from that agreement's own Terms" (draft 26, §1), and a Statement that carries key 5 is rejected (E4).

**Key 12, `role`** (draft 26, §4.3, `role`: "the position, among the parties of the Terms its `terms` names, of the role whose spot it fills (5.10.2)"; 5.10.2: "an assent that fills a spot names the role's position in `role` (§4.3)"; §7, "The assent's role field"). The MOR lead's answer 6 of 30 November, to check; C, item 25.

- `? 12 => uint`: the role's position in the `parties` of the Terms its `terms` names, counted from 0, as E13 counts authors. It is written bare: a role is named by its position and by nothing else (E10). Anything but an unsigned integer is rejected under E20.
- Only in an assent (kind 0). A Statement of any other kind that carries key 12 is **rejected** under E20 (the MOR lead's answer 2 of 30 November, to check: "both rejected (E20, E19)").
- Optional in the bytes: whether an assent fills a spot is its K5 cMIP's to see (5.10.2), not the bytes'.
- A position that names no role of those Terms (beyond the list, or an entry that names a signer or an agreement) is the K5 cMIP's, answered **not valid**; it is no case of invalid here, and the checker gives none (the MOR lead's answer 3 of 30 November, to check: "As leaned: the K5 cMIP's, answered not valid").
- In one signing, key 12 is among the keys whose bytes must be the same (E24).

**E20. Presence** (draft 26, §4.3).

- `terms`, `kind` and `previous` are required.
- `role` (12) is written only in an assent (kind 0); in a Statement of another kind it is rejected (above).
- `for` (4) is written alone, or not at all: key 5, `under`, is retired, and a Statement that carries it is rejected (E4; section 2). *The codemeister after P18; the line it replaces read "`for` and `under` are written together, or neither".* *P18 (2 December): draft 26's §4.3 gives `for` alone ("`for` | no |") and no `under` (§1: "One field is no longer given: `under`, which a Statement carried beside `for`"); key 5 and this line are the codemeister's to retire (the report, "For the codemeister"); until then the bytes stand as written.*
- `content` is left out for an assent, a counter signature and a resolve (§4.3: "An assent's `content` is empty", and a counter signature's and a resolve's too); written there, the act is rejected. For a contest it is optional, any value, and not read by the grammar rules (§4.3, "these grammar rules do not read its `content`"; kind 2 kept, E15). For a K7 kind it is as that cMIP says: optional, any value. "By fingerprint or inline as the kind says": a fingerprint is written as `hash`, inline as any value; the bytes do not tell them apart, the kind's cMIP does. **[lead]**
- **A resolve** (kind 3) carries `resolves` and `continues`, `continues` one of the entries of `resolves`; one that lacks either is rejected. No Statement of another kind carries `resolves` or `continues`: one that does is rejected (§4.1's table: "a field the act does not carry, being what it is (`resolves` or `continues` on a Statement of another kind than `resolve`; `role` on a Statement of another kind than `assent`)" is not an Agreements act). So, for a Statement, `resolves` without `continues` cannot be written. A resolve MAY carry `for` (made for the agreement under a power of sort `resolves`, 5.12.5), `relies_on` and `settlement` (*the codemeister after P18*: `under` gone with key 5), as §4.3 said before P18 (its `resolves` row, as P17 left it: "MAY carry `for` and `under` (a resolve made under a power to resolve, §5.12), `relies_on` and `settlement`"; *P18*: "MAY carry `for` (a resolve made for the agreement under a power to resolve, §5.12), `relies_on` and `settlement`").
- `resolves` is the list of the tips' ids (5.12.4), and `continues` is one of its entries (§4.3).

A Statement shows no case of invalid by itself: the one draft 26 lists for a Statement (§4.4, case 6; 5.7.1) needs the acts held (section 7).

## 6. The report

A report is the MICS's act type, defined once, in the MICS's report block (draft 26, §2; *P11*: draft 26's §3.1 **Report** and §4.3's paragraph on reports left it for the MICS). Its bytes, a call's reference, its lines and how a report is read go with the block to the MICS. This text gives a report no bytes, and its checker answers an act under the block's hash **not this encoding** (E2). Encoding 2's section 6 (E21, E22) stays where it is, as the record of the block's fourth proposal; nothing in this text reads it.

*P11: K6 left draft 26 for Money; the sentence that follows is of draft 26 as before the clean pass.* What draft 26 asked of a leg report was in K6's row (§6): the acts it relied on are named by act id (E5), each amount as Money writes one. Those bytes are the MICS's to give.

## 7. Among the acts held

A checker handed several acts reads them as the acts a verifier holds. It reads four things among them: what `previous` names (E23), what `body` names (E25), what a Statement's `terms` names (E27, §4.4's case 9), and what a power's pair names in `spec` (E28, in section 3; 5.2.6, at case 2, after E25).

**E23. `previous`** (draft 26, 5.7.1; §4.4, case 6). For each Terms act and Statement whose `previous` names an act among them:

- **The same agreement.** For a Statement, "the same agreement" is the Terms its key 1, `terms`, names; for a Terms act, its own act id, the root of the agreement it is (§3.1, **Agreement**: "every Statement whose `terms` names it"; C, section 3, row 19). A Statement's key 0, which E23 read before, is retired (section 2).
- Where the act named opens and is a Terms act or a Statement of this encoding, by the same signer (the outside's field 0), within the same agreement, nothing is found.
- Where it is held and **cannot be opened** (a private act held without its key), what it is cannot be read: the act counts, its signer's line is **unchecked** before it (5.7.1), a note, and the act is **not invalid**.
- Otherwise the act is **invalid** (5.7.1): `previous` names an act of another signer, an act within another agreement, a report, a payment, an act of another specification (a Text act among them), or an act held that is **rejected** (a record that is no Terms act and no Statement, 5.7.1: "An act held that is not an Agreements act … an act whose `previous` names it is **invalid**").

Where `previous` names no act held, the act counts and its signer's line is unchecked before it (5.7.1): a note. Where its `previous` names nothing (`[]`), nothing is checked. *Whether two acts are a fork (two acts of one signer naming the same `previous`, 5.7.2) is the grammar's, and the checker does not answer it: it passes both tips.*

**E25. The act `body` names** (draft 26, 5.2.2; §4.4, case 2, its last part). For each Terms act with a `body` whose `words` is a fingerprint:

- Where the act it names is held, opens, and is a **Text act**, nothing is found. A Text act is an act under a Text spec hash, `TEXT` (below), of type 0, whose payload is as that Text draft's Part three gives it (Text, rule 14 and "Text act (type 0)"). The checker reads nothing else of it: not its words, not its signer, not whether it came first (5.2.2: "naming it by its act id is all that this asks").
- "A Text act invalid under Text's own grammar rules is no Text act here" (5.2.2). **The checker applies Text's own grammar rules** to the act `body` names, as Text's checker would for that draft: an act Text's rules make invalid is not a Text act, so the Terms are **invalid** (5.2.2). C, earlier choice 13, kept (section 11, item 13). *Not taken: the checker reads the spec hash, the type and the payload's form only, and Text's other rules are the grammar verifier's.*
- Where the act it names is held, opens, and is not a Text act (an act under another spec hash, of another type, or with a payload Text does not give), the Terms are **invalid** (5.2.2: "Where the act `body` names is held and is not a Text act, the Terms are **invalid**").
- Where the act it names is **not held**, or is held and **cannot be opened** (a private Text act, held without its key), the Terms are **not invalid**: "whether the Terms are invalid under 5.2.2 is **unchecked**, with a note of what is lacking; where several acts are checked together, the note names each" (5.2.5). The checker passes the act with a note naming 5.2.5 (draft 26, §4.4, case 2: "the note of what is lacking names 5.2.5") and the act lacking, by its act id, and whether it is not held or held and not opened; handed several Terms acts, it gives each its own note, each naming the act it lacks.
- Where that act is disowned by its signer's key change (Identity, rule 34), "the Terms stand, and they are **unchecked** as to their words" (5.2.5). A key change is the identity chain's to show (E1), not one act's bytes: the checker gives no answer about it, and the note is the grammar verifier's.
- **`TEXT`**: the spec hash of any draft of Text, each listed here. Held in the repository: Text draft 11 (`spec/MIR-text-draft-11.md`, the LATEST); MIR Text drafts 6 to 10 and MIP Text drafts 6 and 7 (`spec/archive/`). `TEXT` is the spec hashes of the MIR files of Text drafts 6 to 11; the MIP Text files are left out, their texts defining no Text act (a search for "Text act" in them finds none). C, earlier choice 10, kept (section 11, item 10). Each value is computed by E2's recipe from its file, by the core library's `Spec::mir_file_hash`:

  | Text draft | File | Spec hash |
  | --- | --- | --- |
  | 6 | `spec/archive/MIR-text-draft-6.md` | `386b80427f227e970946c4fa1b2c6286adc9e2aa8f8f4ebd34427bf030aa6765` |
  | 7 | `spec/archive/MIR-text-draft-7.md` | `c2e3e83e7c6145a3b30f2e8be49b61c4bc8a25ba49f69a9f9e378af321a53179` |
  | 8 | `spec/archive/MIR-text-draft-8.md` | `e03180b4117af068aac8733335ac2dd908d01e731184da0df2020ea522de093a` |
  | 9 | `spec/archive/MIR-text-draft-9.md` | `12de8b8e60aa3b058c48f977759e3a946302a53db3730b90beff3a2fbece8989` |
  | 10 | `spec/archive/MIR-text-draft-10.md` | `20f0289ac20c43163097518db30fbdb544a70e8df62e9abc220543a6dd5d02af` |
  | 11 | `spec/MIR-text-draft-11.md` | `7835d789f6e9cbb3a089620deea1ca73c591617a10a414bc47bb58ed9063b478` |

  Drafts of Text not held in `spec/` (drafts 1 to 5) are listed as missing, not as values. After the change to Development ("A specification is a Text act, named by its id", the ledger, 27 November, 14:47–14:52), the words act is named by its act id and this list goes.

**E27. What a Statement's `terms` names** (draft 26, 5.2.4: "a Statement, through the Terms its `terms` names, by their `body`. An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked** (§3.6)"; §4.4, case 9). The MOR lead's answer 4 of 30 November, to check ("As leaned: yes, E27"); C, item 24. For each Statement whose `terms` (key 1) names an act among those held:

- Where the act it names opens and is a Terms act of this encoding (under `SPEC_DRAFT_26`, type 0), nothing is found here.
- Where the act it names opens and is not a Terms act of this encoding (a Statement, a Text act, a report, a payment, an act under another spec hash or of another type), the Statement is **invalid** under 5.2.4: its route reaches no text.
- Where the act it names is not held, or is held and cannot be opened, the Statement is not invalid: a note, **unchecked**, naming 5.2.4 and the act lacking, by its act id, and whether it is not held or held and not opened. The checker does not check it.
- Terms whose `body` reaches no text stay case 2, under 5.2.2 (E25): §4.4, case 9: "A Terms act whose `body` reaches none is case 2."

## 8. One signing

**E24. One signing of an agreement** (draft 26, 5.1.2, "Which acts are one signing"). The core has no act signed by several at once (MICS: "One signer per act"). So an agreement that signs by all its signers signs by one act of each: Statements whose payloads have the same bytes under the keys 1 (`terms`), 2 (`kind`), 3 (`content`), 4 (`for`), 9 (`settlement`), 10 (`resolves`), 11 (`continues`) and 12 (`role`), a key absent in one being absent in the other; their `previous` and `relies_on` may differ. Whether their signers are that agreement's signers is the grammar's. *P17: draft 26's 5.1.2 reads "Those acts are one signing of x where they are the same act but for their signer and their place in that signer's own line; their `previous` and `relies_on` may differ"; keys 0 and 7 are retired (section 2, "Retired keys and values"). P18: 5.1.2's sentence "Where an act's `for` names an agreement, its `under` MUST name Terms of that agreement" is gone with the field; 5.1.2 now reads "The power is read from x's own Terms, and from no other Terms"; key 5 among the keys that must match is the codemeister's to retire (the report). The codemeister after P18: key 5 out of the list, retired (section 2).*

**Building an act, ready to sign.** A client builds the payload, writes sets in their order, and refuses what would be rejected, naming the rule. The existing everyday act seals and signs it, with its place in the signer's sequence, under the spec hash and type of E2. The core library's builders and checker (`Terms::to_payload`, `Statement::to_payload`, `check`, `check_held`, `tools/agreements-check`, and their WebAssembly bindings) are encoding 2's: none is yet written for encoding 3, and this text changes no code.

## 9. What the checker answers

For one act, in this order, the first failing step giving the answer (invalid beats unknown):

1. The bytes are an act of the act format: **rejected**, Envelopes rule 1 (or 2, 5).
2. It opens: a private act and no key, **cannot open** (Envelopes rule 10); the lock or the commitment fails, **rejected**, Envelopes rule 3; its inside's shape or text, **rejected**, Envelopes rule 1 or 5.
3. Its spec hash and type (E2): another spec, **not this encoding**; another type, **rejected**, E2.
4. An everyday act (E1, E3): no signer, **rejected**, E1; `prev` absent or of two entries, **rejected**, Envelopes rule 13; `objects` or `acks`, **rejected**, E3.
5. The signature (E1): does not verify, **rejected**, E1; a scheme not implemented, remembered.
6. The payload (E4 to E20, and E28's first bullet, a pair naming `SPEC_DRAFT_26`): **rejected**, the rule named (draft 26, §4.4, case 1: "Not an Agreements act").
7. **Invalid** (draft 26, §4.4, cases 2 to 9), every case found listed in `invalid`, in this order, and `rule` the first of them:
   1. case 2, 5.2.1: what is not a fingerprint, in section 4's order (its item 1); then, with several acts, 5.2.2: the act `body` names, held, opened, and not a Text act (E25); then, with several acts, 5.2.6: the act each power's pair names in `spec`, held, opened, and not a Text act (E28, its second bullet), one case for each such power, in the order of `powers` (draft 26, §4.4, case 2: "then the act `body` names (5.2.2), and the act each power's pair names as a specification (5.2.6), in the order of `powers`, held and not a Text act"; the codemeister's, to check, the report, "For the codemeister", item 2);
   2. case 3, 5.10.1 and 5.2.1: each role, in the order of `parties` (section 4, item 2);
   3. *retired*: case 4, 5.4.2 (as before the clean pass), is not given (section 4, item 3; section 2, "Retired keys and values");
   4. case 5, 5.3.1: each author at fault, in the order of `authors`; then the act's signer named by no party `[0, signer]` (5.3.1: "so are Terms whose signer is not one of the parties they name as signers"; the MOR lead's reading 6 of 20:41, `docs/lead/notes/2026-11-27-readings-for-p2.md`; E13; section 4, item 4). No step asks that `authors` name the signer (5.3.1: "No Terms are invalid for leaving their signer out of `authors`");
   5. case 6, 5.7.1: with several acts, `previous` among the acts held (E23);
   6. *gone* (P17): the line that gave case 7 as not given; case 7 is step 7.7's, and the number is kept;
   7. case 7, 5.8.4 (P15: the declared need, which P14's text gave under 5.8.6 and §4.4's case 8, is now 5.8.4's and case 7's: "Terms that do not supply what a cMIP they name, in any socket, declares it needs (an anchoring, a keeper) are **invalid** (§4.4, case 7)"; case 8 keeps 5.8.6's "the case it names, of a condition in time that names no anchoring the Terms state, or another anchoring than theirs"; both quoted as draft 26 reads at 3d887056, where P15 quoted "(a clock, a keeper)" and "names no clock the Terms state, or another clock than theirs": the codemeister's, to check, the report, "For the codemeister", item 2): **the grammar verifier's, not the checker's** (C, earlier choice 11, kept; section 11, item 11). Draft 26 says where the need is declared: "A cMIP declares what it needs in its own published text, in the form Development gives (§2, §7), and a verifier reads it from that act; where the verifier lacks the cMIP, this rule is **unchecked** for it" (5.8.4). No byte of the Terms act shows it, and the form is Development's, not yet fixed (draft 26, §7, "How a cMIP declares what it needs"). The grammar verifier, which reads each cMIP's act, gives the case; the checker gives no case 7 and no note, and an act that would show it passes this step. *Not taken: the checker handed, beside the acts, each named cMIP's own published act, reading its declaration and finding the case itself.*
   8. case 8, 5.8.6: not given by the checker; which anchoring a condition in time names is in its socket's parameters, which only that cMIP reads (E7); the grammar verifier gives it, from the K4 cMIP's answer (the codemeister's, to check); *P20: case 8 now reads "of a condition in time that names no anchoring the Terms state, or another anchoring than theirs", and 5.8.4's parenthesis "(an anchoring, a keeper)"; the step's own wording the codemeister's (E6's note);* *the codemeister's, to check (the report, "For the codemeister", item 2): "which anchoring", where it read "which clock";*
   9. case 9, 5.2.4: with several acts, a Statement whose `terms` names an act held, opened, and not a Terms act of this encoding (E27; the MOR lead's answer 4 of 30 November, to check).
8. A scheme not implemented: **unknown**, E1. Otherwise **pass**, with the notes: section 4's; E23's (a signer's line unchecked before the act, where `previous` names an act not held, or held and not opened); E25's, with several acts (the act `body` names not held, or held and not opened: unchecked, naming 5.2.5 and that act, draft 26, §4.4, case 2: "the note of what is lacking names 5.2.5"; the codemeister's, to check); and E27's (the act a Statement's `terms` names not held, or held and not opened: unchecked, naming 5.2.4 and that act); and E28's, with several acts (the act a power's pair names in `spec` not held, or held and not opened: unchecked, naming 5.2.6 and those 32 bytes, 5.2.6: "Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words."; the codemeister's, to check, the report, "For the codemeister", item 3; §4.2, `powers`, before). *"With several acts"*: the codemeister's, to check (the report, "For the codemeister", item 6; the MOR lead's answer 4 to the codemeister's six of 19:30, 2 December: "only with several acts"): handed one act, the checker gives neither E25's note nor E28's.

**One fault, one rule** (draft 26, §4.4). Before the payload, a fault is rejected under the act format's rules or this text's rules of the act: E1 for a signer lacking or a signature that does not verify, E2 for a type, E3 for `objects` or `acks` (steps 3 to 5). In the payload, a fault is rejected under the rule that gives the form of the field it is in, the innermost: E9 for a party (its signer's fingerprint included), E10 for a role's map, E7 for a socket wherever it sits (a role's spot, a power's rule, the body's socket, the keepers' socket), E8 for the body, E11 for `for` (its retired form `[0, signer: hash]` included), E13 for an author, E14 for a power (power sort 4 included, and a pair of any length but two, or whose first item is not 32 bytes, or whose second is not an unsigned integer), E28 for a pair whose `spec` is `SPEC_DRAFT_26`, E15 for a Statement's kind, E17 for `previous`, E6 for a keeper and an anchoring (key 8's form: a list of identifiers, section 4); E5 only for a field whose form is a bare fingerprint (`envelope`, `envelope_at`, `continues`, `settlement`, an entry of `resolves` or of `closing_pointer`); E18 for a list's emptiness, order and repeats, a keeper list present and empty included (the MOR lead's answer 1 to the codemeister of 20:41, `docs/lead/notes/2026-11-27-readings-for-p2.md`), and a root both in `closing_pointer` and in `relies_on` (the MOR lead's answer 5 of 30 November, to check); E4 for a key, a retired key included (a Statement's key 5, `under`, among them); E19 for the presence of the Terms' fields, the keepers' socket without `keeper`, and `amount`'s form; E20 for the presence of a Statement's fields, and `role` not an unsigned integer or in a Statement of another kind than an assent (the MOR lead's answer 2 of 30 November, to check). A fault that fits two grammar rules is invalid under one (§4.4, its last paragraph): 5.2.1 for a body or a cMIP not named by fingerprint, the keepers' socket's included, 5.10.1 for a role's spot socket lacking; among the acts held, 5.2.2 under E25, then 5.2.6 under E28 for a pair whose `spec` names an act held, opened and not a Text act, at case 2 after the body's words and the cMIPs not named by fingerprint (5.2.1) and after the act `body` names (5.2.2), one case for each such power in the order of `powers` (draft 26, §4.4, case 2: "and the act each power's pair names as a specification (5.2.6), in the order of `powers`, held and not a Text act"; the codemeister's, to check, the report, "For the codemeister", item 2; before, no answer and no note, section 11, item 33), 5.7.1 under E23, and 5.2.4 under E27; a Terms act whose signer is named by no party `[0, signer]`, 5.3.1, at case 5, after the authors (the MOR lead's reading 6 of 20:41, the same note). A note names its grammar rule as an invalid case does: the note on the words (E25) names 5.2.5 (draft 26, §4.4, case 2: "the note of what is lacking names 5.2.5"; the codemeister's, to check; 5.2.2 before, on the MOR lead's answer 2 to the codemeister of 20:41, the same note: "5.2.2 names the fault on a words note"); the note on `previous` (E23), 5.7.1; the note on what a Statement's `terms` names (E27), 5.2.4; the note on what a power's pair names in `spec` (E28), 5.2.6 (draft 26, §4.4, case 2: "the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification."; 5.2.6: "Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words."; the codemeister's, to check, the report, "For the codemeister", item 3); *before, kept as the record:* §4.2 (`powers`), "§4.4's case 2 names the note's rule for `body` alone".

**Several faults.** Where an act is rejected for several faults, the checker names the first it meets and stops; which one is not fixed by this text, so each rejected vector has one fault only. Where an act shows several cases of invalid, all are listed, in step 7's order, and the first is named, as §4.4 asks of a verifier that names one.

**The answer is written**: `{ verdict, act, id, signer, rule, says, invalid: [{ rule, says }], notes: [{ rule, says }] }`, `verdict` one of `pass`, `rejected`, `invalid`, `unknown`, `cannot open`, `not this encoding`. These words are the checker's: the grammar's answer words (shown, not shown, unchecked, invalid; valid, not valid, fork; with their qualifiers, draft 26, §3.6; "late" and "per keeper" are no longer draft 26's, P8; "in force" is no longer draft 26's, P11) are the grammar verifier's.

## 10. The encoding tasks of draft 26, item by item

Draft 26 gives no list of tasks for the encoding, as draft 25's section 10 did. It names the encoding in four places, and leaves it the bytes of the values in §7 that reach an act. Each, then each item of encoding 2's section 10, re-read.

**Where draft 26 names the encoding.**

1. **§4.1, "How each kind is written as bytes is the encoding's (encoding 3)."** Section 3: E5 (fingerprint), E6 (identifier: a keeper, an anchoring; `clock` before, the codemeister's, to check, the report, "For the codemeister", item 2), E7 (socket), E8 to E17 (E12 and E16 retired), E28 (a power's sort naming another layer's act type, the pair of E14); the words of §4.1 written as small numbers (E14, E15); an amount in Money draft 15's form (section 4, key 22).
2. **§4.1, the set of acts: "Its bytes and its label are the encoding's (encoding 3)." (as before the clean pass)** *P11: no longer draft 26's.* *Retired* (section 2, "Retired keys and values").
3. **§4.4, case 1, "under the encoding's rule that gives the form at fault".** Section 9, "One fault, one rule".
4. **§4.4, its last paragraph (as before P15; P15 puts it in §4.1's table, first row, "**not an Agreements act** (§4.4, case 1): it never reaches the grammar rules"): "A field whose bytes are of the wrong kind is not an Agreements act, under the encoding's rule that gives that field's form, and under no grammar rule."** The same.

**§7's values, where they reach bytes.**

5. **The set of acts: its hash and its label.** *Retired* (section 2).
6. **Which fields take the set form.** *Retired* (section 2): no field holds a set's value.
7. **The empty set.** *Retired* (section 2).
8. **How Terms name their anchoring.** Key 9, 32 bytes, kept from encoding 2, and it stands (E6); what identifies the anchoring named is the anchoring task's (draft 26, §7: "What identifies the anchoring named, and whether the `anchoring` field stands as written"; 5.8.5). *The codemeister's, to check (the report, "For the codemeister", item 2): before, "How Terms name their clock", "what identifies a clock is the layer's".* *P20: draft 26's §7 now reads "How Terms name their anchoring", "What identifies the anchoring named, and whether the `anchoring` field stands as written", and "How an act is anchored", the anchoring task's (Development, task 11); key 9 unchanged (E6's note).*
9. **How a cMIP declares what it needs.** In the cMIP's own published text, read from that act (5.8.4; 5.8.6 before P15), in a form Development fixes; not in a Terms act's bytes; case 7 the grammar verifier's (section 9, step 7.7).
10. **How far a verifier follows.** *P11: no longer in draft 26's §7 (it went with 5.1.4).* Not in these bytes: the grammar verifier's. The checker follows nothing beyond one `previous` and one `body` (E23, E25).

*Values of draft 26's §7 written after this list:* **the keepers' cMIP** (P6), key 20 (section 4; section 11, item 15); **the closing pointer's field** (P8, in place of P6's "which field of a first act names an earlier agreement"), key 21 (section 4; section 11, item 14); **how an act is anchored** (P8; draft 26's §7, "How an act is anchored"), the anchoring task's (Development, task 11), no byte of these acts (the codemeister's, to check, the report, "For the codemeister", item 2; before, "how an act is anchored to a clock (P8), the clock's layer's"); **the price's field** (P12), key 22 (section 4; section 11, item 21); **the assent's role field** (P15), Statement key 12 (section 5; section 11, item 25). None renumbers the list.

**Encoding 2's section 10, re-read against draft 26.**

11. **Each field's kind** (encoding 2, item 1). Changes: the identifier is a keeper's or an anchoring's (E6; `clock` before, the codemeister's, to check, the report, "For the codemeister", item 2); the words are an act id (E8); the set of acts was a new kind, retired (section 2). The three exceptions that reach the grammar rules are §4.1's: a body's words or a socket's cMIP not a fingerprint (invalid, 5.2.1); a role's sort or `what` (invalid, 5.10.1); an entry of `relies_on` not a fingerprint (left unread, 5.2.3). *P12*: §4.1 now gives two, the role's having left (open item 23).
12. **Required and optional fields** (item 2). Stays, cited to §4.2 and §4.3 (E19, E20); P8: the Terms resolving update is no longer draft 26's (open item 16).
13. **Lists** (item 3). Changes: a report's `relies_on` and `lines` go with the report; the keeper list is new: always a list, sorted, each keeper once (E18).
14. **The entries of `parties`** (item 4). Stays (E9, E10, E13); E12 retired.
15. **Fingerprints** (item 5). Changes: the core's tags in this text are `MOR/act` and `MOR/spec`; `MOR/work` goes with the body's work hash; the set of acts, and its label, retired.
16. **`for` and `under`** (item 6). Changed (the codemeister after P18): `under`, Statement key 5, retired; `for` in one form, `[2, root: hash]` (E11; section 2). *P18: `under` is no longer draft 26's (§1, §4.3), and `for` names an agreement only: for the codemeister (the report, "For the codemeister").*
17. **A call** (item 7). *Retired* (E16; section 2): its form is the MICS block's.
18. **A report** (item 8). Goes: the MICS's (section 6).
19. **An amount** (item 9). Goes from this text with the report's lines; Money writes one. The price in Terms, key 22, is written in Money draft 15's form (section 4).
20. **A payment and a settlement** (item 10). Stays, cited to 5.9.1 (and 5.11.7, as before the clean pass): a settlement is named by its Money act's id (E5); the buyer's assent and the payment are two acts.
21. **Signatures by several people** (item 11). Stays: one act by each signer, matched as E24 says (5.1.2).
22. **The parts for machines of a body** (item 12). Stays: a cMIP's output (K1), not bytes of an act.
23. **The place's answer, the anchoring's answer, an envelope and its chain** (item 13). Changes: what a keeper holds (P8: a keeper keeps no record in draft 26, 5.8.1) and an act's anchoring are another layer's (the anchoring task's, Development, task 11), not fields of these acts; this encoding writes only `keeper` and `anchoring` as identifiers (E6) (the codemeister's, to check, the report, "For the codemeister", item 2; before, "the clock's answer", "the clock's anchorings", "`keeper` and `clock`"), and `envelope` and `envelope_at` as act ids (E5). The checker gives no answer about `envelope_at`: Envelopes' rules for such Terms are Envelopes' (section 4).
24. **What a verifier is told** (item 14). Stays: the grammar verifier's input, not an act's bytes.
25. **The answer words** (item 15). Stays (section 9).
26. **Limits on untrusted input** (item 16). Stays: none beyond the act format's (no data item deeper than 128 levels, Envelopes rule 2).
27. **Vectors for a late update** (item 17). *Withdrawn by P8*: draft 26 has no updates and no lateness (5.5.1); vectors for two endings (5.5.5) read the namings in the bytes, `body` and `closing_pointer` among them (5.13.1).
28. **Vectors for the baker's rights** (item 18). Stays: they need the envelope's chain; Envelopes'.
29. **The field `envelope_at`** (item 19). Stays: key 12, exactly when key 11 is (E19).

## 11. The choices marked [lead], re-read against draft 26

Each was encoding 2's, the simplest that fits the act format in force, and the MOR lead's to take or change. Each is kept, dropped, or listed open.

1. The spec hash is computed as the core computes a MIR's (E2). **Kept**, for `SPEC_DRAFT_26`.
2. The report is written under the block's fourth proposal's spec hash. **Dropped**: the report is the MICS's (section 6).
3. No `objects` and no `acks` (E3). **Kept**; `refs` and `prev` are knots (5.13.1).
4. Closed maps: an unknown field is rejected (E4). **Kept**; draft 26 says so (§4).
5. The body's words are named by work hash (E5). **Dropped**: the words are a Text act, named by its act id (5.2.2; E5, E8).
6. A place and an anchoring (encoding 2's clock) are named by a 32-byte identifier (E6). **Changed**: the place is the keeper, one or several, written always as a sorted list; a keeper's identifier is the relay's own, the operator's identity hash its labelled stand-in until Identity and Envelopes give it (E6; the MOR lead's answer 9 of 30 November, to check); the anchoring's 32 bytes are kept, and key 9 stands (E6). *`anchoring` where this item said `clock`: the codemeister's, to check (the report, "For the codemeister", item 2).*
7. A socket is `[cmip, params]`, `null` for none; an empty socket is the field left out (E7). **Kept**.
8. The words of the text (kinds, from whom) are written as small numbers; the resolve is kind 3 of a Statement, as `resolves` is kind 3 of a power (E14, E15). **Kept**; the role's sorts (E10) and a call's numbers (E16) **retired** (the MOR lead's answer 1 of 30 November, to check; section 2).
9. A role is named by its position in `parties`, and carries no label (E10, E13; an assent's `role`, Statement key 12). **Kept**.
10. A power of sort `replaces` is written (4), and left unread (E14). **Retired** (the MOR lead's answer 1 of 30 November, to check; section 2): draft 26 no longer gives the sort (§4.2, `powers`).
11. A K7 kind is a socket, with parameters (E15). **Kept**.
12. One call per task (E16). **Retired**, with a call's form (the MOR lead's answer 1 of 30 November, to check; section 2): calls are the MICS's report block's.
13. Sets are sorted, each entry once; an empty list is never written (E18). **Kept**; the keeper list is one of these sets.
14. A Terms act with `resolves` and no `continues` needs parties, authors and body (E19). **No longer a choice**, and since P8 no longer draft 26's: Terms carry no `resolves` (§4.2); every Terms act needs parties, authors and body (§4.2, "Required"); item 16 below.
15. A contest's content, and a K7 kind's, is any value, by fingerprint or inline (E20). **Kept**.
16. A report names one call, by `[act]` or `[act, task]` (E21). **Dropped**: the MICS's.
17. "Still owed" is named by `[report, line]` (E22). **Dropped**: the MICS's.
18. The receiver's two forms are `[0, position]` and `[2, root]`, E11's first items (E12). **Kept**; draft 26 said the two forms are "told apart in the bytes, not by guessing" (as before the clean pass) (5.1.3); *P11*: `receiver` is no longer draft 26's. **Retired**, with E12 and Terms key 10 (the MOR lead's answer 1 of 30 November, to check; section 2).
19. A resolving update of Terms may carry `relies_on` (E19). **No longer draft 26's** (P8): a resolve is a Statement only, and "MAY carry `for` and `under` (a resolve made under a power to resolve, §5.12), `relies_on` and `settlement`" (§4.3, the `resolves` row, as P11 left it); item 16 below.

**Open in this text before 30 November** (listed in the trace, under M8's "Open", by its numbers). Each is now marked **Taken** or **Retired**, with the answer it rests on: the codemeister's bytes, as the MOR lead answered them on 30 November (`docs/lead/notes/2026-11-30-answers-impact-sheet.md`), each the lead's, to check; "C" is part 3 of the impact sheet (`docs/code/impact-form-pass.md`, branch `claude/agreements-impact-sheet-4czo79`). The words after each mark are the item as it stood before, kept as the record. No item is renumbered.

1. **Retired** (the MOR lead's answer 1 of 30 November, to check; C, earlier choice 1; section 2). The set's label. *Open: for the codemeister, who proposes.* The label, the joining and the empty set are this text's, fixed by the codemeister's proposal and written here before any vector of a set; until written, no verifier conforms to `SPEC_DRAFT_26` on a set (section 3, "Before any vector").
2. **Retired** (the MOR lead's answer 1 of 30 November, to check; C, earlier choice 2; section 2). How a set's members are joined, and so the empty set's value. *Open: for the codemeister, who proposes*, as item 1 says.
3. **Retired** (the MOR lead's answer 1 of 30 November, to check; C, earlier choice 3; section 2): E26 is never given. Whether the set's rule is a row of E5 or an E-rule of its own (E26). *Open: for the codemeister, who proposes.*
4. **Retired** (the MOR lead's answer 1 of 30 November, to check; section 2): no field holds a set's value. Which fields may hold a set's value. *Read*: no grammar field; a cMIP's parameters may (section 3).
5. **Taken**: one form, always a list (section 4, key 8), the keepers' socket under a key of its own, key 20 (the MOR lead's answer 6 of 30 November, to check). The keeper field's form, for one keeper and for several. *Read*: one form, always a list (section 4, key 8).
6. **Taken**: sorted, each keeper once; empty, E18's fault (E18), as read (the MOR lead's readings of 27 November and his answer 1 of 20:41, below). Whether the keeper list is sorted. *Read*: sorted, each keeper once; empty, E18's fault (E18).
7. **Taken**: the relay's own identifier, the operator's identity hash a labelled stand-in until Identity and Envelopes give it (E6; the MOR lead's answer 9 of 30 November, to check). What a keeper's identifier is the hash of. *Open: for the codemeister, who proposes.*
8. **Taken**: key 9, 32 bytes (E6), as read (the MOR lead's readings of 27 November, below). Whether key 9 stands as 32 bytes. *Read*: kept, 32 bytes (E6). Draft 26's §7 still lists how Terms name their anchoring as open ("How Terms name their anchoring"). *`anchoring` where this item said `clock`: the codemeister's, to check (the report, "For the codemeister", item 2).*
9. **Taken**: draft 26's 5.2.5 answers it (E25). Whether a `words` act held without its key, or not held, gives a note or nothing. *Answered by draft 26's 5.2.5* (5.2.2 before P15): unchecked, with a note of what is lacking, each act named (E25).
10. **Taken**: the MIR files of Text drafts 6 to 11, six values, written in E25 (C, earlier choice 10, kept; the MOR lead's closing line of 30 November, "one session writes encoding 3's keys again on the text as it stands", to check). Which spec hashes are `TEXT`. *Read*: every Text draft, listed in E25; the values are the codemeister's to compute; after the change to Development the list goes (E25).
11. **Taken**: the grammar verifier's, not the checker's, case 7, 5.8.4 (section 9, step 7.7; C, earlier choice 11, kept and rewritten to draft 26's numbers). How a checker reads a cMIP's declared needs from the cMIP's own published act (5.8.4; 5.8.6 before P15), in the form Development fixes, and whether the checker or only the grammar verifier gives case 7 (case 8 before P15). *Open: for the codemeister, who proposes, and for Nobody, allegedly.*
12. **Taken**: `SPEC_DRAFT_26` checked: recomputed by `Spec::mir_file_hash`, it is the value E2 gives. `SPEC_DRAFT_26`: not a choice; computed by M11 once the text was final, again by N1 after wave four, by P3 after wave five, by P5 after it, by P6, by P7, and by P8, and given in E2. *For the codemeister, who checks it.*
13. **Taken**: the checker applies Text's own rules to the words (E25; C, earlier choice 13, kept). Whether the checker applies Text's own grammar rules to the act `body` names (E25, "A Text act invalid under Text's own grammar rules is no Text act here", 5.2.2). *Open: for the codemeister, who proposes.*
14. **Taken**: Terms key 21, `closing_pointer`, `[+ hash]`, the roots, sorted, each once; a root also in `relies_on` rejected under E18 (section 4; the MOR lead's answer 6 of 30 November, to check; answer 5; C, earlier choice 14). **The closing pointer's field** (draft 26, §4.2, `closing_pointer`; 5.5.4: "Terms MAY carry, in `closing_pointer`, one or more closing pointers, each naming an earlier agreement by its root"; §7, "The closing pointer's field"). *Open: for the codemeister, who proposes; nothing chosen.* Draft 26 calls the field `closing_pointer`; its name and its key are the codemeister's to propose (the ledger, "The closing pointer: no longer valid, and it once existed", 28 November, 09:05–09:09, its "Arrived at" line the MOR lead's, to check). Its form: one or several roots (the MOR lead's reading B20), so a list, and a set (E18), is the reading that fits; whether it is written so is the codemeister's. It is a knot (5.13.1). *P12*: kept; the header translates it in its line C5, an entry written `no longer valid`. *P6's item 14, "Which field of a first act names an earlier agreement", is withdrawn: draft 26 now gives the field (the MOR lead's "Which naming closes, 09:08", `docs/lead/notes/2026-11-28-ground-for-p8.md`, to check).*
15. **Taken**: Terms key 20, a socket, only beside key 8 (rejected under E19 without it), its `cmip` not a fingerprint invalid under 5.2.1, case 2, after each power's socket (section 4; the MOR lead's answer 6 of 30 November, to check; answer 2; C, earlier choice 15). The keepers' cMIP (draft 26, §4.2, `keeper`: "Beside them, a socket (task K9): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3)"; 5.8.3; §6, K9; §7). *Open: for the codemeister, who proposes; nothing chosen.* Where it is named: inside key 8 beside the list (then key 8 is no longer a bare list, item 5), or under a key of its own (the MOR lead's reading 21 of the sixth attack: key 20, a stand-in until the MICS gives the header's form, to check). That it is a socket of its own, beside the keeper list, is his (the ledger, "Keepers: cross verification by default, a socket to lift it", 27 November, 23:52, to 28 November, 00:00: "It’s own socket makes sense."); empty, the default is cross verification, every keeper named (5.8.3), and a cMIP in it lifts it. Its form: a socket as E7 writes one, empty left out (E7's defaults then name 5.8.3). What it is asked (K9), as P8 left draft 26: whether the act is at enough of the keepers named, "a count or a set of the keepers named, never an order" (5.8.3); a keeper service named there gives its own answer, labelled as that service's (5.8.3). *P7's "given the keepers' records the verifier holds … where they disagree, what the answer rests on" is withdrawn: draft 26 has no keeper's record.* Also whether a call may name K9 (E16's `task: 1..8`). *P12*: kept; the header translates the keepers and this socket in its line A7, and until the socket has a key every Terms reads `at how many: empty` there; the MOR lead's answer 9 of 11:55 (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`, to check): the codemeister writes the key before the Dubsar Suite's test.
16. **Retired** (the MOR lead's answer 1 of 30 November, to check; section 2). **Fields and values no rule of draft 26 now uses** (P8). Kept in the bytes above, not removed, each for the codemeister to keep, retire or give again: Terms keys 0 (`replaces`), 1 (`agreement`), 17 (`resolves`) and 18 (`continues`); E19's bullets on a resolving update of Terms; power sort 4 (`replaces`, E14); and a Statement's key 0 (`agreement`), which now names the same act as key 1 (`terms`), an agreement having one Terms act (draft 26, §4.3). Until the codemeister says, a checker of this text reads them as encoding 3 before P8 did; that reading rests on no rule of draft 26 now. *Open: for the codemeister, who proposes.*
17. **Retired** (the MOR lead's answer 1 of 30 November, to check; section 2): the notes are not given. **Notes that rest on no rule now** (P8): a power of sort `replaces`, left unread; `in_force` in a Terms act that carries `replaces`; Terms with `resolves` and no `continues`. Draft 26's 5.2.3 no longer lists them. *Open: for the codemeister*, with item 16.
18. **Taken**: no byte for a dissolving kind (E15; C, section 3, row 18). **A Statement kind that would dissolve an agreement** (draft 26, 5.5.2(e): "These grammar rules name no Statement kind that would dissolve an agreement: a kind that does is a K7 cMIP's, and an agreement dissolved without a new agreement is dissolved by a Statement of such a kind"). No byte: a K7 kind (E15). Listed so that no kind number is given to it here. Which act ends an agreement with no successor was the no-versions test's question 4; the MOR lead's answer 2 of 17:20, to check, is the sentence quoted.

19. **Retired** (the MOR lead's answer 1 of 30 November, to check; section 2), but for E23's "the same agreement", which is **Taken** as the Terms a Statement's key 1 names, a Terms act's own act id for itself (E23; C, section 3, row 19). **Fields and values no rule of draft 26 now uses** (P11, the clean pass). Kept in the bytes above, not removed, each for the codemeister to keep, retire or give again: Terms keys 10 (`receiver`, E12), 14 (`control`), 15 (`calls`, E16) and 16 (`data`); a Statement's key 0 (`agreement`, with item 16) and key 7 (`answers`); power sort 2 and Statement kind 2 (`contest`, now a K7 kind; *P12*: no longer, item 22); the set of acts (section 3, items 1 to 3 above); invalid case 4 (5.4.2, deleted) and the receiver's note (5.1.4); E23's reading of "the same agreement" by key 0, where draft 26 reads `terms`; E7's defaults for `data` and `control`. Until the codemeister says, a checker of this text reads them as encoding 3 before P11 did; that reading rests on no rule of draft 26 now. *Open: for the codemeister, who proposes.* *P12*: a Statement's key 0: the MOR lead's answer 12 ("Yes to all twelve as the scribe leans", 02:40, to check): the codemeister retires it. Key 10 (`receiver`): left with no rule here; the header names it as the byte Money's rewrite moves (its line M1; its companion, section 4: "The receiver's key 10 left with no rule, its field moving to Money").
20. **Taken**: key 6 unchanged; the library's name `completion` when the library is written for encoding 3 (the MOR lead's answer 23 of 30 November, to check; no code here). **`completion`, renamed** (P11). Draft 26 renames `in_force` and K2 to `completion` ("Are the assents that complete these Terms present?"; the MOR lead's lean 6, to check). The key is unchanged: key 6. *For the codemeister*: the name in the library and its builders, `in_force` today, is the codemeister's to change or keep; no code is changed here.
21. **Taken**: Terms key 22, `amount`, Money draft 15's form, held once (section 4; the MOR lead's answer 6 of 30 November, to check). **The price's field** (P12; draft 26, §4.2, `amount`; 5.9.2: "Terms MAY carry, in `amount`, the price, in Money's own terms: a value in Money's value form, in its unit, named by fingerprint (Money, §2)"; §7, "The price's field"). *Open: for the codemeister, who proposes; nothing chosen.* Its key; its form, Money's amount (Money draft 14, Part three: `amount = [ unit: hash, value: uint ]`), is the reading that fits, and whether it is written so is the codemeister's. How the Terms point to Money's sockets (5.9.2: "For how it is settled, it points to Money's sockets") has no byte here.
22. **Taken**: kind 2 and power sort 2, `contest`, kept as encoding 2 wrote them (E14, E15; C, section 3, row 22). **The contest** (P12; draft 26, 5.14.1; §4.2, `powers`; §4.3, `kind`). Kind 2 and power sort 2, written by encoding 2 and listed unread by P11 (item 19), rest on draft 26 again: `contest` stands in the kind list and among the sorts. Whether they stand as encoding 2 wrote them is the codemeister's; no byte is chosen here.
23. **Retired**: a role's keys 0 and 1 and E10's note on sort 4 (the MOR lead's answer 1 of 30 November, to check; section 2). The sentence below on the header's A1 is left for the scribe (the MOR lead's answer 22 of 30 November, to check). **A role's sort and `what`** (P12; draft 26, 5.10.1; §4.1; §4.4, case 3; P11's lean 1, "encoding 3's role keys 0 and 1 then listed unread" (the report, "What needs a choice" as P11 left it), to which the MOR lead's answer 1 is yes, to check). Keys 0 and 1 of E10, its note on a `what` of sort 4, and the sort and `what` parts of section 4's item 2 rest on no rule of draft 26 now. *Open: for the codemeister*: keep, retire, or move into the spot socket's parameters, which only the cMIP reads. The header's line A1 shows no sort and no `what` since P13 (pull request 433).
24. **Taken**: the checker gives case 9, E27 (section 7; the MOR lead's answer 4 of 30 November, to check). **Case 9 among the acts held** (P12; draft 26, 5.2.4; §4.4, case 9). Whether the checker gives it, beside E23 and E25, or only the grammar verifier does. *Open: for the codemeister, who proposes.*
25. **Taken**: Statement key 12, `? 12 => uint`, only in an assent, rejected under E20 in any other kind; a position naming no role the K5 cMIP's, not valid (section 5; the MOR lead's answer 6 of 30 November, to check; answers 2 and 3; C, item 25). **The assent's `role` field** (P15; draft 26, §4.3, `role`: "the position, among the parties of the Terms its `terms` names, of the role whose spot it fills (5.10.2)"; §7, "The assent's role field"; the MOR lead's answer 4 to DubLaw's first batch, "Yes: the assent names the role's position; its key the codemeister's", and DubWeb's 7, the ground). *Open: for the codemeister, who proposes; nothing chosen.* Its key, and its form beside E9's and E13's positions. Until a key is written, a Statement map is closed (E4), and an assent that carries the field cannot be written under `SPEC_DRAFT_26`.
26. **Taken**: key 22 written, with its form (item 21; the MOR lead's answer 6 of 30 November, to check). **A6's key first** (P15; DubPay's 6, "A6's key first (5): encoding 3's open item 21", held "with the codemeister until the form pass lands", the MOR lead's answer as relayed in DubPay's report, section 9). The price's key (item 21) before the header's A6 line reads it. *Open: for the codemeister, who proposes; nothing chosen.*
27. **Taken**: each text to its owner (the MOR lead's answer 22 of 30 November, to check); this text's own (C's a, j and k: item 23's line on the header, E24's quotation, the case numbers of section 4 and section 9's step 7.6) are left for the scribe, unchanged here. **Texts behind each other** (P15; DubWeb's 13, its report's section 4: "encoding 3's item 23 against header A1; encoding 3's key 10 and Statement key 0 against §4.2 and §4.3; Envelopes rule 20's "role share (Agreements)", a text draft 26 removed; the suite's 5.5.6, 3.9am and 1.9i, and its missing steps (a majority ending, a K5 stand-in)"; the ground: "13 to the scribe and the codemeister"). Item 23 (a role's keys 0 and 1) and item 19 (Terms key 10, a Statement's key 0) stand as listed; the header, Envelopes and the suite are not this text's, and none is touched here. *Open: for the codemeister, who proposes; nothing chosen.*
28. **Taken**: no byte for §3.1's stand-in label (C, item 28). **What the form pass leaves in the bytes** (P15). No byte changes for P15: the words of draft 26 changed (dissolved or not dissolved; met or not met; the fork's two kinds; the clock ordering attempts to dissolve), not its fields, but for `role` (item 25). The stand-in of §3.1 (**Task**: "K1's parameters may name a payment-side cMIP, labelled as a stand-in") is in a socket's parameters, which only that cMIP reads (§4): how the label is written is not this text's. *For the codemeister, to check.*

Items 4, 5, 6, 8 and 10 are read as the MOR lead's readings of 27 November evening (`docs/lead/notes/2026-11-27-draft-26-readings.md`, rows C36/C45/F14, C8/C35/C34 and C33/F15), and the empty keeper list as his answer 1 of 20:41 (`docs/lead/notes/2026-11-27-readings-for-p2.md`); each is the lead's reading, not a decision of Nobody, allegedly (the trace, P2).

**Taken after P18** (2 December). The codemeister's bytes for draft 26 as the scribe's session P18 left it (commit bbcdb0a0), each the codemeister's, to check, from the report's "For the codemeister" (`draft-26-report.md`, "What P18 changed") and the MOR lead's ground (`docs/lead/notes/2026-12-02-ground-for-agreements-p18.md` on main, section 5: "the key that carried `under` retired and never given again; the sort's pair form; E-rules for a sort naming another layer", the lead's, to check). They rest on his decision "No one acts in a person's name" (`docs/decisions.md`, its arrived-at line, the lead's reading, to check: "Only agreements are acted for, through `for` alone; `under` goes"). No item above is renumbered.

29. **Taken**: a Statement's key 5, `under`, retired, never given again under `SPEC_DRAFT_26`; an act carrying it is rejected (E4); out of the CDDL, E20's line, E24's list and E5's fields in "One fault, one rule" (section 2; section 5; E20; E24; section 9). The report's item 1. It rests on draft 26's §1 ("One field is no longer given: `under`, which a Statement carried beside `for`") and §4.3, which gives no `under`.
30. **Taken**: E11's `who` is `[2, root: hash]` only; the form `[0, signer: hash]` retired, never given again, a `for` holding it rejected under E11; the tag 2 kept, so that no act written before changes its bytes; key 4's comment "the agreement, by its root" (E11; section 2; section 5). The report's item 2; the MOR lead's answer 9 of 2 December ("E11 keeps `[2, root: hash]` only; the codemeister's", given "As leaned"). It rests on §4.3, `for` ("never a signer"), and 5.6.1(b) ("`for` names an agreement, never a person").
31. **Taken**: a power's sort `0 / 1 / 2 / 3 / hash / layer-type`, `layer-type = [ spec: hash, type: uint ]`; a bare hash a K7 kind's cMIP, an array the pair, told apart by the CBOR major type alone; rejected under E14: a pair of any length but two, a first item not 32 bytes, a second item not an unsigned integer (E14, "The pair"). The report's item 3. It rests on §4.1 ("never a bare fingerprint (encoding 3, E14)") and §4.2, `powers`; `type`'s form is the act format's (Identity draft 16, "The envelope"; Envelopes draft 12, Part three, `inside`, key 1).
32. **Taken**: a pair whose `spec` is `SPEC_DRAFT_26` itself is rejected, under E28 (E28, its first bullet). The report's items 3 and 4. It rests on §4.1 ("a pair naming another layer's act type") and §4.2 ("an act type of another layer, named as a pair").
33. **Taken** (the codemeister after P19, 2 December, to check; the report, "For the codemeister", item 2): held, opened and not a Text act, the Terms **invalid**, under 5.2.6, at §4.4's case 2, after the act `body` names, in the order of `powers` (E28, its second bullet; section 9, step 7.1 and "One fault, one rule"). 5.2.6: "Where the act it names is held, opens and is not a Text act, the Terms are **invalid**, as 5.2.2 says of `body` (§4.4, case 2)." Not held, or held and not opened: **unchecked**, the note naming 5.2.6 (5.2.6: "Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words."; E28, its second bullet; section 9, step 8; the codemeister's, to check, the report, "For the codemeister", items 3 and 6). Nothing of this item stays open. *The record, kept as it stood, and no longer the item's answer:* (the codemeister after P19) "Which rule the note names where the act is not held or not opened is not given by case 2 for the pair; the note keeps §4.2 (`powers`), a question." *Before, as P18 left it:* **Taken in part**: what a pair's `spec` names, among the acts held (E28, its second bullet): not held, or held and not opened, a note, **unchecked**, as E25 and E27 give theirs; held, opened and a Text act, nothing. **Open**: held, opened and not a Text act. Draft 26 gives no answer (no rule of §5, no case of §4.4), and this text writes none: for the codemeister and the MOR lead, a question of the report on this pass. *P19 (2 December): draft 26 now gives the answer: 5.2.6, the Terms **invalid**, as 5.2.2 says of `body`, at §4.4's case 2 after the act `body` names, in the order of `powers`. The checker's step is the codemeister's (the report, "For the codemeister"); the case stays open here until it is written.* *(Written since: the step by the codemeister after P19, the note's rule after P20; the case is not open.)*
34. **Taken**: "of that type" matched by the grammar verifier, by the act's own `spec` and `type`; the pair's `spec` compared, byte for byte, with the act's `spec` field, a spec hash, **a stand-in, labelled so**, until Development names a specification by its Text act id; then matched against that id (E28, its third bullet). The report's item 4. It rests on §4.2, `powers` ("for every act of that type made for this agreement"), §4's opening (such an act read "for its `for` only"), E2 (an act of another layer is not this encoding), and the ledger's "A specification is a Text act, named by its id" (27 November).

## 12. What changed from encoding 2

Entry by entry; each is draft 26's, or follows from it; the wording is the scribe's, to check.

- **In plain words; 1. How to read.** Changed: draft 26 named; "rejected" written as draft 26's "not an Agreements act"; the left-unread list is 5.2.3's, with the answer of `in_force` on coming into force in an update added; E25 new, E21 and E22 gone.
- **E1.** Stays; the signer's sequence counts every act, a Text act included.
- **E2.** Changed: `SPEC_DRAFT_26` in place of `SPEC_DRAFT_25`, not yet computed; the report's row goes; acts under encoding 2's hashes, the report block's included, are not this encoding.
- **E3, E4.** Stay; cited to draft 26.
- **E5.** Changed: the row for the body's words by work hash goes; the words are a Text act's act id (a row of their own, as any act); a Text act and a payment are among the acts named by act id; the rows that named a report's lines go; a row for the set of acts is one of two readings.
- **The set of acts.** New: its recipe written from §4.1; its label, its joining, and its place (a row of E5 or E26) open.
- **E6.** Changed: an identifier of a keeper or of a clock, in place of a place or a clock; the keeper's preimage open; the clock kept, its standing open.
- **E7.** Stays; the defaults cited to draft 26.
- **E8.** Changed: `words` is the Text act's act id; the held test is E25's.
- **E9, E10, E11, E12.** Stay in bytes; cited to draft 26 (5.10.1, 5.10.4, 5.1.2, 5.1.3, 5.1.4); E11 no longer serves a report's line.
- **E13.** Stays in bytes; changed in what is invalid: an author naming a party named by role is now invalid too (5.3.1); and Terms whose `authors` leave out the act's own signer are invalid (5.3.1, the scribe's session N1).
- **E14, E15.** Stay; cited to draft 26.
- **E16.** Stays in bytes; the call's form is the MICS block's to give; the report's naming of the payer's call goes.
- **E17.** Stays; cited to 5.7.1 and 5.12.4.
- **E18.** Changed: a report's `relies_on` and `lines` go; "no keeper" joins "absent means none"; the keeper list's order open; the set of acts is said not to be a sorted list in a field.
- **E19.** Changed: key 8 is the keeper field, its form open; key 13's default is the known parties; key 6 on an update gets its note; keys 11 and 12 stay; a resolving update carries no keeper and no clock; invalid case 4 reaches updates; case 5 includes an author by role; case 8 is listed, open.
- **E20.** Stays; `resolves` is the list of the tips' ids.
- **Section 6, E21, E22.** Gone: the report's bytes go to the MICS with the block; section 6 is a pointer.
- **E23.** Changed: "the same agreement" written as its test (from 5.7.1, by the lead's reading); a payment and a Text act among the acts that make an act invalid when `previous` names them.
- **E25.** New: the act `body` names, among the acts held (5.2.2; §4.4, case 2).
- **E24.** Stays; cited to 5.1.2. The building paragraph: the library is encoding 2's, and no code is changed.
- **Section 9.** Changed: step 6 reads E4 to E20; step 7 follows §4.4's eight cases, with E25 inside case 2 and E23 as case 6; case 7 not given; case 8 open.
- **Section 10.** Changed: draft 26's encoding tasks, then encoding 2's nineteen items re-read.
- **Section 11.** Changed: each [lead] choice re-read: 12 kept, 1 changed, 4 dropped, 2 no longer choices; the open points listed.

**Wave five (the scribe's session P2), to draft 26 as P1 left it.** Each line is the MOR lead's reading named, or draft 26's words; the trace gives each row.

- **Head line.** P2 named.
- **E3.** Changed: `refs` and `prev` are knots, as 5.13.1 now names them; the checker reads `prev` only as E1 says and does not read `refs`; "they are no knot" goes.
- **The set of acts.** Changed: no grammar field holds a set's value, a cMIP's parameters may; "Before any vector" added: the label, the joining and the empty set fixed by the codemeister's proposal before any vector, and until then no verifier conforms on a set.
- **E6.** Changed: key 9 stands, 32 bytes; its open point goes, draft 26's §7 still listing the clock.
- **E8.** Changed: K1's input is the act id in `words` (§6, K1).
- **E13.** Changed: the signer is the first author, whether or not `authors` names them; no Terms invalid for leaving the signer out; a signer named by no party `[0, signer]` invalid, on the lead's reading 6 of 20:41, at case 5.
- **E17.** A note added: "Publishing the Terms is the publisher's assent" (the ledger, 20:50); draft 26's §4.3 not yet changed; no byte changes.
- **E18.** Changed: the keeper field is a set, sorted, each once; a keeper list present and empty is E18's fault.
- **Section 4.** Changed: key 8, one form, always a list; the two readings go; item 4 (case 5) follows E13; item 5 (case 8) reads the declaration from the cMIP's own act.
- **E25.** Changed: the act not held, or not opened, is unchecked with a note naming 5.2.2 and each act lacking (5.2.2); a Text act invalid under Text's rules is no Text act, whether the checker applies Text's rules open; the key change case written; `TEXT` is every Text draft, listed, values the codemeister's.
- **Section 9.** Changed: step 7.1 reads "held, opened"; step 7.4 drops the signer-in-`authors` test and adds the signer who is no party (the lead's reading 6); step 7.7 rewritten on 5.8.6's new words, still open; step 8's E25 note named; "One fault, one rule" gains the empty keeper list (E18), the signer who is no party (5.3.1, case 5) and the notes' rules (5.2.2 for the words, the lead's answer 2).
- **Section 10.** Items 6, 8, 9 and 13 follow.
- **Section 11.** The [lead] list's items 3, 6 and 13 follow; the open list: items 4, 5, 6, 8 and 10 read, item 9 answered by 5.2.2, item 11 reworded, item 13 new; items 1, 2, 3, 7 and 11 stay open. The hash lines (E2, item 12) are P3's, unchanged.

**Wave five (the scribe's session P3), to draft 26 as P3 left it.** No byte changes.

- **Head line.** P3 named.
- **Section 1, section 4.** §4.4's heading quoted as draft 26 now has it, "One fault, one grammar rule" (the lead's reading 15 of 20:55); this text's own paragraph in section 9 keeps its name.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P3 left it.
- **E13.** The Terms act is its signer's assent (§4.3, his 20:50); the signer who is no party now in draft 26's words (5.3.1, §4.4 case 5).
- **E17.** The note on his 20:50 replaced by §4.3's words.
- **E18.** Draft 26's §4.4 case 1 quoted for the empty keeper list.
- **Section 4, item 4; section 9, step 7.4.** 5.3.1 quoted for the signer who is no party.
- **Section 9, "One fault, one rule".** §4.4's case 2 quoted for the words note.
- **Section 11.** Item 12: P3 named.

**After wave five (the scribe's session P5), to draft 26 as P5 left it.** No byte changes.

- **Head line.** P5 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P5 left it.
- **Section 11.** Item 14, new and open: which field of a first act names an earlier agreement (the lead's 22:45, 3); item 12: P5 named.
- No quotation of a rule P5 changed stands in this text (P5's check 5).

**After P5 (the scribe's session P6), to draft 26 as P6 left it.** No byte changes.

- **Head line.** P6 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P6 left it.
- **E18, section 4's key 8.** §3.4 **Keeper** and 5.8.3 quoted as they now stand; the socket beside the keepers named, no byte written.
- **Section 10.** Draft 26's two new §7 values pointed to section 11.
- **Section 11.** Item 14: draft 26's §7 lists it (the lead's 23:22, 4); item 15, new and open: the keepers' cMIP (his 23:22–23:28; the socket, the lead's reading of 23:33, to check); item 12: P6 named.

**After P6 (the scribe's session P7), to draft 26 as P7 left it.** No byte changes.

- **Head line.** P7 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P7 left it.
- **Section 11.** Item 15: the socket beside the keeper list is his (23:52 to 00:00), the default cross verification; its bytes and key stay open, for the codemeister; item 12: P7 named.
- No quotation of a rule P7 changed (§3.6 **Unchecked**, 5.5.3, 5.8.3, 5.8.4, 5.10.6) stands in this text; E18's "5.8.3 reads how many of them show an act, and where they disagree" still holds.

**On the model of 28 November (the scribe's session P8), to draft 26 as P8 left it.** No byte changes, and no field removed. Each line is draft 26's words or the MOR lead's reading named; the report (`draft-26-report.md`, "What P8 changed") gives the entries they rest on.

- **Head line.** P8 named, with the model.
- **Section 1.** The left-unread list is 5.2.3's two and `relies_on`; the power of sort `replaces` and `in_force` on a Terms act that carries `replaces` go from it, listed as open items 16 and 17.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P8 left it.
- **E5.** "a version" goes from the acts named by act id: an agreement has one Terms act (§3.1).
- **E6.** The keeper's identifier cited to 5.8.1 and §4.2 as they now stand (the MOR lead's reading 11 of the sixth attack); reading (a) no longer rests on a keeper's record.
- **E7.** The default of `condition` is 5.5.2(e), every known party.
- **E14.** Sort 4, `replaces`, kept and unread, open item 16; sort 3 is for a resolve, a Statement only.
- **E15.** Kind 3 is the act that resolves a fork (§3.1).
- **E17.** A signer's line starts afresh in each agreement (5.7.1; the MOR lead's reading B3); the Terms resolving update goes from draft 26, the codemeister's answer 1 of 08:40 standing for a Statement of kind `resolve`.
- **E18.** The keeper field: "a count or a set of the keepers named, never an order" (5.8.3).
- **Section 4.** Keys 0, 1, 17 and 18 marked as used by no rule, open item 16; key 6's note on `replaces` goes; key 13 is the ending condition, its default 5.5.2(e); the closing pointer's field named, no key written, open item 14; key 8 quoted as §4.2 now stands; E19's bullets on 0, 1, 17, 18 and the resolving update marked as resting on no rule now; case 4 no longer names an update; three notes moved to open item 17.
- **Section 5.** Key 0 of a Statement noted as the same act as key 1, open item 16.
- **E23.** A Terms act is within its own agreement; its key 1 is no longer draft 26's.
- **Section 9.** Case 8 quoted as §4.4 now has it ("a condition in time that names no clock the Terms state"); `replaces` goes from E5's list of bare fingerprints; "late" and "per keeper" go from the grammar's answer words.
- **Section 10.** Items 1, 2 and 4 quote §4.1 and §4.4 as they stand; the §7 values gain the closing pointer's field and how an act is anchored; item 12 names open item 16; item 23 no longer speaks of a keeper's records; item 27 withdrawn.
- **Section 11.** Items 10, 14 and 19 of the [lead] list re-read; open item 14 is now the closing pointer's field (P6's item 14 withdrawn); item 15 re-read, P7's wording on a keeper's records withdrawn; items 16, 17 and 18 new; item 12: P8 named.
- Every quotation of draft 26 in this text matches draft 26 as P8 left it (P8's check, the report).

**The scribe's session P16, to draft 26 as P16 left it (30 November).** No byte and no key changes. From the MOR lead's answers to P15's thirteen (`docs/lead/notes/2026-11-30-answers-p15.md` on main), the lead's, to check.

- **Head line.** P16 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P16 left it.
- No quotation of draft 26 in this text quotes a rule P16 touched (5.4.5, 5.5.3, 5.5.5, 5.12.2 to 5.12.5, 5.12.8, §1's note, §3.6's answers, §4.2 `powers`); none cites 5.12.8 (P16's check, the report). Open item 28's "the fork's two kinds" stands: P16 removes no kind, only 5.4.5's case, which was neither.

**The scribe's session P15, to draft 26 as P15 left it (the form pass, 29 November).** No byte and no key changes. From his decisions of 29 November ("Obligations end, agreements dissolve", 14:47–15:41; "DubLaw's six, wave four", 14:22–15:31) and the MOR lead's ground for the form pass (`docs/lead/notes/2026-11-29-ground-for-the-form-pass.md`), the lead's, to check.

- **Head line.** P15 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P15 left it.
- **Section 4, the keeper field.** §4.4's case 1 now points to §4.1's table, where the empty keeper list is named.
- **Section 5.** The resolve's rejection quoted from §4.1's table.
- **Section 9.** The words not held quoted from 5.2.5 (5.2.2 before P15); step 7 is now case 7, 5.8.4 (the declared need), case 8 keeping 5.8.6; a keeper is not a clock, cited to §3.4 and 5.8.4; the note on the words names 5.2.5.
- **Section 10.** Item 4 marked "as before P15"; the declared need cited to 5.8.4.
- **Section 11.** Items 9, 11 and 18 brought to draft 26's numbers and words; open items 25 (the assent's `role` field), 26 (A6's key first, DubPay's 6), 27 (texts behind each other, DubWeb's 13) and 28 (what the form pass leaves in the bytes) new, nothing chosen.
- Every quotation of draft 26 in this text matches draft 26 as P15 left it, or is marked "as before P15" (P15's check, the report).

**The scribe's session P14, to draft 26 as P14 left it.** No byte and no key changes. From the MOR lead's readings of 12:50 (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`), the lead's, to check.

- **Head line.** P14 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P14 left it.
- §3.1 **Agreement** and 5.14.1, as P14 changed them, are quoted nowhere in this text; no byte rests on them.

**The scribe's session P13, to draft 26 as P13 left it.** No byte and no key changes. From his "Who may contest" (29 November, 12:24–12:26) and the MOR lead's readings of 12:27, 12:28 and 12:30 (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`), each the lead's, to check.

- **Head line.** P13 named.
- **Sections 4 and 5.** The header's marks, as draft 26's §4 now has them: Terms key 9, `clock` (A4); Statement keys 4 and 5, `for` and `under` (A2), 10 and 11, `resolves` and `continues` (C5).
- **Section 11, item 23.** The header's A1 noted as brought along (pull request 433).
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P13 left it.
- 5.14.1, now saying who may contest, is quoted nowhere in this text; no byte rests on it.

**The header pass (the scribe's session P12), to draft 26 as P12 left it.** No byte and no key changes, and no field removed. Each line is draft 26's words, from his entries of 29 November ("The header's lines, one by one", 10:36–10:38; "Terms carry the price, in Money's terms", 09:59–10:01) and the MOR lead's readings and answers (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`), each the lead's, to check.

- **Head line; In plain words.** P12 named; the contest, the price, the role's keys and case 9.
- **Section 1.** The invalid cases are 2 to 9; the left-unread list is 5.2.3's one, `relies_on`.
- **E5, E10.** §4.1's two exceptions; the role's keys 0 and 1 marked unread (open item 23).
- **E14, E15, E20.** Sort 2 and kind 2 (`contest`) rest on 5.14.1 again (open item 22); a contest's content as §4.3 now says.
- **Sections 4 and 5.** The marks "(may be the header's: see Development)" replaced by the header's lines; `authors` unmarked; a comment for `amount`, no key (open item 21); case 3 and the note on sort future as draft 26 now has them.
- **Sections 7 and 9.** Case 9 named, open (item 24); "One fault, one rule" on a role.
- **Section 10, 11.** Item 11 of section 10 marked; open items 14 and 15 kept, with the header's lines and the lead's answer 9; item 19 gains the lead's answer 12 and key 10's note; items 21 to 24 new.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P12 left it.
- Every quotation of draft 26 in this text matches draft 26 as P12 left it, or is marked as P11 had it, or as before the clean pass (P12's check, the report).

**The clean pass (the scribe's session P11), to draft 26 as P11 left it.** No byte and no key changes, and no field removed. Each line is draft 26's words, or the audit's verdict as his answers and the MOR lead's leans correct them (the companion, "What left the core on 29 November, and where it went").

- **Head line; In plain words.** P11 named; the fields and values that left draft 26 listed.
- **Section 1.** The left-unread list is 5.2.3's two: `relies_on` and the `what` of sort future; the call goes (open item 19).
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P11 left it; the report's act type cited to §2.
- **E5.** The settlement row cites 5.9.1; the set of acts marked as resting on no rule now (open item 19).
- **E7.** The defaults: `completion` (key 6) and `condition`; those of `data` and `control` rest on no rule now.
- **E12, E16.** The receiver and the call rest on no rule now (open item 19).
- **E14, E15.** Sort 2 and kind 2 (`contest`) rest on no rule now (open item 19).
- **E18.** `calls` and `answers` noted.
- **Section 4.** Key 6 renamed `completion`, key unchanged (open item 20); keys 10, 14, 15 and 16 marked as used by no rule (open item 19); case 2's list as §4.4 now has it; case 4 marked (5.4.2 deleted); the receiver's note marked.
- **Section 5; E20.** Keys 0 and 7 marked (open item 19); the resolve's MAY list as §4.3 now has it.
- **Sections 4 and 5, room for the header.** Each key whose field may become the header's is marked "(may be the header's: see Development)", nothing else changed: Terms keys 2 to 8, 11, 12 and 13; Statement keys 1, 2, 8 and 9 (his header concept, `docs/lead/notes/2026-11-27-header-concept-for-development.md`; the ledger, "The header's form is the MICS's", 27 November, 23:40, and "Every act links to a text", 23:18–23:19).
- **Section 6.** The report cited to §2; K6's leg report marked as before the clean pass.
- **E23, E24.** "The same agreement" and one signing quoted as draft 26 now has them; keys 0 and 7 open.
- **Section 9.** Case 4 marked; case 8 quoted as 5.8.6 now has it; "in force" goes from the grammar's answer words.
- **Section 10, 11.** Quotations of rules that left marked "as before the clean pass"; open items 19 and 20 new.
- Every quotation of draft 26 in this text matches draft 26 as P11 left it, or is marked "as before the clean pass" (P11's check, the report).

**The scribe's session P9, to draft 26 as P9 left it.** No byte changes; quotations only.

- **Head line.** P9 named.
- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P9 left it.
- **Section 9, step 7.** Case 8 quoted as §4.4 now has it ("or another clock than theirs", the MOR lead's answer 8 of 17:20, to check).
- **Section 11, item 18.** 5.5.2(e) quoted as it now stands (the MOR lead's answer 2 of 17:20, to check).
- Every quotation of draft 26 in this text matches draft 26 as P9 left it (P9's check, the report).

**The codemeister's bytes, the MOR lead's answers of 30 November.** Bytes and keys change, and so do a checker's answers. Written by a session under the codemeister, on encoding 3 and draft 26 at commit 6e9f0723, from the MOR lead's answers to the impact sheet's section 4 (`docs/lead/notes/2026-11-30-answers-impact-sheet.md` on main), each the lead's, to check, and from part 3 of that sheet ("C", `docs/code/impact-form-pass.md` on branch `claude/agreements-impact-sheet-4czo79`), the codemeister's. It supersedes the branch `claude/encoding-3-codemeister-takings-s13zx2`, which is not merged. Draft 26 is not touched.

- **Head line; In plain words; section 1.** The codemeister's bytes named; the receiver's sentence goes; the rules are E1 to E27, E12 and E16 retired, E26 never given, E27 new.
- **Section 2, "Retired keys and values".** New table (answer 1): Terms keys 0, 1, 10, 14, 15, 16, 17 and 18; a Statement's keys 0 and 7; a role's keys 0 and 1; power sort 4; E12; E16; E7's defaults for `data` and `control`; E19's bullets on a resolving update; the notes of item 17; invalid case 4 (5.4.2); the receiver's note (5.1.4); the set of acts, with the codemeister's earlier choices 1 to 3, and E26. Each never given again under `SPEC_DRAFT_26`; an act carrying a retired key is rejected (E4), power sort 4 under E14.
- **E3.** The line by `replaces` goes.
- **E5.** The set of acts, its section and its row go; the role's `what` row goes; rows for `closing_pointer`'s roots and `amount`'s unit added.
- **E6.** A keeper's identifier is the relay's own, which Identity and Envelopes give; until their rewrites, the operator's identity hash, labelled a stand-in; two relays of one operator are two keepers, and the stand-in cannot tell them apart: a note for the Identity and Envelopes rewrites (answer 9).
- **E7.** The defaults of `data` and `control` go; key 20's default, 5.8.3, added.
- **E10.** Keys 0 and 1 go; the role is `{ ? 2 => socket }`; the [lead] mark on the five sorts goes.
- **E12, E16.** Retired; their numbers not given again.
- **E13.** "as in E12" goes; the sentence on a resolving update goes.
- **E14.** Sort 4 goes from the CDDL; sort 2, `contest`, kept (C, row 22).
- **E15.** Kind 2, `contest`, kept (C, row 22); no kind number for a dissolving kind (C, row 18).
- **E18.** `calls` and `answers` go from the sets; `closing_pointer` (key 21) joins them; the set-of-acts sentence goes; a root in both `closing_pointer` and `relies_on` rejected under E18 (answer 5); `parties` named by an assent's `role`.
- **Section 4.** Terms keys 0, 1, 10, 14, 15, 16, 17 and 18 out of the CDDL; keys 20 (the keepers' socket, K9), 21 (`closing_pointer`) and 22 (`amount`, Money draft 15's form at d0f77ae1) written (answer 6), each with its rules; key 8's sentence on the set of acts goes.
- **E19.** The bullets on keys 0, 1, 17, 18 and on a resolving update go; `parties`, `authors` and `body` required in every Terms act; key 20 only beside key 8, rejected without it (answer 2); `amount`'s form.
- **Section 4, "What Terms show by themselves".** Item 1: the keepers' socket after each power's socket (C, earlier choice 15); item 3: case 4 retired, the number kept; item 5: the declared need the grammar verifier's (C, earlier choice 11); the retired notes go.
- **Section 5.** A Statement's keys 0 and 7 out of the CDDL; key 12, `role`, written: a bare position, only in an assent, rejected under E20 otherwise (answers 6 and 2); a position naming no role the K5 cMIP's, not valid, no case (answer 3).
- **E20.** `agreement` no longer required; `role` only in kind 0; the `answers` note goes.
- **Section 7.** E23: "the same agreement" is the Terms a Statement's key 1 names, a Terms act's own act id for itself (C, row 19). E25: the checker applies Text's own rules (C, earlier choice 13); `TEXT` is the six MIR files of Text drafts 6 to 11, their values written (C, earlier choice 10). E27, new: case 9 by the checker (answer 4).
- **E24.** Its list of keys only: key 0 out, key 12 in; `answers` out of what may differ. Its quotation of 5.1.2 is left for the scribe (answer 19).
- **Section 9.** Step 7.3: case 4 retired; step 7.7: the declared need the grammar verifier's; step 7.8: case 9 by E27; step 8: E27's note; "One fault, one rule": E12 and E16 go, E1, E2, E3 and E27 named, keys 20, 21, 12 and 22 placed.
- **Section 10.** The set of acts, the call and the receiver marked retired; the §7 values written after the list given their keys.
- **Section 11.** The [lead] list's items 6, 8, 9, 10, 12 and 18 marked; open items 1 to 28 each marked **Taken** or **Retired**, with the answer it rests on; none renumbered.
- **Left for the scribe** (answers 19 and 22): E24's quotation of 5.1.2, with its note "keys 0 and 7 are open item 19"; item 23's sentence on the header's A1; the case numbers of section 4's item 5 and its line on case 7, and section 9's step 7.6; §4.1's table in draft 26 (answers 2 and 5).

**The scribe's session P17, to draft 26 as P17 left it (30 November).** No byte, key or E-rule changes. The wording the codemeister left for the scribe (his "Left for the scribe", above), from the MOR lead's answers 19 and 22 to the impact sheet (`docs/lead/notes/2026-11-30-answers-impact-sheet.md` on main), the lead's, to check, as part C's table 27 words it (`docs/code/impact-form-pass.md` on branch `claude/agreements-impact-sheet-4czo79`).

- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P17 left it.
- **E24.** Its note quotes 5.1.2 as it now reads; keys 0 and 7 retired (section 2), no longer open item 19. The keys that must match stay as the codemeister wrote them (C, 27 j).
- **Section 4, "What Terms show by themselves".** Item 5: case 7, 5.8.4; the line on case 7 reads Envelopes' rules as Envelopes', naming no case (C, 27 k).
- **Section 9, step 7.6.** Gone, its number kept (C, 27 k).
- **Section 10, item 23.** "Envelopes' rules for such Terms are Envelopes'", as the line on case 7 (brought along, mechanical).
- **E20.** Its quotation of §4.1's table matched to the table as P17 left it (brought along, mechanical).
- **Section 11, item 23.** The sentence on the header's A1: no sort and no `what` since P13 (C, 27 a).
- **Listed, not changed** (for the codemeister): section 4's opening line still reads "cases 2 to 5 and 8; cases 6 and 7"; section 9's step 7 gives no line for case 8 (5.8.6).

**The codemeister's corrections after P17, to draft 26 as P17 left it (30 November).** No byte, key or E-rule changes; draft 26 is not touched. Three lines brought to draft 26's own words, each the codemeister's, to check (the two P17 listed for him, above, and the note on unheld words).

- **Section 4, "What Terms show by themselves", its opening line.** Now "cases 2, 3 and 5; cases 6, 7, 8 and 9, and the second part of case 2, need other acts or a cMIP's answer". Case 4 is no longer given (draft 26, §1, **Numbering**); case 8 is the grammar verifier's: 5.8.6 makes the Terms invalid "where the bytes show it", and which clock a condition in time names is in that socket's parameters, which only that cMIP reads (E7).
- **Section 9, step 7.8.** New: case 8, 5.8.6, not given by the checker; the grammar verifier gives it, from the K4 cMIP's answer. Placed in draft 26's order, after case 7: case 9's line moves from step 7.8 to step 7.9. No other number moves.
- **The note on the words.** It names 5.2.5, citing draft 26, §4.4, case 2: "the note of what is lacking names 5.2.5": E25 (the citation added), section 9's step 8 (5.2.2 before), and "One fault, one rule" (5.2.2 before). The mentions of 5.2.2 about the Terms being invalid (the act `body` names, held and not a Text act) stay.

**The scribe's session P18, to draft 26 as P18 left it (2 December).** No byte, key or E-rule changes. His decisions (`docs/decisions.md` on main: "No one acts in a person's name", "Only agreements are acted for; one field, `for`", "The direction of the relationship", "Delegation's two homes; don't mess with identity") and the MOR lead's ground (`docs/lead/notes/2026-12-02-ground-for-agreements-p18.md`, the lead's, to check), written into draft 26 by P18; here only the quotations and notes that follow.

- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P18 left it.
- **E11.** A note: `for` names an agreement only; `[0, signer]` and key 5 rest on no rule of draft 26 since P18; for the codemeister.
- **E14.** Its quotation of §4.1 matched; a note on the sort that is a pair naming another layer's act type, whose bytes and E-rule are the codemeister's.
- **E20.** A note beside "`for` and `under` are written together, or neither": key 5 the codemeister's to retire; its quotation of §4.3's `resolves` row marked as P17's, with the row as P18 left it beside it.
- **E24.** Its note: 5.1.2's `under` sentence gone; key 5 the codemeister's.
- **Section 10, item 16.** A note: `under` no longer draft 26's.
- **Listed, not changed** (for the codemeister, the report): Statement key 5 and its line in the CDDL; `who`'s `[0, signer: hash]`; the pair form of a power's sort and its E-rule; E24's key list; "One fault, one rule" naming `under` among E5's fields; section 2's table of retired keys.

**The codemeister's bytes after P18, to draft 26 as P18 left it (2 December).** Bytes change, and so do a checker's answers. Written by a session under the codemeister, on encoding 3 and draft 26 at commit bbcdb0a0, from the report's "For the codemeister", items 1 to 4, and the MOR lead's answer 9 of 2 December (`docs/lead/notes/2026-11-30-answers-p15.md` on main, "P18's nine"), each the codemeister's, to check. Draft 26 is not touched, nor `SPEC_DRAFT_26` in the code and the vectors (the report's items 5 and 6), nor the lines P18 left for Money, the header and the MICS.

- **Head line; In plain words; section 1.** The codemeister's bytes after P18 named; E28 new.
- **Section 2, "Retired keys and values".** Two rows: a Statement's key 5, `under`, rejected under E4; `for`'s form `[0, signer: hash]`, rejected under E11, tag 2 kept.
- **E5.** A row for the pair's `spec`; `for` moves from the signer's row to the root's.
- **E11.** `who = [2, root: hash]` only; `[0, signer: hash]` retired, rejected under E11; tag 2 kept. A line after P18's note.
- **E14.** The sort gains `layer-type = [ spec: hash, type: uint ]`; what a pair is for; "The pair": its two items, `type` the act format's `uint`; told from a K7 kind's hash by the CBOR major type alone; rejected under E14: a length but two, a first item not 32 bytes, a second not an unsigned integer. A line after P18's note.
- **E28.** New, "A sort naming another layer": a pair naming `SPEC_DRAFT_26` rejected; what `spec` names among the acts held (a note where not held or not opened; nothing for a Text act; nothing written, open, for an act held that is not one); "of that type" matched by the grammar verifier by the act's own `spec` and `type`, the byte-for-byte comparison of `spec` a labelled stand-in until Development names a specification by its Text act id.
- **Section 5.** Key 4's comment "the agreement, by its root (E11)"; key 5's line out of the CDDL; key 5 among the retired keys, in the CDDL's comment and the paragraph after it.
- **E20.** "`for` and `under` are written together, or neither" replaced by "`for` (4) is written alone, or not at all"; a resolve MAY carry `for`, `under` gone. P18's notes kept.
- **Section 7.** Its opening names four things among the acts held, E28's the fourth.
- **E24.** Key 5 out of the keys that must match; a line after P18's note.
- **Section 9.** Step 6 names E28's first bullet; step 8 gives E28's note; "One fault, one rule": E11's retired form, E14's three pair faults, E28 for a pair naming `SPEC_DRAFT_26`, `under` out of E5's fields and among E4's retired keys, E28's note and the case with no note.
- **Section 10.** Item 1 names E28; item 16 changed.
- **Section 11.** Items 29 to 34, "Taken after P18"; item 33 taken in part, its last case open. No item renumbered.
- **Left as the record.** Quotations of draft 26 as P17 left it and earlier, and the entries of this section, which name `under` as it then was; P18's notes beside E11, E14, E20 and E24, each followed by the codemeister's line.

**The scribe's session P19, to draft 26 as P19 left it (2 December).** No byte, key or E-rule changes. The MOR lead's answers to P18's nine (`docs/lead/notes/2026-11-30-answers-p15.md`, "P18's nine"), to H5's Q5 (`docs/lead/notes/2026-11-30-answers-h3.md`, "H5's eleven", 5) and to PR 544's one question (`docs/lead/notes/2026-11-30-answers-impact-sheet.md`), with his ground (`docs/lead/notes/2026-12-02-ground-for-p19-and-mo4.md`), all on main, the lead's, to check, written into draft 26 by P19; here only the quotations and notes that follow.

- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P19 left it.
- **E28.** A note after its bullets: draft 26's 5.2.6 and §4.4's case 2 now answer the case of a pair's `spec` held, opened and not a Text act; the checker's step the codemeister's.
- **Section 11, item 33.** A note: the answer is now draft 26's; the checker's step the codemeister's; the item stays open here.
- **Listed, not changed** (for the codemeister, the report): the checker's step for 5.2.6 in section 9 (step 7.1, case 2, after E25) and in "One fault, one rule"; E28's second bullet's last case; the code's `SPEC_DRAFT_26` constant and the vectors, to P19's value.
- **Left as the record.** Every quotation of draft 26 as P18 left it and earlier. No quotation in this text of a rule P19 touched (§2's Money line, §3.6 *A task's output*, §4.2 `powers`, §4.4 case 2, 5.1.2, 5.2.6, 5.6.1(b), 5.6.3, 5.9.2, 5.10.6, 5.10.7, 5.12.3, 5.13.2, K7, §7) stood in P19's way: E24 quotes 5.1.2's "Which acts are one signing", which P19 did not touch; key 22's lines quote 5.9.2's first sentences, which P19 did not touch.

**The codemeister after P19, to draft 26 as P19 left it (2 December).** The report's "For the codemeister", item 2 (`draft-26-report.md`, "What P19 changed"): 5.2.6's step in the checker. Each line the codemeister's, to check. No byte, key, CDDL line or E-rule number changes; draft 26 is unchanged.

- **E28, its second bullet.** The last case: a pair's `spec` naming an act held, opened and not a Text act (as E25 tells one), the Terms **invalid**, under 5.2.6, at §4.4's case 2, one case for each such power, in the order of `powers`; "draft 26 gives no answer" replaced. The note where the act is not held or not opened keeps §4.2 (`powers`): case 2 names the note's rule for `body` alone; listed as a question. P19's note kept as the record.
- **Section 7.** Its opening: E28's "a note only" replaced by 5.2.6, at case 2, after E25.
- **Section 9.** Step 7.1: 5.2.6 after 5.2.2 (E25), in the order of `powers`, case 2's sentence quoted. "One fault, one rule": 5.2.6 under E28 among the acts held, once, with its place among case 2's faults; "no answer and no note" replaced.
- **Section 11, item 33.** **Taken**, with 5.2.6; P18's "Taken in part" and P19's note kept below it as the record. No item renumbered.

**The scribe's session P20, to draft 26 as P20 left it (8 December).** No byte, key, E-rule or CDDL value changes. The MOR lead's answers to P19's nine (`docs/lead/notes/2026-11-30-answers-p15.md`), to the Dubsar Suite's batch of 16:15, 2 December (`docs/lead/notes/2026-12-02-answers-dubsar-wave-5.md`), and of the evening of 2 December (`docs/lead/notes/2026-12-08-answers-evening-of-2-december.md`), with his ground for the pass (`docs/lead/notes/2026-12-08-ground-for-the-three-passes.md`), all on main, the lead's, to check; and his decision "No clock on MOR: there is anchoring" (the ledger, 2 December): written into draft 26 by P20; here only the quotations, the field's label and the notes that follow.

- **E2.** `SPEC_DRAFT_26` and the plain sha256 of draft 26 as P20 left it.
- **Section 4, the CDDL's key 9.** Its comment reads `anchoring` where it read `clock`; the key, its 32 bytes and E6 unchanged.
- **E6.** A note after its second bullet: the field's label, §4.1's identifier, 5.8.5's sentence and §7's line as draft 26 now has them.
- **E28.** A note before P19's: 5.2.6's two new sentences and §4.4's case 2 as draft 26 now has them; the first bullet's quotation of case 2 is of draft 26 as P19 left it; the note's move to 5.2.6 the codemeister's.
- **Section 9, step 7.8; section 10, item 8.** A note each: case 8's and §7's wording now.
- **Listed, not changed** (for the codemeister, the report, "What P20 changed"): E6's wording (its heading's quotation of §4.1, "a keeper or of a clock", its second bullet); section 9, step 7.7's P15 quotation of 5.8.4 and case 8, step 7.8's "which clock", and "One fault, one rule" ("E6 for a keeper and a clock"); section 10, item 1 ("a keeper, a clock"), item 8, and the line after the list ("how an act is anchored to a clock (P8), the clock's layer's"); section 11, items 6, 8 and 23; E28's first bullet and section 9's "One fault, one rule", whose note names §4.2 (`powers`) where draft 26 now names 5.2.6; the code's `SPEC_DRAFT_26` constant and the vectors, to P20's value.
- **Left as the record.** Every quotation of draft 26 as P19 left it and earlier, and the entries of this section, which name the clock as it then was. "the note of what is lacking names 5.2.5", quoted in section 9 and in this section, still stands in case 2.

**The codemeister after P20, to draft 26 as P20 left it (8 December; commit 3d887056, its sha256 `44af221f…`, `SPEC_DRAFT_26` `7ddb3b11…`, both checked and unchanged).** The report's "For the codemeister", items 2, 3 and 6 (`draft-26-report.md`, "What P20 changed"), with the MOR lead's answers to the codemeister's three of 17:47 and six of 19:30, 2 December (`docs/lead/notes/2026-12-08-answers-evening-of-2-december.md` on main). Each line the codemeister's, to check. No byte, key, CDDL form or E-rule changes; only words, a table row and notes; draft 26 is unchanged.

- **The opening record.** One sentence for this pass.
- **Section 2, "Retired keys and values".** Key 5's row: its old form, `? 5 => hash`, 32 bytes, from encoding 3 at bbcdb0a0, and its deterministic CBOR (`05`, `58 20`, the 32 bytes); still retired, rejected under E4 (item 6).
- **E6.** Its heading quotes §4.1 at 3d887056 ("a keeper or an anchoring"); its second bullet is "An anchoring's identifier", quoting 5.8.5 and §4.2's `anchoring` at 3d887056; key 9 and E6's rule unchanged; the old words kept in a note (item 2).
- **Section 4, key 8.** "A keeper is not an anchoring" (item 2; found by script, not in the report's list).
- **E28.** First bullet: the note names 5.2.6, 5.2.6's sentence and case 2's at 3d887056 quoted; §4.2 (`powers`) kept as the record (item 3). Third bullet: the stand-in's cost (item 6).
- **Section 9.** Step 7.7: 5.8.4 and case 8 quoted at 3d887056 (item 2). Step 7.8: "which anchoring" (item 2). Step 8: E25's and E28's notes "with several acts"; E28's note names 5.2.6 (items 3 and 6). "One fault, one rule": "E6 for a keeper and an anchoring"; E28's note names 5.2.6, the old wording kept as the record (items 2 and 3).
- **Section 10.** Item 1 ("a keeper, an anchoring"); item 8 ("How Terms name their anchoring", §7 quoted at 3d887056); the line after the list ("how an act is anchored", the anchoring task's); item 11 (found by script); item 23 ("the anchoring's answer", `keeper` and `anchoring`; the report's list puts it in section 11). Item 2.
- **Section 11.** Items 6 and 8: `anchoring` (item 2). Item 33: **Taken**, with 5.2.6 for the case and for the note; the earlier lines kept as the record, marked so; P19's "stays open here" marked as written since (item 6).
- **Left as the record.** The entries of this section; the ledger's title "No clock on MOR: there is anchoring" in E2; section 11's item 28 ("the clock ordering attempts to dissolve", P15's words of draft 26 then); every old wording quoted in the notes above.
