# Stand-in: rail Module specification, waits for Development

*DubPay, wave 4, session F, 29 November 2026. Author: Nobody, allegedly. A stand-in, not a rule and not part of `payment-by-rail-draft-1.md`, which reads it in PR-1 to PR-3 and PR-6. Development is not ready (the MOR lead's handover of 29 November, section 5). Swapped whole when Development's redraft lands.*

**Waits for**: Development's redraft of its specification format: fields 5 (the cMIP a Module implements), 11 (a request rail, 0, or a push rail, 1) and 13 (the set of payee, purpose and previous hop the proof binds), as Money draft 14 reads them (Words, **Rail Module**: "Its specification states the rail's kind, a request rail or a push rail (Development, field 11), and what its proof binds, of payee, purpose and previous hop (Development, field 13)"; rule 18: "A request rail binds payee and purpose: Development's format requires field 13 to hold both wherever field 11 is 0, or the specification is no specification"). TRACED.

**Its test form**, in the vectors (an act typed `stand-in: rail Module specification`):

| Field (test only) | Development draft 12 | Meaning |
|---|---|---|
| `implements` | field 5 | the payment cMIP the Module works under, by fingerprint |
| `kind` | field 11 | `request` (0) or `push` (1) |
| `binds` | field 13 | a list of `payee`, `purpose`, `previous hop` |

A specification lacking `kind` or `binds`, or a `request` one whose `binds` lacks payee or purpose, stands for "no specification" (PR-3).
