*Data taken from the current Text chapter of `docs/mir/MIR.md` on main (lines 946 to 1056), as data and not as text, for the session that writes Text fresh: its rule numbers with their titles, its act type, its task. Rule numbers are kept because the other chapters and the vectors cite them. Not a source of rules.*

## Rules, by number and title

- Rule 1. Every text field is canonical.
- Rule 2. The client normalizes for the user.
- Rule 3. Plain text, always.
- Rule 4. A text format the client lacks still shows its text.
- Rule 5. Warnings, not rules.
- Rule 6. What you sign is what you saw.
- Rule 7. UTF-8.
- Rule 8. One line break.
- Rule 9. No control characters.
- Rule 10. No trailing spaces or line break.
- Rule 11. No noncharacters.
- Rule 12. NFC.
- Rule 13. Exactly, with the pinned tables.
- Rule 14. What a Text act carries.

- Every number from 1 to 14 is written; none is not written.

## Act types

| Type | Name | Signed by | Adds to |
| --- | --- | --- | --- |
| 0 | Text act | signing key | a sequence |

## Tasks

- 4 Text format: the one task of Text (the frame, §6); asked through the field of a Text act that names a cMIP by fingerprint.
- Header: acts of Text carry no header lines (the frame, §7); the text of a Text act is the human form other acts point to, its header part of that text. (Corrected by the lead after the session's question 7; the earlier line was the lead's error.)

## Pinned values

- Unicode 17.0, the pinned version for the NFC tables (finding F21).
