# The MIR, Identity's part: report of session I3

*The scribe's, 11 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 2cf23c33 (T1's last commit). T1's report is in this file's history at 2cf23c33, I2's at e92c7ab7, I1's at 1895b654. One pass on Opus 5.5, Identity's third, writing three of his decisions of 11 December and the MOR lead's answers to I2 (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, "I2's five … and what Identity's third pass (I3) places", every line the lead's, to check, but where it quotes him). Text's part is not touched; the frame only at §1 (the mark), §5 and §8.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

## In plain words

Three of his decisions reach Identity's part, and this pass writes them. **Reliance leaves Identity.** An act its signer's rotation left out or disowned is now simply not valid, naming rule 34 and the rotation; whether another party's reliance makes it **disputed** is Agreements' question, and "disputed" joins the frame's closed list of answers, said by Agreements alone. With reliance goes the **witness act** (type 15, rules 10 and 11), whose purpose was reliance. **Succession retires**: an identity does not become someone else's. What stays is one declaration, the **transfer** (the lead's name, to check): by the chain key, in the declarations slot, it says that this identity continues on another protocol, as an identifier there; the latest stands, a null ends it, it is confirmed as that protocol's link cMIP says, and it ends nothing and gives no authority. And the sentence on the two keys is marked **included commentary**, the frame saying once what the mark means, in his words: "Commentary aimed at ensuring the core is used properly." With them, I2's five as the lead answered them: rule 32 tightened (the chain key has no place in a client), the head's "to check" sentence dropped. Nothing was stopped at. The part is 636 lines and 12,911 words, against 659 and 13,751.

## What I3 changed

One row per item of the prompt; the companion's 5.11 gives each with its decision and source. Sizes by `wc -l` and `wc -w`: `MIR.md` 933 lines, 21,760 words → 913, 21,001; Identity's part 659, 13,751 → 636, 12,911; the frame 164, 5,513 → 167, 5,594 (to the line `## Identity`); Text's part unchanged; the companion 592, 19,544 → 632, 21,726.

| Item | Written, listed or stopped | Where |
| --- | --- | --- |
| a1, rule 32 tightened | written | rule 32: "A client keeps the signing key, and a separate key Module the chain key, which has no place in a client. They SHOULD come from separate seeds, on separate devices where possible, and both seeds SHOULD be backed up." |
| a2, "unless relied on" out | written | as c |
| a3, the stranger's five stay | written (nothing to change) | |
| a4, the head's "to check" sentence | written | dropped; "third draft", "I1, I2 and I3"; "save where his decisions of 11 December change it (the companion, 5.11)" |
| a5, "taken" stays | written (nothing to change) | |
| b, included commentary | written | the frame's §1, one paragraph; §2's chain key; the frame's §8 |
| c, rule 34 without reliance | written | rule 34; §2's "Not valid"; §2's "Valid by reliance" out; rule 36 out; everyday check 2; "Which value counts"; home receipt checks 5 and 6; the evidence paragraph (kept); "Every verifier gives the same answer"; objection check 1; log summaries 3 |
| d, the witness act out | written | type 15, its format and section; rules 10, 11; §2; §4.3's title; the everyday checks' range; the link confirmation's succession paragraph; §1's "for acknowledgements"; the other lines that named it, listed below |
| e, succession out, the transfer | written | rules 37 to 39 and the confirmation out; §4.7 "Transfer"; §2's **Transfer**; the rotation's field 9; the objects table's row; "Which value counts" 2; `successor` → `protocol-id`; task 2's citation |
| f, the slot's sentence widened | written | §2's **Declaration**, rule 31, the genesis format's comment |
| g, the frame's §5 | written | "**Disputed**" added; the last bullet corrected for "disputed" only |
| h, items 7 and 8 | listed | "For Agreements' part", "For Development's part" below |

Written 12, listed 2 (7 and 8, with the `acks` line for Envelopes), stopped 0.

**The other lines that named the witness act** (item d), with whether anything is left to say: home receipt check 6 (a home receipt "another identity acknowledged"): nothing left, since a home receipt its operator's rotation left out is not valid by check 5, and check 6 existed only for the acknowledged one: out. §1's "It reads Envelopes … for acknowledgements": nothing left: out. The envelope's `acks` (§3, "The envelope", twice: among the inside's fields, and not read on an identity-chain act): Envelopes' shape, which Identity describes and does not define; nothing of Identity reads it now; left for Envelopes' part (below).

## What left, and on which line of his

Counted as whole words, case ignored: draft 16 / the part at 2cf23c33 / now.

- **Reliance** (rule 34's acknowledgement clause, "valid by reliance", rule 36 and what existed only for them): "relied" 14 / 6 / 0, "reliance" 4 / 8 / 0, "acknowledg…" 28 / 17 / 0, "disputed" 18 / 1 / 0. His: "But, we cannot do without the disown and rely. So, maybe narrowing where rely can be used is the answer."; "Agreed. It”s the only layer that needs it."; "So, the dispute is the agreement and all that follows" (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December).
- **The witness act** (type 15, rules 10 and 11): "witness" 22 / 15 / 0. His "Feels right, yes" to the split that takes it out (the ledger, ""Disputed" joins the answers; succession retires from Identity; leaving for another protocol is a transfer", 11 December).
- **Succession** (rules 37 to 39, the confirmation, field 9, the word): "succession" 40 / 24 / 0, "successor" 21 / 12 / 0. His: "I think the way we had it was wrong… an entire identity should not become someone else’s." and "To me exit from MOR1 into MOR2 is not succession, it’s identity (and more) transfer to a new protocol" (the same entry).

## Rules that read a removed rule

In Identity's part, each located, and what it reads now:

- **Everyday check 2** read rule 34's reliance for an act bound to an abandoned rotation: now "judged as rule 34 judges an act outside a rotation's kept ancestry: not valid".
- **"A fork of the identity chain"** (§4.5) reads everyday check 2 "as rule 34 does": unchanged words; it now reads not valid, naming rule 34.
- **"Which value counts"** read rule 34's reliance and §4.7's succession: its first sentence and its item 2 out; the transfer is a declaration, chosen by its item 1; items renumbered 2 to 4.
- **Task 2** cited "Which value counts", 4: now 3.
- **Home receipt check 5** named its counted home receipt "valid by reliance (rule 34)": now "stays **valid**, every answer naming this check"; what it decides (the receipt keeps counting, valid) is unchanged.
- **Home receipt check 6** read rule 34's acknowledgement: out (above).
- **"Evidence counts only while its signer's chain keeps it"** read reliance in its list and its last sentence: both out; the paragraph stays, for the evidence Identity's own rules read.
- **Objection check 1** and **log summaries 3** read "acknowledged or not": the phrase out.
- **"Every verifier gives the same answer"** listed acknowledgements among what verifiers hold: out.
- **The link confirmation** (type 7) confirmed a succession, and the objects table had its row: both out; type 7 confirms claims only.
- **The link claim's field 0** read the shape `successor`: now `protocol-id`, the same shape.
- **Rule 31** and **§2's Declaration**: the kinds now "the layers' parts and cMIPs' specifications" define; the transfer is a kind Identity defines.

In the other texts, listed for their parts, not written: Agreements' draft 26 §2 (the witness act, rule 10; rule 34's "kept because another relied on them"), §3.6 ("It is not Identity's "disputed" (Identity, rule 34)"); its 5.2.5 reads rule 34's disowning only, and still holds. Development's draft 12, its rule on a bake its creator's rotation disowned ("a bake relied on stays shown as disputed (Identity rule 34)") and its scenario; its rule 27 (succession). Envelopes' draft 12, its rule on which acts carry `acks` and its scenario of a witness act keeping a post disputed. Text's part, rule 14 and §2's "Invalid" (a Text act carrying `acks`). Money's draft 15 reads none.

## Stated costs and the mark

For the closing pass, listed, not changed. The scribe's reading of which sentences state a cost or a limit no verifier checks; marked or not:

- **The frame**: §3's "Such a rule holds only in a client that is not taken; the bytes cannot tell." (not marked); §7's "No verifier can check this: what a client showed a person leaves no act. The check protects the reader … sees nothing." (not marked); §8's warning (marked).
- **Identity's part**: §2's two-keys sentence (marked); rule 3, a single home's security (not marked); rule 13, the inbox window after a theft (not marked); rule 17's second bullet, a link never decides anything binding (not marked); rule 20's "No verifier can check … completeness and freshness are the market's" (not marked); rule 24's "can mean losing the identity" (not marked); rule 29's "'Each allowed once' no verifier can check" and "A refusal by the homes that count stays unprovable from bytes" (not marked); rule 51's "An operator who has lost the chain key cannot close gracefully" (not marked); "Inclusion proofs travel"'s "left to the homes and the market" (not marked).
- **Text's part**: rule 1's "For a private act, only those who hold its key can check this" (not marked); rule 5's "These are client warnings, not validity rules" (not marked); rule 6's "No verifier can check it" (not marked); §5's "no verifier can" (not marked).

## For him to read

**The two-keys sentence**, as it now stands after **Chain key** in §2:

> *Included commentary.* Two keys, so that they can be kept separately, for safety: the chain key is single use, and has no place in a client.

From his two lines ("When we introduce the two keys, we need to make it clear that we came up with two keys SO they could be kept SEPARATELY for safety reasons." and "The chain key signature is single use, storing it in a client makes no sense."), made shorter as he asked ("I think we can make it a bit more elegant"); "has no place in a client" is the lead's wording of his last clause.

**"Transfer"**, the lead's name for the declaration (to check), from his "it’s identity (and more) transfer to a new protocol".

**The words that are not his** (the companion, 5.7, brought current): **transfer**, as the declaration's name (the lead's); "has no place in a client" (the lead's); `protocol-id` (the scribe's, a format's name for draft 16's `successor` shape); and, carried: **home receipt**, **version** (the routes counter), **taken** (of a client). "Valid by reliance" is gone.

## For Agreements' part

Item 7 of the answers to I2, whole, listed and not written:

1. A rule beside 5.12.6: an act made within an agreement that Identity answers not valid under rule 34, and on which another party's act rests (as 5.12.6 says an act rests on another), is **disputed**; every answer names the disowned act, the rotation and the act that rests on it.
2. The dispute is the agreement's, and all that follows it.
3. How it is settled is the cMIP's, said as included commentary under the warning at the part's head.
4. Draft 26's lines that cite the witness act and "relied on" in Identity change: its §2 ("The witness act (rule 10) …"; "those kept because another relied on them (rule 34)") and §3.6 ("It is not Identity's "disputed"").
5. Rule 11's second paragraph, that a client keeps a copy of what it acknowledged, left with the witness act; whether a party keeps what it relied on is the part's question, if any.

Money needs nothing.

## For Development's part

Item 8: its rule 27's "Migration of identities, agreements and history to a successor is by succession and cloning" is rewritten on the transfer and on two acts. Also listed: draft 12's rule on a disowned bake, which reads rule 34's reliance ("a bake relied on stays shown as disputed"), and its scenario.

## For Envelopes' part

The `acks` line: Identity no longer reads `acks`; the witness act is gone, and neither draft 26 at 3d887056 nor Money 15 at 6fda2ee4 carries `acks`. What remains: Identity's §3, "The envelope", names `acks` twice in Envelopes' shape; Text's rule 14 and §2 answer a Text act carrying `acks` invalid; Envelopes' draft 12's rule on which acts carry `acks`. Whether `acks` stays is Envelopes' pass, as its ground says; those three lines follow it.

## Flaws found

None stopped the session; each is listed, nothing written.

1. **How a transfer is confirmed** (the stranger's second answer). The transfer is "confirmed as that protocol's link cMIP says (task 3)", but task 3 accepts a link claim and its proof, not a transfer. Draft 16 had the same gap for a succession to another protocol. Question 2.
2. **A transfer naming protocol "mor".** The shape `protocol-id` admits it; the part says "another protocol" and gives no answer for it. Reported, not written, as the answers ask. Set apart, for him.
3. **The frame's head says "Rules only"**, while the MIR now holds included commentary, marked. The head is not among the places this pass touches. Question 4.
4. **Rule 32's force.** "A client keeps the signing key, and a separate key Module the chain key" carries no MUST or SHOULD; the rest of the rule is SHOULD. Question 1.
5. **Old §4.7's client lines**, not carried by the answer: a declared succession shown as declared until confirmed, followed only confirmed, and the owner told when the successor had not confirmed. Question 3.

## For the codemeister

No byte changed: no code, vector or key was touched; the hashes below are of a document.

1. **Type 15 retired**: the witness act is not defined; the number is never reused. The everyday checks run on types 2 to 14. Where `core/` or a vector encodes a witness act, or reads `acks` for Identity, list it and change nothing until the part is read.
2. **The transfer's kind**: a declaration `[ IDENTITY, 0, protocol-id / null ]`, kind 0 under Identity's own specification (the scribe's number, the first kind Identity defines). The rotation's field 9 (`successor`) is not written and never reused: a rotation carrying key 9 is now outside its format. The shape is named `protocol-id` (draft 16's `successor`), the link claim's field 0 unchanged in bytes.
3. **Rule 32**: a client keeps the signing key, a separate key Module the chain key; client conformance, no verifier check.
4. Rule 34 no longer reads acknowledgements: an act left out or disowned is not valid, whatever else is held; home receipt check 6 is gone.

## For the header

Nothing changes: Identity's acts carry no header line. **Disputed** is a verifier's answer, never a line (the frame, §7, "Whether an act is valid or not valid … is never a line").

## For the Dubsar Suite

1. **The inheritance cMIP**: inheritance among people is an agreement under an inheritance cMIP (his: "It feels like most of this should be doable with agreements with a “inheritance” cMIP."); what can become someone else's (what others owe a person, a place in an agreement as its Terms allow) passes through Money and Agreements; nothing of Identity.
2. **The MOR2 case study**: leaving MOR 1 for MOR 2 is a transfer (his: "To me exit from MOR1 into MOR2 is not succession, it’s identity (and more) transfer to a new protocol"): one declaration by the chain key, confirmed by MOR 2's link cMIP; the "(and more)" of his line is for the study.
3. **DubLaw I1**: changed by I3: a relied-on act a rotation disowned is no longer valid in Identity; within an agreement, Agreements' part will say when it is disputed.

## What needs a choice

For the MOR lead, one batch, each with the scribe's lean and the principle line it rests on.

1. **Rule 32's force.** "A client keeps the signing key, and a separate key Module the chain key" states what each holds, with no MUST or SHOULD. Lean: leave it a statement under the client-conformance mark, as written. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **How a transfer is confirmed.** Task 3 accepts a link claim. Lean: the transfer is confirmed through a link claim to the same identifier, which task 3 already checks, and the part says so at the closing pass; no new task. Principle: "It”s often my reply “use the core differently then."
3. **Old §4.7's client lines** (shown as declared until confirmed; followed only confirmed; the owner told). Lean: not carried; when a client follows a transfer is its own or a cMIP's. Principle: "Are you creating rules for exceptions that are covered by logic?"
4. **The frame's head, "Rules only".** Lean: brought to "rules and included commentary" at the closing pass, the head being the scribe's. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
5. **Home receipt check 5's wording**, "stays **valid**, every answer naming this check", for the old "valid by reliance (rule 34)". Lean: keep; it decides what it decided. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
6. **The transfer's kind number**, 0. Lean: keep. Principle: "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"
7. **The stated costs and the mark** (the list above): whether each carries it is for the closing pass. Lean: mark those that pass the lead's test (a builder who follows every rule and has not read it is in danger). Principle: "Yes, it is the purpose I think. It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”"

**Only Nobody, allegedly, can answer**, set apart, no lean:

- Does the two-keys sentence above say what you meant, now that it is shorter?
- Is "transfer" the name you want for the declaration?
- May the same declaration name another MOR identity, or only an identifier on another protocol?

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/` as pushed, as I2 ran it: 108 tests, all pass.

- every item written found in `MIR.md` once (a1, a4, b ×3, c ×3, d ×2, e ×4, f ×2, g ×2), and items 7 and 8 and the `acks` line listed in this report; nothing stopped;
- "witness act", "witness", "successor", "succession", "reliance", "relied on", "relied", "acknowledged", "acknowledg…", "disputed", "valid by reliance" 0 in Identity's part; `acks` 2, both Envelopes' shape (above);
- "**Disputed**" in the frame's §5, and "disputed" nowhere in Identity's part;
- I1's forbidden words, whole words, case ignored, 0 in the part: "collective", "grant key", "scoped key", "keeper's record", "keeper", "stake", "clock", "time", "MICS", "grant", "scoped", "void", "contested"; and as I1 left them: "version" 12, "pending" 1, "unknown" 2;
- every answer word of the part's §2 in the frame's §5 list (invalid, not valid, unchecked, fork, as shown), save "not an Identity act", the frame's one wording;
- no line of the part cites rule 10, 11, 36 or 37 to 39, home receipt check 6, or "Which value counts" 4 or 5, but the lines that say they are not written; §4.7 is cited by §2's **Transfer** only;
- every quotation of him in the frame, the part, the companion's 5.11 and this report that is his, word for word in the ledger, typos and capitals kept ("It”s", "SO", "SEPARATELY", "ingrdients");
- nothing forbidden in `MIR.md`, the companion or this report: no onion, IP address, URL, at-sign, bech32 string or secret; no hash literal in `MIR.md` or the companion; no line ends in a space; no tab;
- only `docs/mir/` touched since 2cf23c33; Text's part identical; the frame changed at four places only: §1's mark (one paragraph added), §5 (one bullet added, the last bullet corrected), §8 (the mark).

**The standing check**, as I2 ran it: bold terms in the part 185 → 175. Removed: **Witness act**, **Succession**, **successor**, **Valid by reliance**, **valid by reliance**, and the titles of rules 10, 11, 36, 37, 38, 39, of the old confirmation, of rule 34 and of "Which value counts" (the last two retitled). Added: **Transfer**, **The transfer.**, and the two retitled. In the frame, 109 → 112: **Included commentary.**, **Disputed**, **disputed**. Human words new: "included commentary" (his), "transfer" (his word, the lead's name).

**The stranger**, a fresh Opus 5.5 given the MIR alone, that had seen neither the ledger nor the prompt:

1. An act a rotation disowned: **not valid** under rule 34, the answer naming rule 34 and the rotation; unchecked where the kept lines cannot be rebuilt. A dispute over it, where another relied on it, goes to Agreements: the frame's §5 lists **disputed**, "Agreements' part says when", and a verifier "does not decide disputes". It noted that nothing is said of reliance on a disowned act outside an agreement (by his decision: "Agreed. It”s the only layer that needs it.").
2. Leaving MOR: the transfer, a declaration under `IDENTITY`, kind 0, a `protocol-id`, by the chain key in a genesis or a counting rotation; the latest stands, a null ends it; confirmed as that protocol's link cMIP says; it ends nothing and gives no authority. It found that task 3 is defined for link claims only (flaw 1).
3. "Included commentary": "Commentary aimed at ensuring the core is used properly"; it makes no rule, no verifier reads it; it appears at the frame's §8 and at the chain key.
4. Understood least: the frame's §3 "taken" (I2's 5, stays); the frame's §6 "something the party who benefits cannot produce alone"; the frame's §7 matching's "(then, whose `for` is the act's)" (I2's stranger's five, stay); home receipt check 5's parenthesis (the same); "What stops a chain"'s "two or more homeless rotations there are final" (the same). None is in a line this pass wrote; nothing fixed.

## The hashes

Of `docs/mir/MIR.md` at this pass's last edit of it (5850ed33; no later commit changes it), computed last, by the method I2 ran (a throwaway crate in the scratchpad depending on `core/` by path, which gives I2's `988c5b31…` for I2's text at 9964fac):

- tagged, by `Spec::mir_file_hash`: `e8cbd0bdab9d4d05092ce0e46b2aded8db2adbf3dc65ed15823257f19b47219a`
- plain, by `sha256sum`: `d719a70ac95a42477cb97c0189dc649a4de0680b32de40ea7834616ff6755532`
