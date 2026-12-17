# Ground for Identity's rewrite (the lead's, 17 December, night)

*The lead's. His decisions are in `docs/decisions.md`, quoted there; nothing here is his unless quoted. The method is his of 19:46 ("Sounds sound"), the frame first and then Identity; the frame's rewrite is merged into `docs/mir/next/` (pull request 691, sha256 a0895a21…). Same shape as the frame's ground note, `2026-12-17-ground-for-the-frame-rewrite.md`.*

## What the session is given, and nothing else

1. **The new frame**, `docs/mir/next/MIR.md`, read whole. Identity is written in its words and under its answers; nothing the frame says is said again.
2. **The ledger's decisions that touch Identity**, each read whole (below, by heading), and any other entry of `docs/decisions.md` whose heading or text names Identity, a signing key or chain key, a genesis, a rotation, a home, a route, a name, a link, succession, recovery, the escape, the transfer, disowning, or the keeper's record. His words are his; the lead's readings are the lead's. The session writes rules; it quotes nothing of his into the MIR.
3. **The byte formats, from the code on main**: `core/src/identity.rs` (every act type of Identity, its fields and keys; the checks as the code runs them), with `core/src/sig.rs`, `core/src/hash.rs` (the tag `MOR/safety`) and `core/src/act.rs` for what the frame already gave. Read for the shape, the keys, the names and the order of checks; doc comments that cite draft 16 are not a source of rules. No byte moves.
4. **Identity's data, as data**: `docs/mir/next/identity-data.md`: rule numbers with their titles, the numbers not written, the act types with their numbers, the three founding schemes, the three tasks, no header lines. Rule numbers are kept because the other chapters and the vectors cite them; the session writes each rule fresh under its number, and names a number whose rule is not written.
5. **"For the chapters", Identity's items**, from the frame's report `docs/mir/next/report.md`: the kept tip of a sequence; the signer of a genesis; which acts begin a sequence and how it meets the identity chain; a home as a relay in a role; the form of a key for `mkey`; tasks 1 and 3 as asked of a claim and of a link claim's proof; Identity's half of "a relay's identifier is its operator's identity".
6. **The warnings**, quoted at the head of the prompt, as always; Identity does not carry them.

Not given: the current Identity chapter (`docs/mir/MIR.md` lines 336 to 945); the other chapters; `spec/MIR-identity-draft-16.md` and every draft in `spec/`; the companion; the sweep lists; the lead's notes but this one and the frame's.

## The ledger, by heading, each read whole

*His rule for the chapter:* "Ready to truly write" (the bare minimum). "Delegation's two homes; don't mess with identity" is read as he said on 17 December, 21:32: a choice made in that exchange, where one of two layers had to adapt and it was the one that is not Identity; it is not a standing rule over this rewrite. What an Identity rule decides changes only where a decision in the ledger changes it; where the bare minimum would change what a rule decides with no such decision, the session stops and names it.

*The stint of 10 to 14 December, Identity's part:* "The chain signature leaves Identity; the vault stands"; "Why two keys; a client is published; what a thief signed and another relied on"; "Specs, included commentary, additional commentary"; "Disowning stays in Identity; relying moves to Agreements"; ""Disputed" joins the answers; succession retires from Identity; leaving for another protocol is a transfer"; "The transfer is an end, one way; the pointer while alive is a link"; "Six layers; the collective is gone from Identity"; "Three traps on the way out are stated as costs, not fixed by rules"; "His reading of the nineteen sentences; the MIR is to be dry specs" (its Identity sentences, and the three kinds of sentence); "The payer is a MOR identity tied to the payment" (the pointer the invoice names, read from Identity).

*What Identity gives the layers above:* "Only agreements are acted for; one field, `for`" and "No one acts in a person's name" (an act of Identity never carries `for`); "Signing an agreement relies on its words"; "Knots are knots: one reading, "shown after""; "A key change that waits is a home's service"; "Rely when a relay dies: a proof, not one for the bytes"; "The keeper's ordered record is a service, not the core" (the keeper's record leaves rule 34).

*Keys, schemes, the door:* "The post-quantum door: specified, not crossed yet" and "The post-quantum door: not specified yet; the MOR2 case study is where it is looked at" (the later entry wins: no post-quantum scheme specified; the founding schemes as the data gives them); "Identity and Text need no text link"; "The header's lines, one by one" (Identity's acts carry no lines).

*Homes, routes, the first hop:* "Not a town square: the first hop is not the core's"; "A shared language for transport, defined by the relays"; "A keeper is a relay: lodge, relay, fetch".

*Earlier stints, where the ledger still carries the rule and nothing later changed it:* the entries on rotation (what a rotation keeps and leaves out, rules 33 and 34), the homeless rotation and the escape, competing rotations, succession and recovery as delegation's first home, finality and the audit, names, links and the witness act; each found by the search in item 2 above and read whole. Where two entries disagree, the later one stands and the session says so.

## What Identity holds, by section, as a list of topics only

1 Purpose. 2 Definitions (identity, its two keys, the chain, a home, a route, a name, a link, succession, recovery, a rotation, disowning). 3 The data each act carries: the encoding conventions that are Identity's own (its tag; the schemes table), then each type's format, field by field, in the order of the types. 4 The validity rules, by number, in the order of the numbers: the genesis; the checks on every act; the everyday checks; rotations, what they keep and leave out; homes and receipts; routes, names, links; succession, recovery, the escape; finality and the audit; the transfer. 5 The three tasks, each with its question, what it accepts and what it produces. 6 Open technical parameters (the shorter proof of ancestry stays open, marked as it is in the current text's §6: that mark is a decision of 14 December and is carried as data).

## The checks, after the draft

- The compare, by a fresh Opus 5.5 subagent given the current Identity chapter (`docs/mir/MIR.md` lines 336 to 945) and the new one: every rule of the current chapter, by number, found in the new one or listed as dropped with the decision that lets it go; every type's format compared field by field against the code; every citation the other chapters make to Identity (the current `docs/mir/MIR.md`, "Identity, rule n") still landing on the rule it names. Then the restore pass, by the frame's principle: a rule missing with no decision found goes back in, written fresh; then a second compare.
- One stranger, a fresh Opus 5.5, the new frame and the new Identity alone: (1) what an identity is and what its two keys do, in five sentences; (2) a rotation that leaves an act out, and what a verifier answers of that act; (3) a successor named and a recovery, who may act and what is judged; (4) two competing rotations; (5) the five sentences it understood least.
- The hash last, plain sha256 of `docs/mir/next/MIR.md`, Identity appended after the frame.

## Guards

No byte moves; no rule number reused; nothing of the frame said again; nothing of another chapter written into Identity; no word of his paraphrased into the MIR; no "clock", no "time", no "MICS", no "MIP", no "collective", no "grant key", no "keeper's record" as a rule; no line ends in a space; nothing forbidden (keys, addresses, names). Where the bare minimum would change what an Identity rule decides and no decision in the ledger does, the session does not change it: it stops and names it.
