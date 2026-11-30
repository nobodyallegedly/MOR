# Impact sheet on the form pass, part 3: the bytes

*The codemeister's session, 30 November 2026. Proposals for the MOR lead, on encoding 3's open items 25 to 28, then 16 to 24, then the codemeister's earlier choices marked. Nothing here is decided, and no file but this sheet is changed: encoding 3, draft 26 and every other text stay as they are. Every proposal is the codemeister's, to check.*

The wish, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" [src: dec] (Nobody, allegedly, 26 November 2026, 16:46).

His warning, quoted from `docs/lead/principles.md` on main: "This version of agreements is not to be used bare. Big warning needs to be placed on it." [src: pr]

And the measure every proposal below is held to: "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it" [src: pr]

**The ground.** Draft 26 and encoding 3 at commit 6e9f0723 (pull request 292). Draft 26's plain sha256 is `62bf3960a34a6faf3ef9678bce8108b679301cbc3444938469b972e21bc9311a`, as the brief asks (COUNTED, `sha256sum`). Its spec hash, recomputed here by the core library's `Spec::mir_file_hash` in a scratch crate outside the repository, is the one encoding 3's E2 gives (`ef76c34a…`, COUNTED). On main at 1499aac: `docs/lead/principles.md`, `docs/lead/what-stands-now.md`, the MOR lead's notes of 29 and 30 November, and the Dubs' reports in `docs/lead/notes/inbound/2026-11-29/`. The header, draft 1, at 96bd525 (pull request 433). The freeze test suite v38 at c894ab4, on `claude/freeze-suite-v38-rewrite-n7xipv` (pull request 373): "the suite" below. The codemeister's earlier choices: commit 7f2ced7 on `claude/encoding-3-codemeister-takings-s13zx2`, against b58e417.

**Marks.** TRACED: found in the text named. COUNTED: a script counted or compared it. INFERRED: the codemeister's reading, not found written.

## In plain words

1. **Four new keys, and only four.** The assent's `role` gets Statement key 12, a bare number: the role's position among the parties, counted from 0 as authors are. The Terms get key 20 for the keepers' socket (K9, kept from the earlier choices), key 21 for the closing pointer (a sorted list of roots), and key 22 for the price. The price's key is proposed; its shape waits for Money draft 15. All four keys are free in encoding 3 (COUNTED).
2. **Everything no rule uses goes.** Fourteen keys and values that encoding 3 kept "for the codemeister" are proposed retired: the old replacement fields, the receiver, control, calls, data, `answers`, a Statement's `agreement`, the role's sort and `what`, the power sort `replaces`, and the set of acts. A retired key is never given again under draft 26's spec hash. Once they are retired, an act that carries one is rejected, where today it passes. That changes a checker's answer, and it is meant to.
3. **The form pass touched one field**: `role`, new in the Statement (COUNTED, field by field). The stand-in label of §3.1 needs no byte: it lives in the K1 cMIP's own published text, as the MOR lead answered.
4. **Texts behind each other**: each named, with whose text it is and what it should say. Four more were found beside them: draft 26's own numbering note leaves out 5.5.6; its case 2 leaves out the keepers' cMIP; encoding 3's E24 quotes 5.1.2 as it no longer reads; encoding 3's section 4 and section 9 still number the declared need as case 8.
5. **The earlier choices**: of nine, three are kept (7, with its ground rewritten; 10; 13), two are kept and rewritten (11, to draft 26's numbers; 15, key 20 with two dead sentences cut), and four are retired (1, 2 and 3, the set of acts, which draft 26 no longer has; 14, `relies_on` as a closing naming, which 5.13.2 now forbids). The branch cannot be merged as it stands (17 conflict blocks, COUNTED). It must be written again on encoding 3 as it stands now.
6. **Questions**: eleven, the six that change a verifier's answer first.

## 1. The keys, all together

Encoding 3's Terms map gives keys 0 to 19, and its Statement map keys 0 to 11 (COUNTED, section 4 below). The proposals add Terms keys 20, 21 and 22 and Statement key 12, and retire the rest of what no rule reads. Encoding 3 as it would read once taken, the payloads only:

```cddl
terms = {
  ? 2 => [+ party],        ; parties, in the writer's order (header: A1)
  ? 3 => [+ uint],         ; authors: positions in parties
  ? 4 => body,             ; [words, socket] (header: C4; D1)
  ? 5 => [+ any],          ; relies_on (header: C5)
  ? 6 => socket,           ; completion (K2) (header: D1)
  ? 7 => [+ power],        ; powers (K3) (header: D1)
  ? 8 => keeper,           ; keeper: [+ hash], a set (header: A7)
  ? 9 => hash,             ; clock (header: A4)
  ? 11 => hash,            ; envelope (header: A5)
  ? 12 => hash,            ; envelope_at (header: C5)
  ? 13 => socket,          ; condition (K4) (header: A3, D1)
  19 => [] / [hash],       ; previous
  ? 20 => socket,          ; the keepers' socket (K9): only beside key 8 (header: A7)
  ? 21 => [+ hash],        ; closing_pointer: roots, a set (E18) (header: C5)
  ? 22 => amount,          ; amount, Money's form: waiting for Money draft 15 (header: A6)
}
; retired, never given again under SPEC_DRAFT_26: 0, 1, 10, 14, 15, 16, 17, 18

statement = {
  1 => hash,               ; terms (header: C4, C5)
  2 => kind,               ; E15 (header: C3; D1 where it is a socket)
  ? 3 => any,              ; content
  ? 4 => who,              ; for (header: A2)
  ? 5 => hash,             ; under (header: A2)
  6 => [] / [hash],        ; previous
  ? 8 => [+ any],          ; relies_on (header: C5)
  ? 9 => hash,             ; settlement (header: C5)
  ? 10 => [+ hash],        ; resolves: exactly for kind 3 (header: C5)
  ? 11 => hash,            ; continues: exactly for kind 3 (header: C5)
  ? 12 => uint,            ; role: only in kind 0, an assent
}
; retired, never given again under SPEC_DRAFT_26: 0, 7

role  = { ? 2 => socket }                                  ; keys 0 and 1 retired
power = [ sort: 0 / 1 / 2 / 3 / hash, rule: socket ]       ; sort 4 retired
kind  = 0 / 1 / 2 / 3 / [ cmip: hash, params: any ]        ; unchanged
```

**Why fresh keys, and never a retired one.** Key 0 of the Terms once meant `replaces`; written again as the closing pointer, the same bytes would mean "this one replaced" to one reader and "this one is no longer valid" to another, under one spec hash. The vectors on `claude/verifier-3` were written with the old keys. A fresh key costs one byte at most and removes the doubt (INFERRED). *Reading not taken: closing the gaps by giving the closing pointer key 0, the price key 1 and the role key 0 of the Statement.*

## 2. Encoding 3's items 25 to 28, the MOR lead's four

### 25. The assent's `role` field

**The choice.** Statement key 12, `? 12 => uint`: the role's position in the `parties` of the Terms that `terms` names, counted from 0, as E13 counts the authors. Written only in a Statement of kind 0 (an assent). A Statement of another kind that carries key 12 is rejected under E20. In E24, one signing, key 12 is among the keys whose bytes must be the same.

**Its form beside E9's and E13's positions.** E9's party carries a first item (0, 1, 2) because it must say which of three things it names. E12's receiver carried `[0, position]` because it could name a position or a root. A role is always a position, and only a position: so it is written bare, as each entry of `authors` is. A position is a `uint`; anything else in key 12 is rejected under E20 (a field holding another kind than its own).

**The rules it rests on.** §4.3: "the position, among the parties of the Terms its `terms` names, of the role whose spot it fills (5.10.2)" [src: d26]. 5.10.2: "an assent that fills a spot names the role's position in `role` (§4.3)" [src: d26]. The MOR lead's answer 4 to DubLaw: "Yes: the assent names the role's position; its key the codemeister's." [src: dlans]

**Free under E4.** Key 12 is not among the Statement's keys 0 to 11 (COUNTED, section 4 below). E4: "A key it does not list, or one that is not an unsigned integer, makes the act rejected." [src: e3] Until key 12 is written, an assent that fills a spot cannot be written at all (encoding 3, item 25, TRACED).

**Readings not taken.** (i) `[1, position]`, E9's first item for a role: the first item tells nothing apart here. (ii) A K7 kind carrying the position in `content`: DubLaw's other road, closed by the lead's answer 4 ("by a field"). (iii) Required in every assent: a checker cannot tell from the bytes whether an assent fills a spot. §4.3's "Required" column says "in an assent that fills a spot", which is the K5 cMIP's to see, so key 12 stays optional in the bytes.

**Does a verifier's answer change?** Yes. An assent with key 12 now passes, where today it is rejected (E4). A counter signature, a contest, a resolve or a K7 Statement with key 12 is rejected under this proposal. Draft 26 does not say so: its §4.1 table names `resolves` and `continues` on another kind, and not `role` (question 2). A position that names no role of those Terms (beyond the list, or a signer's or an agreement's entry) shows only with the Terms held. Draft 26 gives no invalid case for it, and the proposal gives none: the K5 cMIP reads it and answers not valid (question 3).

### 26. A6's key first: the price's key (item 21)

**The choice.** Terms key 22, `amount`. Its form: **waiting for Money draft 15**, since Money is being redrafted. Until then the CDDL names `amount` and does not define it.

**The rules it rests on.** 5.9.2: "Terms MAY carry, in `amount`, the price, in Money's own terms: a value in Money's value form, in its unit, named by fingerprint (Money, §2). The field is optional." [src: d26] And "It is held once" [src: d26]: one amount, not a list. Draft 26's §7: "Its key: the encoding's (encoding 3). This text calls it `amount`, as the header does (A6)." [src: d26] DubPay's lean, which the lead held for this sheet: "Give A6 its key before any other Money line (H): it is the line every priced Terms of the round lacked." [src: dubpay]

**Free under E4.** Key 22 is not among the Terms' keys 0 to 19, and not 20 or 21 as proposed here (COUNTED).

**Readings not taken.** Money draft 14's `amount = [ unit: hash, value: uint ]` [src: money] written now: it may change in draft 15, and a form written twice is two specifications. Key 20 for the price, if K9 takes another: K9's key 20 was the earlier choice the Dubs' header study already reads (header A7, "the K9 key", TRACED in the header companion), so it keeps it.

**Does a verifier's answer change?** Yes, once the form is written: Terms with key 22 pass where today they are rejected. The key alone changes nothing a checker can test until the form is written (INFERRED).

### 27. Texts behind each other

Each mismatch encoding 3's item 27 lists, then four found beside them. For each: which text is behind, what it should say, and whose it is.

| # | The mismatch | Behind | What it should say | Whose text |
|---|---|---|---|---|
| a | Encoding 3's item 23 against header A1 | **Encoding 3**, its sentence "The header's line A1 still shows a spot's sort and `what`" [src: e3]. The header is not behind: A1 at 96bd525 reads "`spot`, and `under` and the cMIP of its spot, what the spot asks being that cMIP's parameters (K5), shown through the spot's D group" [src: hdr] (TRACED). One leftover in the header's companion: its letters still list "[w] a spot's `what`" [src: hdrc], used nowhere else in the companion (COUNTED: one occurrence) | Encoding 3: "The header's line A1 shows no sort and no `what` since P13 (pull request 433)", and keys 0 and 1 retired (item 23 below). Header companion: the letter [w] goes | Encoding 3: the scribe's, on the codemeister's bytes. The letter: the header's |
| b | Encoding 3's key 10 and Statement key 0 against §4.2 and §4.3 | **Encoding 3**: draft 26's §4.2 gives no `receiver`, its §4.3 no `agreement` (COUNTED, section 4 below). The header's M1 follows encoding 3: "today Agreements' Terms key 10, `receiver`, which no rule of draft 26 reads" [src: hdr] | Encoding 3: both keys retired (item 19 below), E23 reading "the same agreement" by key 1. Header M1: "for Terms, the field Money's rewrite gives; none today" | Encoding 3: the codemeister's bytes, the scribe's writing. M1: the header's |
| c | Envelopes rule 20, "role share (Agreements)" | **Envelopes draft 12**: "a reposter earns through a role share where the owners' split plan offers one (Agreements)" [src: env]. Draft 26 has no role share and no split plan (COUNTED: neither word in it); what stands now, under "Gone to cMIPs": "§5.11, shares and how they move, collectives, referrals, vows." [src: wsn] | "a reposter earns only where a cMIP an agreement names says so (Agreements)" | Envelopes', at its rewrite |
| d | The suite's 5.5.6 | **The suite v38**, in four places (COUNTED): its box, "(Agreements, “A change of who they are: renew or exit”, draft 26's 5.5.6)" [src: suite]; its checklist, "An agreement that acts as a party ends only where every party it is bound to signs its ending, unknown parties excluded; no succession of a party (5.5.6)" [src: suite]; steps 3.9al and 3.9am. Draft 26 has no 5.5.6 (COUNTED: its rules in §5.5 are 5.5.1 to 5.5.5), and the ledger: "Draft 26's 5.5.6 as a rule above K4 goes." [src: dec] | "renew or exit" cited as "draft 26's no rule", as 3.9am already cites its cut. The checklist line rewritten: an agreement that acts as a party dissolves by its own ending condition (5.5.2), the unknown party protected by 5.10.6; no succession of a party, a ledger heading with no rule. The checklist line now asks what 5.5.2(e) no longer asks, every party | The suite's |
| e | The suite's 3.9am | **The suite v38**: a "we use" agreement "whose party is the "we are" agreement" (3.9am, TRACED). 5.3.1: "an author is never a party named by role, and never one named as an agreement" [src: d26]; DubWeb's finding: "a "we use" agreement whose only party is the "we are" agreement has no valid author (5.3.1)" (TRACED in the DubWeb report) | The "we use" agreement names a member as a signer and author beside the "we are" agreement (DubLaw's 24, "at v39") | The suite's |
| f | The suite's 1.9i | **The suite v38**, in its answer words. It says "not shown as in force", "answers not yet met", "the deal has ended, with no further act, dissolved where no new agreement follows", "unknown from the notice on" (each TRACED in step 1.9i). Draft 26: "not yet anchored" as the reason of not shown (5.8.5); valid or not valid for an ending condition (5.5.2); "It is dissolved once its ending condition answers valid (5.5.2) and no open obligation under it is not met." [src: d26]; unchecked without the cMIP (5.5.2(g)) | "not shown as anchored, with the reason "not yet anchored""; "the ending condition answers not valid, its ground per clock"; "the ending condition answers valid; the deal is dissolved once no open obligation under it is not met (5.5.3)"; "unchecked from the notice on" | The suite's |
| g | The suite's missing steps | **The suite v38**. A majority ending runs only through a closing pointer (step 1.10, under `stand-in: ending by two of three signatures`, COUNTED: 4 mentions). No step dissolves by a Statement of a dissolving kind with no new agreement, which 5.5.2(e) names: "an agreement dissolved without a new agreement is dissolved by a Statement of such a kind" [src: d26] (INFERRED, by reading the steps that cite 5.5.2). No stand-in fills K5 (COUNTED: none of its 14 stand-ins is a spot's) | One step: a majority dissolves by a K7 dissolving kind, with no new agreement. One stand-in: `stand-in: spot`, K5, whose filling names its role by key 12 (item 25) | The suite's |
| h | *Found beside:* draft 26's numbering note | **Draft 26**, §1: "The numbers no longer given are: §3.5; 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.6.2, 5.10.4, 5.10.5, §5.11 and 5.12.8; case 4; K6 and K8." [src: d26] 5.5.6 was given before and is not now (d) (COUNTED) | 5.5.6 added to the list | The scribe's |
| i | *Found beside:* draft 26's case 2 | **Draft 26**, §4.4 case 2 names "the cMIP of the body's socket, of `completion`, of `condition`, and of each power's socket, in the order of `powers`" [src: d26], and not the keepers' socket. 5.2.1 covers it: "every cMIP named anywhere in a Terms act MUST be named by fingerprint" [src: d26]. Only the order of the cases is unsaid (INFERRED) | "…and of each power's socket, in the order of `powers`, and of the keepers' socket" | The scribe's |
| j | *Found beside:* encoding 3's E24 | **Encoding 3** quotes 5.1.2 as "they name the same `terms`, `kind`, `content`, `for`, `under`, `settlement`, `resolves` and `continues`; their `previous` and `relies_on` may differ" (TRACED in e3). Draft 26 has no such sentence (COUNTED). It reads: "Those acts are one signing of x where they are the same act but for their signer and their place in that signer's own line; their `previous` and `relies_on` may differ." [src: d26] | E24 quoting 5.1.2 as it now reads; the keys that must match are every key but 6 and 8, key 12 among them | The scribe's, on the codemeister's bytes |
| k | *Found beside:* encoding 3's case numbers | **Encoding 3**, section 4, item 5, "Case 8, 5.8.6: Terms that do not supply what a cMIP they name declares it needs" (TRACED), and section 9's step 7.6, "case 7: not given (section 4)" [src: e3], beside step 7.7's case 7, 5.8.4. Its line on case 7 still reads "*Case 7 (Envelopes' rules for Terms that name an envelope, §4.4)" (TRACED). Draft 26: "*Case 7. Invalid*, under 5.8.4: Terms that do not supply what a cMIP they name declares it needs." [src: d26] | Section 4, item 5: "Case 7, 5.8.4". Step 7.6 goes. The Envelopes line: "Envelopes' rules for Terms that name an envelope are Envelopes': a checker of these bytes does not give them" | The scribe's |

### 28. What the form pass leaves in the bytes

**Confirmed, field by field: only `role` changes** (COUNTED). A script compared §4.2's and §4.3's tables in draft 26 at P14 (6b058a9, before the form pass) and at 6e9f0723. In Terms, the same 14 fields, none added or removed, no "Required" cell changed. In the Statement, the same 10 fields, and `role` added. The "What it holds" cells that changed, and why none is a byte:

| Field | What the form pass changed | A byte? |
|---|---|---|
| `authors`, `envelope_at`, `continues`, `resolves`, `relies_on` (Statement) | the sentences on what is not an Agreements act moved to §4.1's new table | no: the same forms rejected (E13, E19, E20, E18) |
| `closing_pointer` | "closes anything" became "attempts to dissolve another agreement" | no: words only; its key is item 14 below |
| `condition` | the default cited to 5.5.2(e) | no |
| `clock` | read by §5.5 too | no |
| `powers` | "What a power reaches is its cMIP's, and nothing by default. A power may name whether its holder may end it" [src: d26] | no: in the K3 socket's parameters, which only that cMIP reads. The lead's answer 8 to P15: "What closing means for the mandate is the K3 cMIP's." [src: p15ans] |
| `kind` | "A Statement of a K7 kind whose cMIP declares it a contest is read under 5.14.1's standing" [src: d26] | no: the K7 cMIP's declaration, in its own text |
| `role` | new | **yes**: key 12 (item 25) |

**The stand-in label of §3.1, with no byte.** §3.1: "One exception, until Money's socket for payments is written: K1's parameters may name a payment-side cMIP, labelled as a stand-in." [src: d26] The MOR lead's answer 6 to P15: "the stand-in's label in the K1 cMIP's own published text, no byte." [src: p15ans] So: the K1 cMIP's published text says which of its parameters holds a payment-side cMIP's fingerprint, and labels it a stand-in, in its opening lines, beside the warning. The Terms carry only `[k1, params]`, as E7 writes every socket. The checker reads no parameters (E7: "`params` is any value, which only that cMIP reads" [src: e3]), so the exception to "a socket's parameters name no cMIP" costs no byte and no check. The header shows the K1 cMIP's D group, whose text holds the label (INFERRED). *Reading not taken: a flag inside the K1 socket, which would make the socket's form depend on its task.*

## 3. Items 16 to 24, beyond the lead's four

The same rule for each: a field no grammar rule reads is not in draft 26's §4: "A field no grammar rule reads is not here." [src: d26] A key that holds such a field is retired, unless a rule reads it. Moving one into a socket's parameters is never the encoding's to do: parameters are the cMIP's own (E7). What a cMIP takes there is its own text's choice.

| Item | Field or value | Proposal | The rule it rests on | Reading not taken | Verifier's answer |
|---|---|---|---|---|---|
| 16 | Terms keys 0 (`replaces`), 1 (`agreement`), 17 (`resolves`), 18 (`continues`); E19's bullets on a resolving update | **retire** | 5.5.1: "Terms are never replaced." [src: d26]; §4.2 gives Terms none of the four (COUNTED) | keep, unread: a checker would pass bytes no rule reads | changes: an act with one is rejected (E4) |
| 16 | Power sort 4 (`replaces`) | **retire** | §4.2 `powers`: "`assent`, `counter_signature`, `contest`, `resolves` (a resolve, §5.12), or a K7 fingerprint" [src: d26] | keep, read as a note | changes: rejected, §4.1's "a power's sort that is neither one of its words nor a fingerprint among them" [src: d26] |
| 16, 19 | Statement key 0 (`agreement`) | **retire**, as the lead already answered (his 12 of 02:40) | §3.1 **Agreement**: "every Statement whose `terms` names it" [src: d26] | keep, required: two fields for one act | changes: rejected where present, no longer required |
| 17 | The notes on sort `replaces`, `in_force` with `replaces`, `resolves` without `continues` in Terms | **retire** | 5.2.3 lists only `relies_on` (TRACED) | keep the notes | changes: no such note is given |
| 18 | A Statement kind that dissolves | **keep as written: no byte** | 5.5.2(e): "a kind that does is a K7 cMIP's" [src: d26] | a fixed kind number | none |
| 19 | Terms key 10 (`receiver`), E12 | **retire** from encoding 3. Until Money draft 15, a Dub that needs it names it in the K1 socket's parameters, labelled a stand-in, which is the cMIP's and not the encoding's (the lead's answer relayed in DubPay's report) | what stands now: the receiver and the Control socket "move to Money; a payment names the Terms it read" [src: wsn] | keep key 10 for Money to read: Money's rewrite decides its own field | changes: rejected |
| 19 | Terms keys 14 (`control`), 15 (`calls`, E16), 16 (`data`); Statement key 7 (`answers`); E7's defaults for `data` and `control` | **retire** | §4.2 and §4.3 give none (COUNTED); §1: "K6 and K8" among the numbers no longer given [src: d26] | keep, unread | changes: rejected |
| 19 | The set of acts (section 3), earlier choices 1 to 3 | **retire** from encoding 3, with E26 never given (section 5) | draft 26 has no set of acts as a value (COUNTED: the words stand once, in §3.6's **Verifier**, "whoever applies these grammar rules to a set of acts" [src: d26], as plain speech; no definition and no field holds one) | keep as a shape for cMIPs' parameters: a shape for cMIPs is built on the core, and lives in Dubsar, not here ("MOR is MOR", CLAUDE.md) | none for an act: no field holds one |
| 19 | Invalid case 4 (5.4.2) and the receiver's note (5.1.4) | **retire**: the checker stops giving them | §1: "5.4.2" and "case 4" no longer given [src: d26] | keep giving them | changes: a role with no `completion` passes |
| 19 | E23's "same agreement" by Statement key 0 | **rewrite**: for a Statement, the Terms its key 1 names; for a Terms act, its own act id | §3.1 **Agreement** (as above) | keep key 0 | none beyond key 0 being rejected (item 16) |
| 20 | `completion`, key 6 | **keep key 6; the library's name `completion`**, in place of `in_force`, in `Terms`, its builders, the checker's messages and the WebAssembly bindings, when the library is written for encoding 3 | draft 26 names the field `completion`; what stands now: valid "is the one word for every check, naming the cMIP it was checked under" [src: wsn], under the heading "No pin, no “in force” in the core" [src: wsn] | `in_force` in code: a word the ledger took out of the core, kept where people read code | none: same key, same bytes |
| 21 | The price | **key 22**, form waiting for Money draft 15 (item 26 above) | 5.9.2 | as item 26 | as item 26 |
| 22 | Kind 2 and power sort 2 (`contest`) | **keep**, as encoding 2 wrote them | §4.3 `kind` and §4.2 `powers` list `contest` (TRACED); 5.14.1 | a K7 contest kind only: draft 26 keeps `contest` as a word of its own | none |
| 23 | A role's keys 0 (sort) and 1 (`what`); E10's note on sort 4; section 4 item 2's parts on them | **retire**; the role map keeps `? 2 => socket`, optional in the bytes, so that a role with no spot stays **invalid** (case 3) and is not rejected. A K5 cMIP that wants a sort or a `what` takes them in its own parameters, by its own text | 5.10.1: "What the spot asks of whoever fills it is in those parameters, which only that cMIP reads (§4)." [src: d26] | move them into the spot's parameters by an encoding rule: the encoding would be writing a cMIP's parameters; or `[1, socket]` with no map: a missing spot would be rejected, against case 3 | changes: a role with key 0 or 1 is rejected |
| 24 | Case 9 among the acts held | **the checker gives it**, as a new rule beside E23 and E25, numbered **E27**: a Statement whose `terms` names an act held that opens and is not a Terms act of this encoding is **invalid** under 5.2.4; not held, or held and not opened, a note, **unchecked**. Terms whose `body` reaches no text stay case 2 (E25) | 5.2.4: "An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked** (§3.6)." [src: d26]; "Agreed. Whatever the verifier can do alone is always best." [src: pr] | only the grammar verifier gives it: the checker would pass an act the bytes among the acts held already show invalid | changes: invalid where the checker passed |

**Anything resting on Money** (items 19's receiver, 21, 26) is **waiting for Money draft 15**.

## 4. The checks

All run outside the repository, by script, on the files at the commits named in "The ground" (COUNTED).

- **Keys free.** Parsed from encoding 3's CDDL: Terms keys {0, …, 19}, Statement keys {0, …, 11}, role keys {0, 1, 2}. Proposed: Terms 20, 21, 22 and Statement 12: none among them. No retired key is reused.
- **Fields.** Draft 26's §4.2 at P14 and now: the same 14 fields. §4.3: 10, then 11, `role` added. Encoding 3's maps hold every one of them but `closing_pointer`, `amount` and `role` (and the K9 socket, which is not a field of its own in §4.2): exactly the four keys proposed.
- **Quotations.** Every quotation in this sheet followed by `[src: …]` was found word for word in its source by script. The sources are draft 26 and encoding 3 at 6e9f0723; principles, what stands now, the ledger and the MOR lead's notes on main; the header and its companion at 96bd525; the suite v38 at c894ab4; Envelopes and Money on main; the takings at 7f2ced7. Quotations marked TRACED without a `[src]` were checked by hand.
- **Hashes.** `SPEC_DRAFT_26` and the six `TEXT` values the takings wrote (Text drafts 6 to 11, `386b8042…` to `7835d789…`) recomputed by `Spec::mir_file_hash`: all seven match.
- **The scan.** This sheet holds no personal name, no "/Users/", no server or onion address, no port and no key. Its only hexadecimal value written whole is draft 26's sha256, which the brief gives.

## 5. The codemeister's earlier choices, marked

The nine taken on 28 November (commit 7f2ced7), against encoding 3 and draft 26 at 6e9f0723. An item keeps its number of encoding 3's section 11. Item 14's subject has changed since: then "which field of a first act names an earlier agreement", now "the closing pointer's field".

| Item | The earlier choice | Mark | The rule |
|---|---|---|---|
| 1 | The set's label `MOR/act-set` | **retired** | draft 26 has no set of acts (item 19 above) |
| 2 | Its ids concatenated; the empty set the label over no bytes | **retired** | the same |
| 3 | The set's rule E26 | **retired**; E26 is never given, since the vectors on `claude/verifier-3` cite it for the set; case 9's rule is E27 (item 24) | the same |
| 7 | A keeper's identifier: its identity hash, the act id of its genesis | **kept, ground rewritten**: the identity hash of the keeper's **operator**, 32 bytes, as before. Its old ground, "since a keeper lodges signed records" (TRACED in the takings), is gone. Identity: "A relay is not an identity; it is operated by one, a person or organisation with an ordinary MOR identity of its own, which signs everything the home states." [src: id] Envelopes: "A relay's statements are signed by its operator's identity." [src: env] The relay's address stays out of the Terms: it moves, and routes give it (Identity). *Not taken: opaque bytes; a pair of operator and address* | draft 26, 5.8.1: "each by its identifier as a relay" [src: d26]; §4.2: "which Identity and Envelopes give" [src: d26] |
| 10 | `TEXT`: the MIR files of Text drafts 6 to 11, six values | **kept**; the six values recomputed, all match | E25, `TEXT` (TRACED) |
| 11 | The declared need: the grammar verifier's, not the checker's | **kept, rewritten to draft 26's numbers**: case 7, 5.8.4, no longer case 8, 5.8.6 | 5.8.4: "a verifier reads it from that act; where the verifier lacks the cMIP, this rule is **unchecked** for it" [src: d26] |
| 13 | The checker applies Text's own rules to the act `body` names | **kept** | 5.2.2: "A Text act invalid under Text's own grammar rules is no Text act here." [src: d26] |
| 14 | A first act names an earlier agreement in `relies_on`, key 5, by "the act id of that agreement's last version (the tip)" (TRACED in the takings) | **retired, and written again as a field of its own**: `closing_pointer`, Terms key 21, `[+ hash]`, the roots, a set (E18). Checked against the closing pointer (5.5.4): it names a root and not a tip, "each naming an earlier agreement by its root" [src: d26], and an agreement has no versions. `relies_on` cannot carry it: "A naming in `relies_on` says that what it names still stands, and is relied on; a naming in `closing_pointer` says the opposite (5.5.4)." [src: d26] *Not taken: one root, not a list: draft 26 says "one or several"; a list in the writer's order: "Each closing pointer is one attempt, read alone" [src: d26], so order carries nothing* | 5.5.4; 5.13.2; §4.2 `closing_pointer` |
| 15 | The keepers' cMIP: key 20, a socket, only beside key 8 | **kept, rewritten**. Checked against the keeper as a relay. The socket answers "a count or a set of the keepers named, never an order" [src: d26], and the list in key 8 is a set whose order means nothing (E18), so no ordered list enters the core. What stands now: "no ordered list in the core; how many keepers count is K9's, all by default" [src: wsn]. Cut: "a resolving update carries no key 20" (no resolving update, item 16) and "no call names K9" (no calls, item 19). Numbers: the K9 cMIP not a fingerprint is invalid under 5.2.1 in case 2, after each power's socket (found-beside i). Key 20 without key 8 rejected under E19: draft 26's table does not yet name it (question 4) | §4.2 `keeper`: "Beside them, a socket (task K9): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3)" [src: d26] |

**Can the branch be merged as it stands? No; it must be written again.** A trial merge of `claude/encoding-3-codemeister-takings-s13zx2` into `claude/draft-26-outline-vbtvu7` stops on 17 conflict blocks in `encoding-3.md` (COUNTED, `git merge-tree`). Its text is of draft 26 as P7 left it: it cites 5.8.6 and case 8 for the declared need, `in_force`, "the layer that orders acts", a keeper's record, and calls (TRACED). Four of its nine takings are retired above. What stands of it (7, 10, 11, 13, 15) and the proposals of this sheet are written again on encoding 3 as it now stands, in one pass, once the lead takes them.

## 6. Questions, in one batch

The six that change a verifier's answer come first. Each has the codemeister's lean.

1. **Retire every key and value no rule reads** (items 16, 17, 19, 23; section 1's list), so that an act carrying one is rejected? *Lean: yes, all at once, before any vector of encoding 3 is written again; a retired key never given again under `SPEC_DRAFT_26`.*
2. **`role` on a Statement that is not an assent**: rejected? Draft 26's §4.1 table names `resolves` and `continues` on another kind, and not `role`. *Lean: rejected under E20; the scribe adds "`role` on a Statement of another kind than `assent`" to the table's parenthesis.*
3. **A `role` position that names no role of its Terms** (beyond the list, or a signer's or an agreement's entry): invalid, or the K5 cMIP's? *Lean: the K5 cMIP's, answered not valid; no new invalid case, since §4.4 lists none and 5.10.2 hands the filling to the cMIP.*
4. **Key 20 without key 8**: rejected? Draft 26's table lists three fields allowed only beside another, and not the keepers' socket. *Lean: rejected under E19; the scribe adds "the keepers' socket beside `keeper`" to the table's parenthesis.*
5. **Case 9 by the checker** (item 24, a new E27)? *Lean: yes: what the acts held show, the checker says.*
6. **One root in both `closing_pointer` and `relies_on`** of the same Terms: the act says the agreement is no longer valid and still stands. *Lean: rejected under E18, the act contradicting itself in its bytes, the scribe adding it to §4.1's table; the reading not taken is to read both, as 5.13.2 reads each field.*
7. **Keys 20, 21, 22 and 12** as section 1 writes them, fresh, none reused? *Lean: yes.*
8. **The price's form** waits for Money draft 15, its key 22 written now? *Lean: yes, so that A6 has its key first, as DubPay asked.*
9. **A keeper's identifier** is its operator's identity hash, and an operator running several relays is one keeper to an agreement? *Lean: yes: the operator signs what the relay states; the routes find the relay.*
10. **The texts behind** (item 27, a to k): each to its owner as the table says, the scribe's four (a, h, i, j, k) in the next pass on Agreements and encoding 3, the header's two at its next session, Envelopes' at its rewrite, the suite's at v39? *Lean: yes.*
11. **The library's name** `completion` (item 20)? *Lean: yes, when the library is written for encoding 3; no code changes before.*

*End of the sheet. The codemeister's session; proposals only; nothing here is decided.*
