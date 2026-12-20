*Data taken from the current Envelopes chapter of `docs/mir/MIR.md` on main (lines 1057 to 1339), as data and not as text, for the session that writes Envelopes fresh: its rule numbers with their titles, the numbers not written and where each went, its act types, its header lines, its task, its open values. Rule numbers are kept because the other chapters and the vectors cite them. Not a source of rules.*

## Rules, by number and title

- Rule 4. The signature scheme.
- Rule 5. Canonical text.
- Rule 6. Hints never decide.
- Rule 8. Identity acts are public.
- Rule 9. A new key for every object.
- Rule 11. A private act reaches its recipients with its key.
- Rule 12. A container that fails delivers nothing.
- Rule 15. Forks.
- Rule 16. Order.
- Rule 21. Check the media against the work hash.
- Rule 22. A size that does not match is shown.
- Rule 24. A bake is never withdrawn.
- Rule 26. Operated by identities.
- Rule 27. What relays check.
- Rule 29. Storage and delivery policy.
- Rule 30. Nothing under a specification the client lacks.
- Rule 31. Adopted by opt-in.

## Rule numbers not written, and where each went

- Rules 1, 2 and 3 are not written: they are the frame's rules 1, 2 and 3 (the frame, §3).
- Rule 7 is not written: it is the frame's rule 7 (the frame, §3).
- Rule 10 is not written: it is the frame's rule 8 (the frame, §3).
- Rule 13 is not written: it is the frame's rule 4 (the frame, §3).
- Rule 14 is not written: it is the frame's rule 5 (the frame, §3).
- Rule 20 is not written: it is the frame's rule 6 (the frame, §4).
- Rule 23 is not written: Money, rule 2.
- Rule 25 is not written: the frame, §7.
- Rule 28 is not written: a relay's statement of the acts it holds is no act of the core, and how a relay program states what it does is Development's (the frame, §7; Development, §3, "A relay program").
- Rule 32 is not written: that a text is shown as plain text whatever its text format, and that a text format the client lacks makes nothing unchecked, is Text's (Text, rules 3 and 4; the frame, §5, rule 4).
- Rules 17, 18 and 19 are not written; never reused (the record of why is the current companion's, not given).
- 33 and above: none exists.

## Act types

| Type | Name | Public or private |
| 0 | Bake | public; its media may be locked |
| 1 | Key delivery | private, addressed to its recipient, in a sealed container; or public, addressed to no one, to make something public |
| 4 | Encryption key | public (rule 8) |
- Types 2, 3 and 5 are not defined, and no such number is reused. The bake's fields 7 and 8 are not written, and never reused.

## Header lines of Envelopes (the frame, §7)

| # | Name | Translates | Statement or pointer | Carried | Form |
| V1 | `media` | Bake (type 0), field 0, the media type | pointer: the media type | always on a bake | `mspec` |
| V2 | `work` | Bake (type 0), field 1, the work hash | pointer: the work | always on a bake | `mwork` |
| V3 | `size once unlocked` | Bake (type 0), field 3 | statement | always on a bake | a number of bytes |
| V4 | `locked or public` | Bake (type 0), field 5, the media's content key: its presence | statement | always on a bake | `locked` where field 5 is absent, `public` where it is present |
| V5 | `opens` | Key delivery (type 1), field 0, with field 2 | pointer: the act whose key it carries, or the bake whose media key it carries | always on a key delivery | `mact`; where field 2 is present, `the media of` and the bake's `mact` |

## Tasks

- 5 Media interpretation (Bake, field 0): the one task of Envelopes.
- 11 Anchoring is Agreements' (the ledger, 17 December, 14:58, ""Anchoring" is the pointing"): its row and its paragraph on the anchoring cMIP and its Modules are not Envelopes'; the code for it, `core/src/envelopes/anchoring.rs`, keeps its place until the codemeister moves it.

## Open values

- `XWING`: the SHA-256 of the X-Wing draft's revision 11 as released, written in at the freeze.
- The running-summary test vectors `S(0)` to `S(11)` and the three-act sequence: given with the conformance vectors.
- The bake's field 9, `text`: its key number, as the code has it.
- The lock: XChaCha20-Poly1305, one scheme (the frame, §9).
