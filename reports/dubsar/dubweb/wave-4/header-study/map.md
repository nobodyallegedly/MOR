# The header study, task 1: the 22 lines and the fields of round two that would fill them

*DubWeb W4-E, 29 November 2026. Author: Nobody, allegedly. For DubLaw, DubPay and the MOR lead. **Built on drafts, not a frozen core**: header draft 1 (branch `claude/header-section-mics-draft-kvusge`, commit 96bd525e, pull request 433), and the texts the round ran on: Agreements draft 25 and encoding 2 (`docs/agreements-from-scratch/draft-25.md` and `encoding-2.md`, branch `claude/agreements-clean-1-hahuwn`, commit cdb9b747), Envelopes draft 12 and Money draft 14 (`spec/MIR-envelopes-draft-12.md`, `spec/MIR-money-draft-14.md` on main), Development draft 12 (`spec/MIR-development-draft-12.md` on main). This study writes no cMIP. Draft 26's warning, his words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

**How to read it.** One row per line: what header draft 1 says the line translates (*text*, quoted from its template); the field of the round's bytes that would have filled it, with its citation (*text*); how many of the round's public acts carry that field (*counted*, by `study.mjs`, `fieldsEverywhere` in `study.json`, over the 16,499 public acts of `_research/feeds/`). Where the round has no field, the row says **no field in the round** and is counted so; nothing is guessed. Where a mapping rests on a layer that is not ready (Envelopes, Money, Development, Text), the row says **stand-in** and names it; the stand-ins are in `stand-ins.md`. **Used is not checked:** a count of fields says what the acts carried, never that a rule above the core was checked.

**The round's words.** In draft 25, Terms' `body` is `[words, socket]`, and `words` is a fingerprint of the words' bytes, the work hash by the lead's choice (encoding 2, E5's table and E8, marked [lead]), while the kit gave both the work hash and SHA-256 (`kit/AGREEMENTS-FIELDS.md`: "which hash it is has not been settled"). Draft 26 names a Text act by its act id instead (the header's route, "directly, by `body`"). So in the round the route to the text is: `body.words` matched against every held text, by either hash (stand-in: Text, `stand-ins.md`, S1).

## The common lines

| # | Header draft 1 translates | The round's field (draft 25, encoding 2) | Carried in the round (counted) |
| --- | --- | --- | --- |
| C1 `act` | "the act's own act id, computed from its outside" | The act id, `tagged_hash("MOR/act", outside)` (encoding 2, E5's table, first row; Envelopes draft 12, "The act"). | every act (16,499) |
| C2 `signer` | "every act: outside, field 0, `signer`" | Outside field 0 (encoding 2, E1: "Its outside MUST name its signer (field 0)"). | every act |
| C3 `kind` | "inside, field 0, `spec`, and field 1, `type`; an Agreements Statement: `kind`" | Inside `spec` and `type` (encoding 2, E2: Terms `SPEC_DRAFT_25` type 0, Statement type 1); a Statement's key 2, `kind` (encoding 2, §5 and E15: 0 assent, 1 counter_signature, 2 contest, 3 resolve, or a K7 socket). | every act; 760 Statements carry key 2 |
| C4 `text` | "the field of the act's route": Terms "directly, by `body`"; Statement "through `terms`" | Terms: key 4 `body`, its `words` a fingerprint of the words' bytes, not an act id (encoding 2, E8; stand-in: Text, S1). Statement: key 1 `terms` (encoding 2, §5). Every other act type has no route in header draft 1's table, or "none today". | 260 Terms (key 4); 760 Statements (key 1) |
| C5 `chain` | Terms: "`relies_on`, `closing_pointer`, `envelope_at`"; Statement: "`terms`, `relies_on`, `settlement`, `resolves`, `continues`" | Terms: key 5 `relies_on`, key 12 `envelope_at`; **`closing_pointer`: no field in the round** (draft 25 had versions: key 0 `replaces` names the Terms one replaces within one agreement, which is not a closing pointer; it is counted beside, never as C5). Statement: key 1 `terms`, key 8 `relies_on`, key 9 `settlement`, key 10 `resolves`, key 11 `continues` (encoding 2, §4 and §5). | Terms: key 5 in 197, key 12 in 0; key 0 in 90 (beside). Statements: key 1 in 760, key 8 in 0, key 9 in 5, key 10 in 20 |

## Envelopes' lines (stand-in: Envelopes, S2)

| # | Header draft 1 translates | The round's field (Envelopes draft 12) | Carried in the round (counted) |
| --- | --- | --- | --- |
| V1 `media` | "Bake (type 0), field 0, the media module" | Bake (type 0), media field 0, "spec of the media type" ("Bake (type 0)"). | **no field in the round**: 0 bakes among the public acts |
| V2 `work` | "Bake (type 0), field 1, the work hash" | Bake field 1, "work hash". | **no field in the round** (0 bakes) |
| V3 `size once unlocked` | "Bake (type 0), field 3" | Bake field 3, "size of the media once unlocked". | **no field in the round** (0 bakes) |
| V4 `locked or public` | "Bake (type 0), field 5 … its presence" | Bake field 5, "the media's content key, for public media". | **no field in the round** (0 bakes) |
| V5 `opens` | "Key delivery (type 1), field 0, with field 2" | Key delivery fields 0 and 2 ("Encryption key (type 4) and key delivery (type 1)"). | **no field in the round**: 0 public key deliveries (the round's deliveries were sealed, and stay closed) |

*Inferred:* the round sold its works as text acts ("the work published as act …"; 88 of the 89 works named that way in Terms' words are held text acts, `study.json`, `V2`), not as bakes, so no Envelopes line had a byte behind it. The 758 public Envelopes acts are all encryption keys (type 4), which header draft 1 gives no route.

## Money's lines (stand-in: Money, S3; DubPay's lines)

| # | Header draft 1 translates | The round's field | Carried in the round (counted) |
| --- | --- | --- | --- |
| M1 `receiver` | Money's payee fields (types 0, 1, 2, 3, 5); "for Terms … today Agreements' Terms key 10, `receiver`" | Terms key 10 `receiver`, `[0, position]` in `parties` or `[2, root]` (encoding 2, E12). Money draft 14's fields: no Money act in the round. | Terms key 10 in 163; Money acts: 0 |
| M2 `refund route` | "Money, Payment claim (type 3), field 7" | Money draft 14, payment claim field 7, "where a refund owed on this payment is to be paid". | **no field in the round**: 0 Money acts |

## Agreements' lines (DubLaw's lines, and A6 DubPay's)

| # | Header draft 1 translates | The round's field (encoding 2) | Carried in the round (counted) |
| --- | --- | --- | --- |
| A1 `parties` | "Agreements, Terms, `parties`" | Terms key 2 `parties`: `[0, signer]`, `[1, role]` with its spot socket (K5), `[2, root]` (E9, E10). | 260 Terms; 103 name a party by role |
| A2 `for` | "Agreements, Statement, `for` and `under`" | Statement key 4 `for`, key 5 `under` (encoding 2, §5, E11). | **no field in the round**: key 4 in 0 Statements |
| A3 `ending` | "Agreements, Terms, `condition`" | Terms key 13 `condition`, a socket (K4); absent: "everyone who signed the original (G4.11(e))" (encoding 2, §4). | 166 Terms |
| A4 `clock` | "Agreements, Terms, `clock`" | Terms key 9 `clock`, an identifier (encoding 2, E6: "no layer gives one yet"). | **no field in the round**: key 9 in 0 Terms |
| A5 `envelope` | "Agreements, Terms, `envelope`" | Terms key 11 `envelope`, the bake's act id (encoding 2, §4). | **no field in the round**: key 11 in 0 Terms |
| A6 `amount` | "Agreements, Terms, `amount` … (draft 26, §4.2, 5.9.2)"; Money's obligation, receipt and claim amounts | None: encoding 2's Terms map has no amount (its §4), and draft 26 has "no key written here" (encoding 3, open item 21). Money draft 14's amounts: no Money act in the round. A report's line amounts (encoding 2, §6) have no header line. | **no field in the round** (stand-in: Money, S3) |
| A7 `keepers` | "Agreements, Terms, `keeper`, and the socket beside it (task K9)" | Terms key 8 `place`, an identifier (encoding 2, §4, E6). Draft 26 made the place the keeper ("the place is now the keeper, and Terms may name one keeper or several", encoding 3, its opening paragraph); no K9 socket in draft 25. | key 8 in 6 Terms; K9 socket: no field in the round |

## Development's lines: every cMIP an act uses (stand-in: Development, S4)

| # | Header draft 1 translates | The round's field | Carried in the round (counted) |
| --- | --- | --- | --- |
| D1 `cmip` | "the field of the act that names the cMIP's Development act": Terms' `body` socket (K1), `completion` (K2), `powers` (K3), `condition` (K4), spots in `parties` (K5), the socket beside `keeper` (K9); a Statement's `kind` (K7); `spec` where it names a cMIP | Terms key 4's socket (K1), key 6 `in_force` (K2, draft 26's `completion`, encoding 3 open item 20), key 7 powers' rules (K3), key 13 (K4), roles' spot sockets in key 2 (K5); a Statement's K7 kind (key 2). A socket's `cmip` is a spec hash of a text act, as the hosts' kit computed it (`{0: kind, 1: creator, 9: text}`, `_team/dubweb/wave-3/check-cat/read.mjs`, `specContent`), or an act id; not a Development act. **No D1 place in draft 1** for two of the round's sockets: key 14 `control` (K6) and key 16 `data` (K8), which left the core with draft 26 (counted beside). | Terms: key 4 in 260, key 6 in 142, key 7 in 1, key 13 in 166, roles in 103; key 14 in 103 and key 16 in 176 (no D1 place). Statements of a K7 kind: 38. Acts under a players' cMIP act type: 109 |
| D3 `tasks` | "the cMIP's specification, Development, field 2, the tasks it fills" | None: the round's cMIP specifications are `{0, 1, 9}` (kind, creator, text), with no Development field 2 (Development draft 12, "Part three", field 2). | **no field in the round** (0 Development acts) |
| D4 `fee` | "the cMIP's specification, Development, field 7, its fee" | None: no Development field 7 in the round's specifications (Development draft 12, field 7). | **no field in the round** |

## In sum (counted)

- **Lines with a field in the round:** 11 of 22: C1 to C5, M1, A1, A3, A7 (as `place`), D1 (by spec hash or act id, not a Development act). C5 lacks `closing_pointer`; A7 lacks the K9 socket.
- **Lines with no field in the round:** 11 of 22: V1 to V5, M2, A2, A4, A5, A6, D3, D4. Each is counted as such in `study.json` (`lines.<line>.fieldInTheRound: false`).
- **Fields of the round with no line in draft 1** (beside, counted): Terms key 0 `replaces` (90), key 14 `control` (103), key 16 `data` (176), key 15 `calls` (75), key 3 `authors` (260, by the header's "No line"), Statement key 0 `agreement` (760); and the report (81 acts), which has no route and no line in draft 1.
