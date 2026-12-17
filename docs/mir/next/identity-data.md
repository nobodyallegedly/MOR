*Data taken from the current Identity chapter of `docs/mir/MIR.md` on main (lines 336 to 945), as data and not as text, for the session that writes Identity fresh: its rule numbers with their titles, its act types with their numbers, its signature schemes. Rule numbers are kept because the other chapters and the vectors cite them; a number whose rule is not written is named as such and never reused. Not a source of rules.*

## Rules, by number and title

- Rule 1. Genesis.
- Rule 2. Several homes: the home rule, and its default.
- Rule 3. A single home's security is the owner's.
- Rule 4. Self-hosting is a trust model.
- Rule 5. The verifier runs the checks.
- Rule 6. A signing key never adds to the identity chain.
- Rule 7. A chain key signs only rotations.
- Rule 9. A client implements every layer it acts on.
- Rule 12. Anyone can find anyone.
- Rule 13. A stolen signing key and the inbox.
- Rule 14. A link needs both sides.
- Rule 15. Either side may end a link.
- Rule 16. A link gives no authority.
- Rule 17. Private links.
- Rule 18. A home checks before it stores.
- Rule 19. A home keeps and serves.
- Rule 20. A home receipt for every chain act.
- Rule 21. Rely on home receipts.
- Rule 22. What a home serves besides the chain.
- Rule 23. Consult the homes.
- Rule 24. A home's own acceptance conditions.
- Rule 25. Device-bound policies are never the default.
- Rule 26. Why an owner rotates is the owner's business.
- Rule 27. A valid rotation.
- Rule 28. A rotation counts once the homes receipt it.
- Rule 29. One chain key, one rotation.
- Rule 30. First held wins, at each home.
- Rule 31. Declarations ride on the chain key.
- Rule 32. Keep the two keys apart, and back both up.
- Rule 33. Kept acts stay valid.
- Rule 34. Acts left out or disowned are not valid.
- Rule 35. Sequences a rotation does not name.
- Rule 40. The home rule decides between competing rotations.
- Rule 41. With no declared rule, the default.
- Rule 42. A rule changed in a fork waits.
- Rule 43. An outvoted home.
- Rule 44. Two home receipts from one home: a conflict.
- Rule 45. Dishonesty, proven at a position.
- Rule 46. The way out of homes that are gone.
- Rule 47. A client first tries the old homes.
- Rule 48. An old home objects.
- Rule 49. One objection undoes it.
- Rule 50. Closure, by the operator's rotation.
- Rule 51. A home that closes says so.
- Rule 52. Auditors for a single home.
- Rule 53. Both keys always get out.
- Rule 54. The old homes' rotation always wins.
- Rule 55. Re-homed without audit is never final by the next rotation.
- Rule 56. Audit is the owner's choice.

## Rule numbers not written in the current chapter

- 8; 10 and 11; 36; 37 to 39: not written, and never reused. Field 9 of the genesis is not written, and never reused.

## Act types

| Type | Name | Signed by | Adds to |
| --- | --- | --- | --- |
| 0 | Genesis | the first signing key | identity chain |
| 1 | Rotation | the revealed chain key | identity chain |
| 2 | Home receipt | the operator's signing key | the operator's sequence |
| 3 | Routes | signing key | a sequence |
| 4 | Name | signing key | a sequence |
| 5 | Name withdrawal | signing key | a sequence |
| 6 | Link claim | signing key | a sequence |
| 7 | Link confirmation | signing key | a sequence |
| 8 | Link termination | signing key | a sequence |
| 9 | Log summary | the operator's signing key | the operator's sequence |
| 10 | Cosignature | the auditor's signing key | the auditor's sequence |
| 12 | Objection | the operator's signing key | the operator's sequence |
| 13 | Absence statement | the auditor's signing key | the auditor's sequence |
| 14 | Escape endorsement | the owner's current signing key | a sequence |

## Signature schemes

| Scheme | Name | Public key | Signature | Used by |
| --- | --- | --- | --- | --- |
| 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes (x-only) | 64 bytes | signing keys |
| 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | chain keys |
| 3 | SLH-DSA-SHA2-128f (FIPS 205) | 32 bytes | 17,088 bytes | chain keys |
| hash | as the specification defines | as defined | as defined | either, as the specification says |

## Tasks

- 1 Identity proofs and credentials; 2 Naming; 3 Outside link proofs (the frame, §6).
- Header: acts of Identity carry no header lines (the frame, §7).
