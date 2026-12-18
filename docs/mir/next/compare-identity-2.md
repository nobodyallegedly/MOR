# Compare, second pass: Identity, the current chapter against the fresh one after the restore

*A record of work by a fresh reviewer session, not a decision. It sets the current Identity chapter (`docs/mir/MIR.md`, the part headed `## Identity`, lines 336 to 945) beside the fresh Identity chapter (`docs/mir/next/MIR.md`, from `# Identity`, line 263, to the end) and the new frame above it (lines 1 to 261), as committed at 8a663b3 ("restored after the first compare"). The working tree's HEAD is d817a70, one commit later, which changes only `docs/mir/next/MIR-companion.md`; `docs/mir/next/MIR.md` is the same at both. The code read is `core/src/identity.rs`, `sig.rs`, `hash.rs`, and `chain.rs`, `merkle.rs`, `envelopes.rs` where the chapters hand off. The first compare (`docs/mir/next/compare-identity.md`, untracked in the working tree, written against f78e8cc) is used as a checklist (D). The ledger (`docs/decisions.md`) is read with its "Arrived at" and "The lead's" lines as the lead's readings, to check. "Current" means the chapter in `docs/mir/MIR.md`; "fresh" the chapter in `docs/mir/next/MIR.md`; "the new frame" its lines 1 to 261. C, N and K below are current, fresh and code. Nothing is quoted beyond a short phrase.*

## A. Every unit of the current chapter

### A.1 The rules, by number

Fresh rules are cited by the fresh chapter's own numbers, which keep the current numbers.

| rule | verdict | where in fresh, and what differs |
| --- | --- | --- |
| 1 Genesis | FOUND whole | rule 1: every genesis check (no `signer`, `binding`, `prev`, `objects`; key in the signature is the declared key; at least one home; rule fits; audit satisfiable); failure invalid; position 0; signer of a genesis is the identity. |
| 2 Several homes | FOUND whole | rules 2 and 41: counting by distinct operators (null and own id as one), checks of a declared rule, default never a third form, at most one of two competitors counts. The default itself is in rule 41. |
| 3 Single home's security | FOUND whole | rule 3: client conformance kept, reaching single and authoritative homes; adds a verifier sentence (E). |
| 4 Self-hosting | FOUND whole | rule 4: no receipts, the served rotation stands in, one held rotation counts, first-held-wins does not apply, homeless only with an escape endorsement and the new homes' receipts, never gone, two served rotations a fork left only by the escape. |
| 5 The verifier runs the checks | FOUND whole | rule 5: the procedures listed in order, unstated failure invalid, unchecked for want of an act, the signature and binding check (pointing to rule 7). Adds the MUST NOT take a home's word (E). |
| 6 Signing key never adds to the chain | FOUND whole | rule 6. |
| 7 Chain key signs only rotations | FOUND with a difference | rule 7 keeps "any other act so signed is invalid" and carries current everyday check 2. One answer differs: current says an everyday act whose signature key is not the key its binding's chain act set is **invalid**; fresh says **not valid**. Current also says the end case is not valid "unless this check shows it invalid", a precedence fresh does not state. |
| 8 | FOUND whole (not written in either; named in both) | "Rule 8. Not written." |
| 9 Client implements every layer | FOUND IN THE FRAME | rule 9 points to the new frame §2 (client conformance) and §3 (unimplemented scheme unchecked). Current says a client meeting an unimplemented layer answers unchecked; the new frame §2 says only that it MUST NOT treat it as valid. |
| 10, 11 | DROPPED WITH A DECISION | "'Disputed' joins the answers; succession retires…", 11 December (the lead's line: the witness act's rules go). Fresh names them not written. |
| 12 Anyone can find anyone | FOUND whole | rule 12, with the address-announcing sentence of current "A home's address". |
| 13 Stolen signing key and the inbox | FOUND whole | rule 13, stated cost restored. |
| 14 A link needs both sides | FOUND whole | rule 14, client conformance restored; adds the answer "not shown" (E). |
| 15 Either side may end a link | FOUND whole | rule 15 (reach through acts naming the termination; existence not erased); type 8 text says the MOR side signs. |
| 16 No authority | FOUND whole | rule 16, spelled out. |
| 17 Private links | FOUND in part | rule 17 has every clause but two. Missing: the key of a private link act is delivered only to whoever should see it (current points to Envelopes for how); and, of what a verifier found at the homes, that a link's standing from one verifier's fetch is never needed for anything binding (fresh keeps only "a link decides nothing binding"). |
| 18 A home checks before it stores | FOUND in part | rule 18 says a home MUST check a chain act before accepting and receipting it. Missing: a home MUST NOT store an invalid rotation. Fresh adds two sentences (E). |
| 19 A home keeps and serves | FOUND with a difference | rule 19 keeps MUST NOT drop and MUST serve the full chain, and widens the MUST to "the identity's acts lodged with it, to whoever asks". Current puts a MUST only on the chain (and, rule 22, on sealed private links) and a SHOULD on routes, names and public links; fresh rule 22 keeps that SHOULD. |
| 20 A receipt for every chain act | FOUND whole | rule 20, with current receipt check 1 (a receipt not agreeing with its act is neither support nor conflict). |
| 21 Rely on receipts | FOUND whole | rule 21: client SHOULD kept; a verifier MUST added (E); receipt check 3 (home not in the list in effect) here. |
| 22 What a home serves besides the chain | FOUND whole | rule 22. |
| 23 Consult the homes | FOUND whole | rule 23, client conformance. |
| 24 Acceptance conditions | FOUND whole | rule 24, the device cost marked "stated cost". |
| 25 Device-bound policies | FOUND whole | rule 25. |
| 26 Why an owner rotates | FOUND whole | rule 26. |
| 27 A valid rotation | FOUND whole | rule 27 carries rotation checks 1 to 7 in order; failing any but the kept-tip fit, never a rotation, may sign again. |
| 28 A rotation counts once receipted | FOUND whole | rule 28: unchecked, acts bound to the new key too, proof not permission, self-hosted on the rotation alone. |
| 29 One chain key, one rotation | FOUND in part | rule 29 carries all of current's client conformance. Missing: the chain-key Module is **air-gapped** (fresh: "the key Module that holds the chain key", checking "offline"). |
| 30 First held wins | FOUND whole | rule 30, the duty being to reject a second rotation revealing the same chain key. |
| 31 Declarations ride on the chain key | FOUND whole | rule 31. |
| 32 Two keys apart, both backed up | FOUND whole | rule 32 keeps separate seeds and devices and backing up the chain acts; adds MUSTs and a stated cost (E). |
| 33 Kept acts stay valid | FOUND whole | rule 33, with the escape endorsement exception and rotation check 7. |
| 34 Left out or disowned | FOUND whole | rule 34, with later acts staying valid and a disowned hash outside the ancestry having no effect. |
| 35 Sequences not named | FOUND whole | rule 35, client SHOULD track kept. |
| 36 | DROPPED WITH A DECISION | 11 December (the lead's line: the collapsing of old disputes goes with the witness act). Named not written. |
| 37 to 39 | DROPPED WITH A DECISION | 11 December, succession retires from Identity. Named not written. |
| 40 The home rule decides | FOUND whole | rule 40. |
| 41 The default | FOUND whole | rule 41. |
| 42 A rule changed in a fork waits | FOUND whole | rule 42. |
| 43 An outvoted home | FOUND whole | rule 43; adds included commentary (E). |
| 44 A conflict | FOUND whole | rule 44 with current conflicting-receipts steps 1 and 2. |
| 45 Dishonesty proven | FOUND with a difference | Current: proven when a conflict at the position **survives** the home's own rotations and, under audit, both receipts sit under cosigned summaries; a conflict survives once **either** a counting rotation of the home keeps both receipts **or** both sit under cosigned summaries. Fresh rule 45 defines survival only as a counting rotation of the operator keeping both, so under audit it needs both conditions, and without audit cosigned summaries alone never prove. The code (`chain.rs`, a receipt is "protected" if under a cosigned summary or kept by an operator's rotation; two protected receipts make the operator dishonest) follows current. Consequences at later and earlier positions: whole. |
| 46 The way out | FOUND whole | rule 46 and the homeless procedure paragraph. |
| 47 Client tries the old homes | FOUND whole | rule 47. |
| 48 An old home objects | FOUND whole | rule 48, with the objection and absence statement checks. |
| 49 One objection undoes it | FOUND whole | rule 49. |
| 50 Closure | FOUND in part | rule 50 keeps: key 12, valid on any rotation, effect only where the signer is a declared operator, homes read as gone, own sequences untouched. Missing: closure ends the signer's role as an operator **for good** (no later rotation reopens it). The code reads the first counting closing rotation as permanent. |
| 51 A home that closes says so | FOUND whole | rule 51 (SHOULD); adds a sentence (E). |
| 52 Auditors for a single home | FOUND whole | rule 52: client SHOULD; the cost he read (see A.2 on its punctuation); also carries the audit's threshold check and receipt check 4. |
| 53 Both keys always get out | FOUND whole | rule 53 with "Escape with both keys" and the endorsement's signer and binding. |
| 54 Old homes' rotation always wins | FOUND whole | rule 54. |
| 55 Re-homed without audit | FOUND whole | rule 55 with current "Finality" and "Re-homed without audit". |
| 56 Audit is the owner's choice | FOUND whole | rule 56. |

### A.2 The definitions

| current term | verdict | note |
| --- | --- | --- |
| Genesis | FOUND whole | |
| Owner | FOUND whole | fresh adds "holds the current signing key and the chain key its chain last committed". |
| Owner's stated cost (read by him, 14 December, item 3: "Yes fine as is.") | FOUND with a difference | Two wording changes to a cost he read: "is the owner" becomes "is, to every verifier, the owner", and "the one robbed" becomes "the person robbed"; the colon and comma become semicolons. |
| Signing key | FOUND whole | |
| Chain key | FOUND with a difference | Current: a key **of a post-quantum scheme**, committed in advance, revealed and used once; the schemes table marks schemes 2 and 3 for chain keys and 1 for signing keys. Fresh: committed, revealed, signs once; no scheme required; §3 says which founding scheme a key uses is the owner's choice; the table has no "used by" column. |
| Chain key's included commentary | FOUND whole | reworded as the ledger asked ("made more elegant", 11 December). |
| Identity chain, position | FOUND whole | |
| Rotation | FOUND whole | |
| Sequence | FOUND IN THE FRAME | new frame §3 "Sequences"; the owner's choice of one or several, and parallel devices, are in fresh §2 "Everyday act". |
| Everyday act | FOUND whole | |
| Binding | FOUND IN THE FRAME | new frame outside key 1; fresh §2 "Everyday act" says what it names; not a bold term of the chapter. |
| Kept tip; kept ancestry | FOUND whole | |
| Disowned | FOUND whole | |
| Home, address hint | FOUND whole | |
| Operator | FOUND whole | inside "Home". |
| Self-hosted home; self-hosted identity | FOUND with a difference | Current: a self-hosted identity is one that is its own home. Fresh: one whose **only** home is self-hosted. An identity with a self-hosted home and others falls under rule 4 in current's wording; not in fresh's. The code treats the identity's own home the same alone or authoritative. |
| Home receipt | FOUND whole | |
| Home rule, authoritative, threshold | FOUND whole | |
| Log summary | FOUND whole | |
| Auditor | FOUND whole | inside "Log summary". |
| Audit, cosigned | FOUND whole | |
| Counts | FOUND whole | widened to objections, absence statements, cosignatures. |
| Route, outbox, inbox | FOUND whole | |
| Name | FOUND whole | |
| Link, claim, confirmation, termination | FOUND whole | |
| Declaration, declarations slot | FOUND whole | |
| End | FOUND whole | adds the name "transfer" (E). |
| Homeless rotation | FOUND whole | |
| Gone | FOUND whole | |
| Objection | FOUND whole | |
| Absence statement | FOUND whole | |
| Closure | FOUND whole | current calls it a declaration; fresh a flag, which is what key 12 is. |
| Escape endorsement | FOUND whole | |
| Final, provisional | FOUND whole | |
| Proven dishonest | FOUND with a difference | as rule 45. |
| Answer: invalid | FOUND whole | rule 5's answers paragraph. |
| Answer: not valid | FOUND whole | |
| Answer: unchecked | FOUND whole | |
| Answer: fork (chain acts; routes acts) | FOUND whole | |
| Answer: not an Identity act | FOUND IN THE FRAME | new frame §5, "not an act of that layer". |
| Answer: as shown | FOUND whole | |

### A.3 Procedures, sections, stated costs, commentary, open parameters

Found whole, each where named: §1 Purpose (fresh §1); hashes, the tag `MOR/safety`, plain SHA-256 only in the log's tree; scheme values and lengths; FIPS 205 pure mode, context `MOR`; the chain key commitment; Identity acts public save a private link (rule 17); chain acts' outside and inside, and what is not read on them (§3 "The outside and the inside"); the `hash` and `scheme` forms; the shared parts (§3 forms); the types and their signers (§3 "Which key signs which type"); types 11, 15 and 16 not written; an Identity act on a list in a header; every format, type 0 to 14 (§3); kept-tip `S(p)`; the receipt's log counter; private links stored sealed; the Merkle tree; cosignature signer; objection, absence, endorsement formats; the verification procedures and their order (rule 5); everyday checks 1 to 3 (rules 7, 33 to 35); "Which value counts" (paragraph after rule 17); home receipt checks 1 to 5 (rules 18, 20, 21, 52, "Evidence counts"); a self-hosted home signs no receipts (rule 4); resolving an operator; a home's address (rule 2, rule 12, §2 Home, new frame §7 and §9); rotation checks 1 to 7 (rules 27, 33, 50); which rotation counts; a fork of the identity chain; what stops a chain, its eight reasons and their order; §4.6's head (rule 33); evidence counts only while kept; every verifier gives the same answer; a verifier that cannot tell (rule 5 paragraphs); the end, one way, no authority, its included commentary (rule 31, "The end"); conflicting receipts 1 to 3 (rules 44, 45); the homeless procedure, steps 1 to 5 and "gone"; objection and absence checks; escape with both keys; the escape endorsement; finality; re-homed without audit (rule 55); log summaries and audits 1 to 3; inclusion proofs travel; tasks 1, 2, 3; key Modules need no task, a scheme installed by rotation; open parameter, a shorter proof of kept ancestry (fresh §6); stated costs at rules 13, 24, 52; the end's commentary.

FOUND IN THE FRAME: closed maps; signatures sign the act id; an unimplemented scheme unchecked; the specification an act names, `IDENTITY` (new frame §9; fresh rotation table names it); the human forms; the envelope's shape; one signer, two acts for two identities (§4.2 head); the checks on every act (new frame "Opening"); §5's intro (task numbering, new frame §6); open parameters `IDENTITY`, how a home is queried (new frame §7), length bounds (new frame "No length bound").

Not whole:

- **The schemes table** (current §3): FOUND with a difference. Current has a "used by" column (scheme 1 signing keys; 2 and 3 chain keys; a fingerprint either, as its specification says). Fresh drops it and says the choice of scheme is the owner's for any key.
- **What an Identity act names in `objects`**: FOUND with a difference, one point. Current: an objection, absence statement or escape endorsement carrying more than its one entry is **outside its format** (not an Identity act). Fresh: more entries, or none, makes the act **invalid**. Everything else of the table, and the note that two Identity acts naming one act are a fork Identity reads as normal, is whole.
- **Link claim, confirmation and termination** (current §3 text): FOUND in part. Missing: either side may start a link; an account on another protocol can sign the claim's act id first, and the MOR identity then publishes the claim carrying that signature as its proof.
- **The proofs as a verifier is handed them**: FOUND in part. Missing: the verifier holds both acts of an inclusion proof and of a consistency proof; the consistency path is that of RFC 9162 section 2.1.4.1 (fresh: "section 2.1.4").

## B. The formats, field by field: differences only

| # | item | C | N | K |
| --- | --- | --- | --- | --- |
| 1 | schemes for chain keys | post-quantum (definition); table: 2, 3 for chain keys | any; owner's choice | no restriction, save a leftover: a genesis with no signing key must be signed under 2 or 3 |
| 2 | genesis key 0 | required | required | optional (the collective's leftover) |
| 3 | rotation key 2 | required | required | optional (same leftover; a rotation of a keyless identity names no kept tip) |
| 4 | rotation key 9 | not written, never reused | not written, never reused | `successor = [tstr, bstr] / null`, carried into chain state |
| 5 | the end | declaration `[IDENTITY, 0, true / protocol-id]` at key 8; genesis carrying one invalid; MOR pointer not valid | the same, `other-side` | no end declaration read; no genesis check |
| 6 | types 15, 16 | not defined, never reused | not written, never reused | 15 witness, 16 chain signature, both decoded and checked |
| 7 | the other side | `protocol-id` | `other-side` | `successor` (same shape) |
| 8 | objection, absence, endorsement with more or no `objects` entries | outside its format | invalid | `IdError::Check`, answered invalid |
| 9 | a payload outside its type's format | not an act of that layer | the new frame's "not an act of that layer" | `Status::Invalid` for every format error |
| 10 | everyday act signed with a key its binding did not set | invalid | not valid | invalid |
| 11 | claim with no confirmation | "not a link"; no answer word | not shown, naming what is missing | `LinkSeen::NotLinked` |
| 12 | what stops a chain | eight reasons, ordered | the same | seven variants: `NoGenesis`, `GenesisUnknown`, `GenesisInvalid`, `End`, `Pending`, `Contested`, `CannotTell`; no "an end", no separate fork of final homeless rotations |
| 13 | answer words in general | invalid, not valid, unchecked, fork, as shown | the same | `Void`, `Unknown`, `Pending`, `NotCounting`, `Scoped`, `Disputed` beside `Valid` and `Invalid` |
| 14 | an Identity act disowned or abandoned and relied on | not valid (reliance is Agreements') | not valid | `Disputed` where acknowledged or recorded (`chain.rs`, everyday binding to an abandoned rotation) |
| 15 | chain key commitment tag | `MOR/safety` | `MOR/safety` | value `MOR/safety` (`hash.rs`); the doc comment at `sig.rs` line 117 still writes `MOR/chain_key` |
| 16 | consistency proof path | RFC 9162 §2.1.4.1, checked by §2.1.4.2 | "§2.1.4", checked by §2.1.4.2 | not checked (only inclusion, `merkle.rs`) |
| 17 | self-hosted identity | its own home | its only home self-hosted | `Operator::Own` stands in wherever it is the deciding home |

Agreed by all three and not listed: `scheme`, `signing-key` and its lengths, `chain-key-commit` and its recipe (K also requires the signature's scheme to equal the commitment's, which N now says), `home`, `home-rule`, `audit`, `declaration`, `kept-tip`, the genesis and rotation keys 0 to 8, 10 to 12, receipt keys and log counter, routes and `route`, name, link claim, log summary and Merkle tree, inclusion proof, cosignature, objection, absence (key 1 "seen"), escape endorsement, the four `objects` entries, the endorsement's binding.

## C. The citations

### C.1 From the other chapters of `docs/mir/MIR.md`

Each cited rule or section counts once; "rules 33 and 34" counts two.

| line | chapter | cites | subject | in fresh | verdict |
| --- | --- | --- | --- | --- | --- |
| 970 | Text | §4.2 | checks on every act, everyday checks | no §4.2; "The checks on every act", rule 7 | DOES NOT LAND |
| 971 | Text | §4.2 | when an act is unchecked | rule 7, rule 5 answers | DOES NOT LAND |
| 973 | Text | §2 | sequences | §2 Everyday act | LANDS |
| 973 | Text | §4.6 | sequences, kept lines | rules 33 to 35 | DOES NOT LAND |
| 989 | Text | §2 | everyday act | §2 | LANDS |
| 1065 | Envelopes | §2 | signers, keys, bindings | §2 | LANDS |
| 1065 | Envelopes | §4.6 | kept tips | rules 33 to 35 | DOES NOT LAND |
| 1065 | Envelopes | §4.3 | routes | rule 12, type 3, "Which value counts" | DOES NOT LAND |
| 1092 | Envelopes | §4.4 | relay named by operator | §2 Home | DOES NOT LAND |
| 1099 | Envelopes | rule 9 | unimplemented scheme unchecked | rule 9, pointing to the new frame §3 | LANDS |
| 1102 | Envelopes | "(§4.3)", read as Identity's | routes fork | "Which value counts" | DOES NOT LAND (and as written it names Envelopes' own §4.3) |
| 1145 | Envelopes | §2 | everyday act | §2 | LANDS |
| 1149 | Envelopes | §3 | `[scheme, key]` | §3 forms | LANDS |
| 1159 | Envelopes | "Routes (type 3)" | versions | "Type 3, Routes" (title renamed) | LANDS |
| 1216 | Envelopes | §3 | signature, scheme | §3 | LANDS |
| 1216 | Envelopes | rule 9 | scheme unchecked | rule 9 | LANDS |
| 1226 | Envelopes | rule 17 | private link the exception | rule 17 | LANDS |
| 1234 (×2) | Envelopes | "Which value counts", 2 | routes chain, fork | "Which value counts", routes first; items are not numbered | LANDS ×2 |
| 1272 | Envelopes | rule 12 | nothing forces propagation | rule 12 | LANDS |
| 1272 | Envelopes | §2 | inbox route | §2 Route | LANDS |
| 1272 | Envelopes | §3, "Routes (type 3)" | inbox route | "Type 3, Routes" | LANDS |
| 1274 | Envelopes | §4.4 | first hop | new frame §7 | DOES NOT LAND |
| 1276 | Envelopes | (Identity) | outbox routes per scope | §2 Route | LANDS |
| 1298 | Envelopes | §4.4 | relay named by operator | §2 Home | DOES NOT LAND |
| 1316 | Envelopes | rule 34 | rotation leaves thief's act not valid | rule 34 | LANDS |
| 1352 | Money | §2; rules 6, 7 | two keys | §2, rules 6, 7 | LANDS ×3 |
| 1352 | Money | rule 31 | declarations slot | rule 31 | LANDS |
| 1352 | Money | rules 33, 34 | what a rotation keeps | rules 33, 34 | LANDS ×2 |
| 1371 | Money | §2 | declaration | §2 | LANDS |
| 1416 | Money | §1 | declarations carry no `for` | §1 | LANDS |
| 1430 | Money | rule 31 | slot | rule 31 | LANDS |
| 1492 | Money | rule 33 | later rotation decides a fork | rule 33 | LANDS |
| 1494 | Money | rules 7, 31 | chain key only | rules 7, 31 | LANDS ×2 |
| 1496 | Money | rule 13 | inbox route redirected | rule 13 | LANDS |
| 1496 | Money | rule 34 | disowned pointer | rule 34 | LANDS |
| 1522 | Money | rule 34 | left-out pointer | rule 34 | LANDS |
| 1590 | Money | §3, "Routes (type 3)" | inbox route | "Type 3, Routes" | LANDS |
| 1628 | Agreements | rules 33, 34; rule 31 | keeps; slot | same | LANDS ×3 |
| 1649 | Agreements | §3 | identity hash | §2 Genesis, §3 | LANDS |
| 1679 | Agreements | §4.2 | binding | rule 7 | DOES NOT LAND |
| 1889 | Agreements | rule 34 | left out | rule 34 | LANDS |
| 1915 | Agreements | §4.7 | the end | rule 31, "The end" | DOES NOT LAND |
| 1965 | Agreements | rule 34 | not valid | rule 34 | LANDS |
| 2012 | Development | rules 33, 34; rule 31 | keeps; slot | same | LANDS ×3 |
| 2016 | Development | §2 | declaration, slot, home, operator | §2 | LANDS |
| 2033 | Development | rule 9 | scheme unchecked | rule 9 | LANDS |
| 2034 | Development | rule 34 | left out | rule 34 | LANDS |
| 2037 | Development | §2 | sequences | §2 | LANDS |
| 2037 | Development | §4.6 | sequences | rules 33 to 35 | DOES NOT LAND |
| 2055 | Development | §2 | everyday act | §2 | LANDS |
| 2074 | Development | rule 31 | kinds | rule 31 | LANDS |
| 2079 | Development | "Identity's conventions" | CDDL conventions | §3 "Identity's conventions" (exact title) | LANDS |
| 2111 | Development | §3 | scheme by fingerprint | §3 | LANDS |
| 2111 | Development | rule 9 | scheme unchecked | rule 9 | LANDS |
| 2113 (×2) | Development | §2 | roles; operator's acts | §2 Home, Route | LANDS ×2 |
| 2121 | Development | "Identity's conventions" | shared parts' names | §3 | LANDS |
| 2147 | Development | rule 34 | left out | rule 34 | LANDS |
| 2161 | Development | §5 | key Module, no task | §5 last item | LANDS |
| 2165 | Development | rule 9 | scheme unchecked | rule 9 | LANDS |
| 2211 | Development | §4.7 | the end | rule 31, "The end" | DOES NOT LAND |
| 2219 (×2) | Development | rule 31 | kind; unchecked for an unadopted spec | rule 31 (the unchecked half is not said there) | LANDS ×2 |
| 2219 | Development | §4.7 | kinds under a part's own name | rule 31, "The end" | DOES NOT LAND |

Totals: 73 citations; 59 land, 14 do not. Every miss is a numbered subsection (§4.2, §4.3, §4.4, §4.6, §4.7) the fresh chapter does not have, or line 1102's ambiguous "§4.3".

### C.2 The current frame's lines (lines 1 to 335, for completeness)

| line | cites | in fresh | verdict |
| --- | --- | --- | --- |
| 35 | rules 1, 5, 27 | rule 5 now names the binding check, pointing to rule 7 | LANDS ×3 |
| 42 | "(Identity; rule 4)", rule 4 being the current frame's own | rule 35 for the sequence | LANDS |
| 93 | Identity's `[scheme, key]` | §3 `signing-key` | LANDS |
| 101 | §2, address hint | §2 Home | LANDS |
| 120 | §2, binding | §2 Everyday act | LANDS |
| 141 | §1, no `for` | §1 | LANDS |
| 150 | §3, scheme | §3 | LANDS |
| 172 | §3, "Rotation (type 1)" | "Type 1, Rotation" and `kept-tip` | LANDS (title renamed) |
| 186 | §2, everyday act | §2 | LANDS |
| 188 | §2, sequences | §2 | LANDS |
| 193 (×2) | §4.6 | rules 33 to 35 | DOES NOT LAND ×2 |
| 213 | §3, "Genesis (type 0)", a genesis's signer | said in §3 "The outside and the inside" and rule 1, not under "Type 0, Genesis" | DOES NOT LAND |
| 274 | §5 | §5 | LANDS |
| 325 | (Identity), homes as relays | §2 Home | LANDS |
| 332 | (Identity), home named by operator | §2 Home | LANDS |

Totals: 18; 15 land, 3 do not.

### C.3 The new frame's own citations (lines 1 to 261)

| line | cites | in fresh | verdict |
| --- | --- | --- | --- |
| 32 | (Identity): keys sign for an identity | §2 | LANDS |
| 35 | rules 1, 5, 27 | rules 1, 5 (binding, via rule 7), 27 | LANDS ×3 |
| 42 | (Identity): the signer's line | rule 35, §2 | LANDS |
| 67 | Identity's `[ scheme, key ]` | §3 `signing-key` (which names `mkey`) | LANDS |
| 82 | (Identity): genesis has no signer | §3, rule 1 | LANDS |
| 83 | binding "as Identity says" | §3, rule 7 | LANDS |
| 111 | schemes and lengths are Identity's | §3 table | LANDS |
| 120 | which acts begin a sequence | rule 35 | LANDS |
| 121 | (Identity): tip kept by a chain act | rule 33 | LANDS |
| 123 | what a chain act records of a tip | §3 `kept-tip` | LANDS |
| 150 | the signer of a genesis "as Identity says" | rule 1 | LANDS |
| 243 | a home is a relay in a role Identity names | §2 Home | LANDS |

Totals: 14; 14 land. Two citations in the same lines are the new frame's own and dangle, the new frame having no numbered rules: line 41, "(rules 7 and 8)", and line 42, "rule 4" (F.1).

## D. The first compare's findings

### D.1 Its A.1 differences (44 entries; rules it found whole are not listed)

| entry | verdict | why |
| --- | --- | --- |
| 1 | RESOLVED | invalid restored; at least one home stated. |
| 3 | RESOLVED | client duty back, authoritative home included; the added cost gone. |
| 4 | RESOLVED | no receipts, the rotation stands in, as the code. |
| 5 | RESOLVED | procedure list, order, default invalid. |
| 7 | STILL OPEN | chain key on a non-rotation is invalid again; a key not set by the binding's chain act is still not valid. |
| 8 | RESOLVED | named not written. |
| 9 | RESOLVED | both halves pointed to the new frame. |
| 10, 11 | RESOLVED | named not written. |
| 12 | RESOLVED | |
| 13 | RESOLVED | inbox cost back. |
| 14 | RESOLVED | client MUST NOT display restored. |
| 15 | RESOLVED | reach, existence, MOR side signs. |
| 17 | RESOLVED | every listed clause back (two smaller phrases still missing, A.1). |
| 19 | RESOLVED | MUST NOT drop, MUST serve the chain back (now widened, A.1). |
| 20 | RESOLVED | |
| 21 | RESOLVED | client SHOULD back beside the verifier MUST. |
| 22 | RESOLVED | SHOULD and sealed MUST back. |
| 23 | RESOLVED | client SHOULD back; the verifier MUST ask is gone. |
| 24 | RESOLVED | device cost back. |
| 25 | RESOLVED | |
| 28 | RESOLVED | unchecked, acts bound, proof not permission, self-hosted. |
| 29 | RESOLVED | all client conformance back ("air-gapped" not). |
| 30 | RESOLVED | reject a second rotation under the same chain key. |
| 32 | RESOLVED | seeds, devices, chain acts backed up. |
| 33 | RESOLVED | endorsement exception back. |
| 34 | RESOLVED | |
| 35 | RESOLVED | |
| 36 | RESOLVED | named. |
| 37 to 39 | RESOLVED | named. |
| 40 | RESOLVED | |
| 42 | RESOLVED | |
| 43 | RESOLVED | owner may drop; the "not valid acts" addition gone. |
| 44 | RESOLVED | |
| 45 | RESOLVED DIFFERENTLY | survival and later-position consequence back, survival narrowed (A.1). |
| 46 | RESOLVED | |
| 47 | RESOLVED | |
| 48 | RESOLVED | |
| 49 | RESOLVED | |
| 50 | RESOLVED | ("for good" was not raised by it; A.1) |
| 51 | RESOLVED | SHOULD back. |
| 52 | RESOLVED | client SHOULD and his cost back; one-operator restriction gone. |
| 53 | RESOLVED | |
| 55 | RESOLVED | |
| 56 | RESOLVED | |

### D.2 Its A.2 items (26)

| item | verdict | why |
| --- | --- | --- |
| Owner and cost | RESOLVED DIFFERENTLY | middle restored; wording changed (A.2). |
| Chain key, post-quantum | STILL OPEN | not said. |
| Sequence | RESOLVED | |
| Everyday act | RESOLVED | |
| Binding | RESOLVED DIFFERENTLY | said in "Everyday act" and the frame, not a §2 term. |
| Kept ancestry | RESOLVED | |
| Disowned | RESOLVED | |
| Home | RESOLVED | |
| Operator | RESOLVED | |
| Self-hosted | RESOLVED | rule 4 agrees with current; a new narrowing (A.2). |
| Home receipt | RESOLVED | |
| Log summary | RESOLVED | |
| Auditor | RESOLVED | |
| Audit | RESOLVED | |
| Cosigned | RESOLVED | |
| Counts | RESOLVED | |
| Route | RESOLVED | |
| Declaration | RESOLVED | |
| End | RESOLVED | |
| Homeless rotation (escape) | RESOLVED | |
| Gone | RESOLVED | |
| Objection | RESOLVED | |
| Escape endorsement | RESOLVED | |
| Final | RESOLVED | |
| Proven dishonest | RESOLVED DIFFERENTLY | as rule 45. |
| The answers | RESOLVED | |

### D.3 Its A.3 missing items (18)

All RESOLVED: "Which value counts", routes; home receipt check 4; check 5; resolving an operator; which rotation counts, step 5; what stops a chain; evidence counts only while kept; the end's included commentary; conflicting receipts step 2; step 3; homeless step 4; objection and absence check 1; finality; re-homed without audit; log summaries and audits 1 to 3; inclusion proofs travel; the proofs' formats; §5 key Modules. Its A.3 "in part" items (checks on every act, everyday check 2, names, which rotation counts step 2, the fork, the end, escape with both keys, the endorsement, §5 tasks, §6 shorter proof) are resolved too.

### D.4 Its B items (30 differences)

| item | verdict | why |
| --- | --- | --- |
| 1 scheme CDDL | RESOLVED | `1 / 2 / 3 / hash`. |
| 2 key length | RESOLVED | invalid. |
| 3 signature length | RESOLVED | invalid. |
| 4 scheme use | RESOLVED | restriction gone (the "used by" column too: B.1). |
| 5 commit recipe | STILL OPEN | `sig.rs` doc comment still names the old tag; chapter now states the scheme match. |
| 6 home | RESOLVED | |
| 8 other side | RESOLVED | `other-side` and the `mor` rule. |
| 10 plain SHA-256 | RESOLVED | |
| 11 chain act fields not read | RESOLVED | |
| 12 rotation `objects` | RESOLVED | not read. |
| 14 departure answer | RESOLVED | invalid. |
| 15, 16, 17 `objects` entries | RESOLVED | current's entries. |
| 19 forks of entries | RESOLVED | |
| 20 cosignature signer | RESOLVED | |
| 21 endorsement binding | RESOLVED | |
| 22 genesis key 0 optional in K | STILL OPEN | code unchanged. |
| 23 genesis key 9 | RESOLVED | |
| 24 genesis key 3 note | RESOLVED | |
| 25 rotation key 2 optional in K | STILL OPEN | code unchanged. |
| 26 rotation key 9 | RESOLVED | N = C; K's `successor` remains (F.2). |
| 28 the end | RESOLVED | N = C; K has none (F.2). |
| 29 log counter | RESOLVED | |
| 30 routes | RESOLVED | |
| 33 log root | RESOLVED | |
| 34 proofs | RESOLVED | |
| 35 absence key 1 | RESOLVED | "seen". |
| 36 types 15, 16 in K | STILL OPEN | code unchanged. |
| 37 unwritten numbers | RESOLVED | |

### D.5 Its E items (30)

| item | verdict | why |
| --- | --- | --- |
| 1 self-hosted receipts | RESOLVED | removed. |
| 2 scheme restriction | RESOLVED | removed. |
| 3 genesis key 9 | RESOLVED | removed. |
| 4 key 9 transfer field | RESOLVED | the end a declaration. |
| 5 succession and recovery | RESOLVED | stays; ledger supports. |
| 6 Transfer | RESOLVED DIFFERENTLY | now "End", "transfer" its pointer form. |
| 7 rule 3 statement and cost | RESOLVED DIFFERENTLY | cost gone, verifier statement stays. |
| 8 rule 4 cost | RESOLVED | removed. |
| 9 rule 5 home's word | RESOLVED | stays; new frame §7 supports. |
| 10 rule 12 non-public | RESOLVED | rule 17's invalid. |
| 11 rule 14 not shown | STILL OPEN | stays, no decision. |
| 12 rule 15 never undone | STILL OPEN | stays, no decision. |
| 13 rule 19 relay not serving | STILL OPEN | stays, and the MUST is widened. |
| 14 rule 23 verifier MUST ask | RESOLVED | removed. |
| 15 rules 24, 25 services | RESOLVED | statement kept (ledger 26 November); service sentence gone. |
| 16 rule 28 not shown | RESOLVED | unchecked. |
| 17 rule 31 binding reading | RESOLVED | removed. |
| 18 rule 32 MUSTs, cost | RESOLVED | stays; ledger supports. |
| 19 rule 34 as shown | RESOLVED | stays; new frame §5 supports. |
| 20 rule 35 continuation | RESOLVED | stays; new frame §3 consistent. |
| 21 rule 43 additions | RESOLVED DIFFERENTLY | not-valid clause gone; "not dishonest" now included commentary. |
| 22 rule 45 above the core | RESOLVED | consequence restored. |
| 23 rule 50 no receipt counts | RESOLVED | removed. |
| 24 rule 51 cost | RESOLVED DIFFERENTLY | cost gone; "reads nothing from silence" stays. |
| 25 rule 52 restriction | RESOLVED | removed. |
| 26 rule 55 finality | RESOLVED | current's. |
| 27 rule 56 same answers | RESOLVED | removed. |
| 28 §5 tasks | RESOLVED DIFFERENTLY | current's content back; additions stay. |
| 29 §6 parameters | RESOLVED | one left, as current. |
| 30 escape, auditor definitions | RESOLVED | |

## E. In the fresh chapter and not in the current one

| # | where | addition | code | ledger |
| --- | --- | --- | --- | --- |
| 1 | §2 "Succession and recovery" | no succession; the only recovery is the escape with both keys | disagrees (keeps `successor`) | supports ("'Disputed' joins the answers; succession retires…", 11 December) |
| 2 | §2 End; rule 31 | an end with a pointer is named the **transfer** | silent | supports ("The transfer is an end, one way", 11 December; the name is the lead's, to check) |
| 3 | §2 Route | everything in a route is a hint | silent | none found |
| 4 | §2 Self-hosted | self-hosted identity only where it is the only home | disagrees (treats the own home alike wherever it decides) | none found |
| 5 | §3 chain key commitment | a verifier computes it from the signature's scheme and key; a scheme other than the committed one does not match | agrees | none found |
| 6 | rule 3 | one operator's or the authoritative home's receipt alone makes a rotation count, checked against no other home | agrees | none found |
| 7 | rule 5 | MUST compute tip, key and counting itself; MUST NOT take a home's or relay's word | agrees | none; new frame §7 supports |
| 8 | rule 7 | signing with key 0 or key 2 of a chain act is what binding means; key mismatch not valid | disagrees on the answer (invalid) | none found |
| 9 | rule 12 | chain acts, receipts and routes acts are public, cited to the new frame §3 | agrees (rule 17's general statement) | none new |
| 10 | rule 14 | a confirmation without its claim shows nothing; answer **not shown**, naming what is missing | silent (`NotLinked`) | none found |
| 11 | rule 15 | a termination is never undone; a new link is a new claim | agrees | none found |
| 12 | rule 16 | a link is not a key, power or signature of either side for the other | agrees | none found (restates "no authority") |
| 13 | rule 18 | no verifier sees what a home stored; "rule 45 is what a wrong receipt costs its operator" | silent | none found |
| 14 | rule 19 | MUST serve the acts lodged with it to whoever asks; a relay that does not serve is not acting as home; nothing back means unchecked | silent | none found; new frame §5 supports unchecked, §7 says no rule requires a relay to answer |
| 15 | rule 21 | a verifier MUST count a home as holding a chain act only on a receipt | agrees | none; new frame §7 supports |
| 16 | rule 24 | conditions stated in the relay program's statement; a refusal is no answer of the core and makes no act not valid | silent | supports in part ("A key change that waits is a home's service", 26 November) |
| 17 | rule 26 | a verifier reads no reason into a rotation | agrees | none needed |
| 18 | rule 29 | two rotations under one chain key, or naming one chain act at key 0, are competing | agrees | none found |
| 19 | rule 32 | client MUST hold the signing key, MUST NOT hold the chain key; the Module signs only rotations; MUST give means to back up each apart; **stated cost**: losing both leaves no act; robbed of both bears the loss | silent | supports the MUSTs (11 December, the lead's, to check) and the cost ("Three traps on the way out are stated as costs", 12 December); none for "means to back up" |
| 20 | rule 33 | a kept act must fit its place when the sequence is rebuilt | agrees | none; new frame §3 Sequences |
| 21 | rule 34 | an act bound to the latest chain act is valid as shown; nothing another identity does keeps a left-out act valid; what rests on it is the resting layer's | agrees in substance (no "as shown" qualifier in K) | supports the last two ("Disowning stays in Identity; relying moves to Agreements", 11 December) |
| 22 | rule 35 | a sequence begun after a rotation is not judged by it; how a sequence continues across a rotation | silent (not found) | none; new frame §3 consistent |
| 23 | rule 40 | the answer fork, naming both | agrees in substance (`Contested`/`Pending`) | none needed |
| 24 | rule 43 | **included commentary**: an outvoted home is not thereby dishonest | agrees | none found |
| 25 | rule 44 | a verifier MUST show both receipts | agrees | none found |
| 26 | rule 45 | a verifier MUST name operator and position | agrees | none found |
| 27 | rule 46 | never counted under the old homes' receipts | agrees | none needed |
| 28 | rule 51 | stopping without closure leaves the identities to rule 55; nothing is read from silence but that the home did not answer | agrees | none found |
| 29 | rule 53 | no home, no auditor and no rule of this part stops it | agrees | none needed |
| 30 | §5 task 1 | with no cMIP adopted the question is not asked and nothing rests on the claim | silent | none; new frame §6 consistent |
| 31 | §5 task 2 | the socket is required so never empty; no cMIP held, unchecked; a name is never a key | silent | none; new frame §6 consistent |
| 32 | §5 task 3 | no cMIP for the protocol, unchecked; a MOR other side's proof is the confirmation, task 3 not asked | agrees (MOR links read by confirmation) | none found |
| 33 | §3 `home-rule` | the index is counted from 0 | agrees | none needed |

## F. For the writer

### F.1 Needs no choice

1. Rule 31, "The end": "under this part's own name (type 1)" carries a stray parenthetical; the type 1 is the rotation's.
2. §2 Owner's stated cost: restore the words he read ("is the owner:", "the one robbed"); the ledger (14 December, the lead's line) says the stated costs he read stay. Rule 52's cost: restore its comma and full stop as read.
3. Headings: rules 53, 54 and 55 (escape, the old homes' win, finality) stand under "### The audit"; rules 12 to 17 (routes, links) under "### The everyday checks", while the everyday checks are rule 7.
4. Rule 5's list: "which value counts (rules 12, 14, 15 and 31)" should name the paragraph after rule 17; rule 12 carries no value rule.
5. Rule 12 cites "the frame, §3" for Identity acts being public; the new frame does not say it; rule 17 does.
6. Rule 18: restore "MUST NOT store an invalid one" (current, no decision against).
7. Rule 50: restore that closure ends the operator's role for good (current and code agree).
8. Rule 17: restore that a private link's key goes only to whoever should see it, and that its standing from one verifier's fetch is never needed for anything binding.
9. Type 6 to 8 text: restore "either side may start" (an account elsewhere signs the claim's act id first; the MOR identity then publishes the claim with it as proof).
10. Rule 29: "air-gapped" for the chain-key Module.
11. Rule 51: "leaves its identities to rule 55" omits the audited case (absence statements, homeless step 4).
12. Type 9 proofs: the verifier holds both acts; the consistency path is RFC 9162 §2.1.4.1.
13. "abandoned" is bold in current and nowhere bold in fresh.
14. The other chapters' rewrites: §4.2 → rule 7 and "The checks on every act"; §4.3 → rule 12, type 3, "Which value counts"; §4.4 → §2 Home, rule 12, new frame §7 and §9; §4.6 → rules 33 to 35; §4.7 → rule 31, "The end"; "Genesis (type 0)" → rule 1 or §3 "The outside and the inside"; "Rotation (type 1)", "Routes (type 3)" → "Type 1, Rotation", "Type 3, Routes"; "Which value counts", 2 → the paragraph's routes sentence (no item numbers). Envelopes line 1102's bare "(§4.3)" names Envelopes' own section.
15. The new frame: line 41 "(rules 7 and 8)" and line 42 "rule 4" are leftovers of the current frame's numbered rules.
16. Code comment: `sig.rs` line 117 writes the tag `MOR/chain_key`; the value is `MOR/safety`.

### F.2 Needs a choice

1. **Rule 45, when a conflict survives.** Current and code: a counting rotation of the operator keeping both receipts, or both under cosigned summaries. Fresh: only the first, with cosigned summaries an added condition under audit.
2. **Rule 7, a key its binding did not set.** Current and code: invalid. Fresh: not valid. No entry.
3. **The code against the ledger.** The ledger removes the collective (10 December), the chain signature and the witness act, and succession (11 December); both chapters follow it. The code keeps genesis key 0 and rotation key 2 optional, rotation key 9 `successor`, types 15 and 16, a `Disputed` status for Identity acts, and reads no end declaration.
4. **The chain key's scheme.** Current: a chain key is post-quantum, schemes 2 and 3 marked for chain keys and 1 for signing keys (no check states it). Fresh: owner's choice for any key. Code: no check. Ledger: the post-quantum door entries (3 and 6 December) concern signing keys only.
5. **Rule 19, what a home MUST serve.** Current: the chain (MUST), routes, names and public links (SHOULD, rule 22). Fresh rule 19: every act lodged with it, while fresh rule 22 keeps the SHOULD; the new frame §7 says no rule requires a relay to answer.
6. **Rule 14's answer.** Current: a lone claim is "not a link", no answer word. Fresh: not shown. The new frame's "not shown" is for a verifier that lacks nothing.
7. **Self-hosted identity.** Current: its own home. Fresh: its only home. Code: alike wherever the own home decides.
8. **`objects` with more or no entries** (objection, absence, endorsement). Current: outside its format. Fresh and code: invalid. The new frame gives format failures "not an act of that layer"; the code answers every format failure invalid.
9. **Rule 18's sentence** that rule 45 is what a wrong receipt costs: rule 45 is about two conflicting receipts, not a receipt for an invalid act. Keep, correct or drop.

## G. Tallies

- **Rules 1 to 56** (49 written, 7 unwritten): found whole 42 (41 written, and 8 named not written in both); found in part 4 (17, 18, 29, 50); found with a difference 3 (7, 19, 45); found in the frame 1 (9); dropped with a decision 6 (10, 11, 36, 37, 38, 39); missing 0.
- **Definitions** (42 units): whole 35; in part 0; with a difference 4 (Owner's cost, Chain key, Self-hosted, Proven dishonest); in the frame 3 (Sequence, Binding, Not an Identity act); dropped 0; missing 0.
- **Other units** (73: §1, §3's conventions and formats, procedures, steps, sections, stated costs, commentary, §5, §6): whole 58; in part 2 (link text, proofs); with a difference 2 (schemes table, `objects` count answer); in the frame 11; dropped 0; missing 0.
- **Format differences** (B): 17.
- **Citations**: other chapters 73, landing 59, not 14; the current frame 18, landing 15, not 3; the new frame 14, landing 14, not 0 (and two of its own leftovers).
- **The first compare's findings** (148: A.1 44, A.2 26, A.3 18, B 30, E 30): resolved 130; still open 9 (A.1 rule 7; A.2 chain key; B 5, 22, 25, 36; E 11, 12, 13); resolved differently 9 (A.1 rule 45; A.2 Owner, Binding, Proven dishonest; E 6, 7, 21, 24, 28).

*Nothing in this file is a decision.*
