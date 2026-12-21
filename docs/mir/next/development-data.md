*Data taken from the current Development chapter of `docs/mir/MIR.md` on main (lines 2004 to 2233), as data and not as text, for the session that writes Development fresh: its rule numbers with their titles, the numbers not written, the specification's format (its CDDL, the bytes as far as they are fixed), the kinds, the header lines, that it hands no task, its open values. Rule numbers are kept because the other chapters cite them. The code (`core/src/development.rs`) is of an older draft: it still knows kinds 6 (the MICS) and 8 (the MIP), which left, and lacks fields 14 to 16 and kinds 9 and 10; it is read for keys only. Not a source of rules.*

## Rules, by number and title

- Rule 1. Named by its act.
- Rule 2. Types by specification.
- Rule 3. The creator's signature.
- Rule 4. Never updated.
- Rule 5. Data formats outlive Modules.
- Rule 6. One numbering.
- Rule 7. What a task asks.
- Rule 8. Only the tasks it declares.
- Rule 9. Modules within cMIPs.
- Rule 10. Unchecked until adopted.
- Rule 11. Adoption by opt-in.
- Rule 12. Moving off a cMIP.
- Rule 13. Signing what it computes.
- Rule 15. Usage is evidenced by a party, never by the Module.
- Rule 17. No core registry.
- Rule 18. New act types need no task.
- Rule 20. Add, never subtract.
- Rule 22. A rule names its machine.
- Rule 23. The rule decides; the text explains.
- Rule 24. A mismatch is a bug.
- Rule 26. One root, seven names.
- Rule 27. A successor changes the prefix.

## Rule numbers not written

- Rule 14 is not written (§3, "Numbers never reused").
- Rule 16 is not written (§3, "Numbers never reused").
- Rule 19 is not written: an agreement names cMIPs in its sockets and nowhere else (Agreements, §3), and Terms have no field for a specification outside them; what rule 19 asked of a client, that it sign nothing under a specification it does not implement, is Envelopes' rule 30 (the frame, §2).
- Rule 21 is not written (§3, "Numbers never reused").
- Rule 25 is not written (§3, "Numbers never reused").

## The one type, and its format (the bytes)

- Specification, type 0, signed by the signing key, adds to a sequence. No other type. Fields 1, 7, 8, 10 and 12 are not written; the numbers of fields 14, 15 and 16 and of kinds 9 and 10 are the current chapter's, kept.

```cddl
specification = {
  0 => uint,               ; kind: 0 a cMIP, a media type among them, 1 a Module, 2 a unit, 5 a signature scheme,
                           ; 9 a relay program, 10 a client; 4, this document, and 7, a test suite, are
                           ; never an act (rule 26); 3, 6 and 8 are not given, and never reused
  ? 2 => [+ uint],         ; tasks: each task this cMIP fills, by its number in the frame's table (the frame, §6);
                           ; ascending, without repeats
  ? 3 => [+ type-def],     ; the act types it defines, for discovery (below)
  ? 4 => [+ hash],         ; dependencies: the specifications it relies on or implements, by fingerprint, for discovery
  ? 5 => hash,             ; implements: for a Module, the cMIP it implements, by act id, or this document or a chapter of it, by its fingerprint
  ? 6 => [+ rule-ref],     ; its verification rules (rule 22)
  9 => hash,               ; text: the act id of the Text act that carries the specification's words (the frame, §4)
  ? 11 => uint,            ; a rail Module's kind: 0 a request rail, 1 a push rail (Money, §2)
  ? 13 => [* uint],        ; what a rail Module's proof binds: ascending, without repeats, from 0 the payee,
                           ; 1 the purpose, 2 the previous hop; empty, none; holding 0 and 1 where field 11 is 0
  ? 14 => [+ uint],        ; needs: the fields, by key, that an act naming this cMIP in a socket must carry for it
                           ; (Agreements, 5.8.4); ascending, without repeats
  ? 15 => [+ kind-def],    ; the declaration kinds it defines (Identity, rule 31), for discovery (below)
  ? 16 => [+ uint]         ; layers: for a relay program or a client, the layers whose acts it implements,
                           ; numbered as the frame counts them (the frame, §2); ascending, without repeats
}                          ; fields 1, 7, 8, 10 and 12 are not written (below): a specification carrying one is outside its format

type-def = [ type: uint, name: tstr, payload-schema: tstr ]   ; the schema in CDDL, under Identity's conventions
kind-def = [ kind: uint, name: tstr ]
rule-ref = [ bytes-hash: hash, machine: hash ]   ; the rule's binary, by its work hash; the machine it runs on,
                           ; by its fingerprint (rule 22)
```

## Kinds

| Kind | Name | An act | Carries, besides fields 0 and 9 |
| --- | --- | --- | --- |
| 0 | cMIP | yes | field 2 where it fills a task; MAY carry 3, 4, 6, 14, 15 |
| 1 | Module | yes | field 5; where field 5 names a payment cMIP, 11 and 13; MAY carry 3, 4, 6, 15 |
| 2 | unit | yes | MAY carry 4 |
| 3 | not given | no | a media type is a cMIP, kind 0, whose field 2 declares task 5; the number is never reused |
| 4 | the MIR | no | its fingerprint, and each chapter's name, computed from their text (rule 26) |
| 5 | signature scheme | yes | MAY carry 4, 6 |
| 7 | test suite | no | as the MIR |
| 9 | relay program | yes | MAY carry 4, 16 |
| 10 | client | yes | MAY carry 4, 16 |

## The header lines

| # | Name | Translates | Statement or pointer | Carried | Form |
| D1 | `cmip` | the field of the act that names the cMIP, as its layer's part lists its sockets (Text, task 4; Envelopes, tasks 5 and 11; Money, tasks 6, 16 and 17; Agreements, tasks 18 to 24); and inside field 0, `spec`, where it names a cMIP's act type | pointer: the cMIP, by its fingerprint, which is its MOR name | for each cMIP named | `mspec`, then `in` and the field's name; for an entry of a list, its position (`in parties, party 3`; `in powers, entry 1`), and for an entry of `powers` then `, sort` and its sort, as Agreements' part names it (Agreements, §3); on a specification's own act, one group for itself, its D1 written `this act` |
| D3 | `tasks` | the cMIP's specification, field 2 | statement | for each cMIP named | each task it declares, by its layer's name and the task's name in the frame's table (`Agreements, Ending condition`; `Money, Routing`), entries separated by `; `: every task it declares, not only the one it is named for; `none` where field 2 is absent |
| D5 | `parameters` | the parameters the socket holds beside the cMIP | statement | wherever the socket holds parameters | `as` the cMIP's `mspec` `reads them:`, then the translation of those bytes that the cMIP's own specification gives; where it gives none, `no translation given`; never a translation of the header's own, and never a fingerprint of the parameters. The form in which a specification gives the translation is not given (§6) |

## Tasks

- Development hands no task to cMIPs, and no field of a specification is a socket (the current chapter, §5). The tasks the other parts hand are numbered once in the frame's table.

## After the decision of 18 to 20 December (the ledger, "The chain key is post-quantum")

- A signature scheme published as a specification (kind 5) is never an identity's key's: an identity's keys are on founding schemes 1 and 2 only (the frame, §9, as rewritten; Identity, rules 1 and 27). Kind 5 remains for signatures inside payloads, as a cMIP or an agreement defines them. A post-quantum signing scheme is MOR2's.

## Open values, as the current chapter lists them

- **The seven names** (§3, `DEVELOPMENT`; rule 26; the frame, §9): each computed by rule 26's recipe over its chapter's text, cut as rule 26 says; their values wait for the frozen text.
- **The numbers of fields 14, 15 and 16, and of kinds 9 and 10** (§3): the scribe's.
- **The form in which a specification gives the translation of its parameters** (D5): not given; a tool writes `no translation given`.
- **How a cMIP names a part of a body it reads** (Agreements, task 18): a cMIP that reads parts names them in its own parameters; the core gives no form.
- **What a cMIP needs that depends on its parameters** (field 14; Agreements, 5.8.4): field 14 declares what the cMIP needs in every case; a need that depends on its parameters is not declared in bytes, and what then follows is the cMIP's own answer in its socket, not Agreements' invalid.
- **The word of line C5's entries** (`implements`): the scribe's.
- **How a specification's text states, for people, what its fields declare** (§3): its header (the frame, §7) and its words; no further form is given.
- **A key-exchange specification for sealing** (Envelopes, §3): no kind of this part gives one; where one is looked at is the MOR2 case study (the ledger, 6 December, "The post-quantum door: not specified yet").
- **Length bounds**: none beyond the formats'; relays set their own.
