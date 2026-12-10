# The MIR, common frame: report of session F1

*The scribe's, 10 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, from main at 8314abb. Version 37 stays the record; nothing is merged until both have read it.*

## In plain words

The core now has one document, the MIR, and this is the first draft of its common frame: the rules every layer shares, and nothing of any one layer. It says what MOR is, what any act is and how it is signed and written, the six layers and the one direction between them, the two fields every layer's acts may carry (`for`, `text`), the one list of words a verifier answers with and the five rules for how any reader answers, what a socket, a cMIP and a Module are with one numbering of tasks, the header's rules and its five common lines, the three verbs a relay is asked, his warning, and six values the frame does not fix. Every line that rests on a text not yet redrafted is marked with the layer it waits on. Two things need a choice from the MOR lead before this is more than a draft (below, "What needs a choice"); one flaw is named under the stop rule. The report block is left out, held for Nobody, allegedly.

## The frame, line by line

Each line of `MIR.md` and what it stands on is in `MIR-companion.md`, §2, section by section; the summary:

| Section | Lines | Stands on |
| --- | --- | --- |
| Head | 1 | the prompt; the ground's markings |
| §1 Purpose | 5 | version 37 P1 to P3, S18, S25; the stranger's sentence; his words of 10 December and the principles |
| §2 The act | 12 | version 37's conventions (C1, C5, C6, C14, O28); Identity 16, Text 11, Envelopes 12, Development 12; draft 26 §1, §3.6; the ledger, "A specification is a Text act" |
| §3 Layers, direction | 4 | version 37 S1; the ledger, "Six layers", "The direction of the relationship", "Delegation's two homes"; version 37's client rows |
| §4 Common fields | 2 | the ledger, "Only agreements are acted for", "No one acts in a person's name", "Every act links to a text", "Identity and Text need no text link"; draft 26 §3.1, 5.6.3; the answers (W14) |
| §5 Answers | 17 | draft 26 §3.6; Money 15; the ledger, "The core's words", "How a reader answers goes to the MICS"; draft 25's reader rules in the draft 26 companion |
| §6 Sockets | 31 (table included) | Development 12 (rule 8, the table); Money 15 (16, 17, "K8 is not reused"); draft 26 §4 and its guarantees; the answers 4, 5; version 37 S14, S18 |
| §7 Header, verbs | 30 (table included) | header 2 at e60cc942; the ledger, 26 to 29 November; "Agreements gets an introduction", "A keeper is a relay", "Not a town square" |
| §8 Warning | 1 | his two lines; the answers (W17) |
| §9 Open parameters | 7 | the frame's own dependencies |

## What waits on a layer

Twenty-four markings, on 21 lines (three lines name two or more layers):

- **Identity** (14): identity as the hash of its genesis act; the scheme and the binding; the verifier's check of signature and binding; its word for an act under a scheme not implemented; the encoding written once in its part; the signer's line (`prev`, position, summary); whether an act of Identity may carry `for`; the direction's exception; "Written for people" (`mid`, `mact`, `mspec`, `mwork`); the relay's identifier; its answers (unknown, pending, void, disputed, scoped); tasks 1 to 3; homes.
- **Envelopes** (13): outside, inside, signature; the act id over the outside; deterministic CBOR in one shape; the specification and type fields; public and private acts; hints; client conformance as a whole; the reference (`refs`); task 5; the relay, nothing trusted unsigned; its answers; the route of its acts to a text.
- **Text** (4): canonical text; the Text act; task 4; its answers.
- **Development** (4): a specification's fields and its publishing; a cMIP's declared tasks; the Module; its answers; one document, one fingerprint.
- **Money, Agreements** (0): their texts are redrafted; the frame takes their words as they stand.

## What version 37's still-true rows became

| Rows | Became |
| --- | --- |
| P1, P2, P3 (the test), P5 (frozen), P6 | written, §1 |
| P7, P8, P9 (reviewers' notes, design rules) | the record: reasoning, not a rule (answers 14) |
| S1 (six layers, numbering) | written, §3 |
| S2 (each layer one text) | written, §3 ("one part") |
| S13 (tasks say what they accept) | written, §6 |
| S14 (a hand-off with no task number is no task), the rule | written, §6 ("every field that names a cMIP is a task, and nothing else is"); its example dropped with the thing |
| S17 (one cMIP per socket), S18 (admission test), S19 to S21 (cMIPs, Modules), S22 second half (client conformance), S23, S24 (adoption by opt-in), S25 (nothing updated), S26 to S28 | written, §1, §3, §6 |
| C1 (encoding, closed maps) | written, §2, the encoding itself left to Identity's part |
| C5 (hashes) | written, §2 |
| C6, C7 (schemes, binding), C8 (encryption) | §2 names the scheme; the schemes and encryption themselves move to Identity's and Envelopes' parts (no signing word in the frame) |
| C9 (no clock) half | "hints never decide" written, §2; the clock not named |
| C13 (client conformance) | written, §3 |
| C14 first sentence (counts only where held) | written, §2, "Held, or not held"; the list moved to Agreements' part (the stated where) |
| C15 (Money's rail word) | written, §5, the rail's four words |
| I4 (slot), I11 (witness act) | Identity's part |
| T5 (chained texts a cMIP's), T6 rule (what you sign is what you saw) | Text's part; T6's rule is client conformance, Text's |
| E4, E7 first sentence, E8, E12 (his words), E17 (anchoring task) | Envelopes' part; E17 written as task 11, §6 |
| M1, M2 (rail rule), M3, M5, M6 half, M8 (conversion, task 7), M11, M13, M14, M15, M18, M20, M21, M23, M25 | Money's part; task 7 and the rail's words written, §5, §6 |
| A1 first and third, A4, A7, A8, A9 (one cMIP per socket), A10 (guarantees), A14, A19, A20 (never edited), A39, A40, A43/A45 (only anchoring places in time), A44 (K9), A50, A53, A70, A72, A74, A78, A80, A81 | A9, A10 written, §6; A20 as §1's "never changes"; A72 (the language) as §1; A74 as §1's test; the rest Agreements' part |
| D5, D9, D10, D15 (prefix), D17, D18, D19 | D15 written, §2 (`MOR/`); D10 (one cMIP per task) §6; the rest Development's part |
| R1, R2, R3, R5, R7 | R1, R2 written, §7 (reads nothing, vouches for nothing; nothing unsigned trusted); the rest Envelopes' and Development's parts |
| O1, O2, O4, O5, O6, O9, O11 to O15, O18, O20, O21, O24, O27 (direction), O28 (one signer) | O9, O27, O28 written, §2, §3, §6; the rest the record (what is outside the core is Dubsar's) |
| G2, G3, G10, G18, G22, G23, G24, G37, G40, G46, G47, G49, G50, G55, G57, G59, G70, G76, G80, G83 | the words that stand are defined in bold where first used (act, agreement, client, cMIP, identity, Module, task, relay, verifier); the layer-own ones (bake, home, keeper, payee pointer, vault, sequence, work hash) are their parts'; no glossary |

## The seven reader rules

Draft 25's G7.3, G8.1 to G8.4, G9.1, G9.2, as the draft 26 companion gives them, each tested against Identity, Text, Envelopes, Money, Development:

| Rule | Holds everywhere | Written as |
| --- | --- | --- |
| G7.3 (what is latest, what else exists, whether anything came after: as shown, naming what it rests on) | yes: an identity's latest rotation, a text's latest chained text, a bake's latest, an invoice's latest receipt, a specification's latest are all answered from the acts held | rule 1, "per anchoring" dropped (Agreements' qualifier) |
| G8.1 (who stated a thing about the world) | yes: a name, a link proof, a media type's claim of what it is, a receipt's rail proof, a Module's statement all have a signer | rule 2 |
| G8.2 (a time inside an act is its signer's claim) | **fails in Identity and Envelopes**: both texts still carry a timestamp hint that is nobody's claim (Envelopes' "hints never decide"); and the rule names time. Not written; §2's "hints never decide" covers the half that holds | not written |
| G8.3 (no value moved on any act but a receipt) | yes: no act of Identity, Text, Envelopes or Development moves value; Money's receipt is the one act that does | rule 3 |
| G8.4 (fillings and legs reported with whoever confirmed them) | **fails in Identity, Text, Envelopes, Development**: a filling and a leg are Agreements' things (K1, K2); none of the other layers has either | not written |
| G9.1 (unchecked where a cMIP, an act, or a relay's answer is lacking) | holds as a rule in every layer; **the word fails** in Identity, Envelopes, Development, which say "unknown" (their texts not yet redrafted) | rule 4, with §5's last bullet marking the word |
| G9.2 (where a verifier stops: unchecked, says how far) | yes, as G9.1 | rule 5 |

## The words

Version 37's dropped words: `MIR-companion.md`, §4 (fifty-three entries). The ledger's kept words, each in the frame: mandate (§4), verdict (§3, §5, in "leaves the verdict"), act type (§2, §7), relied on and set aside (§5), anchoring and as anchored (§5, §6), the delegate (not used: no line of the frame needs it), cMIP "checks" (§5, "checked under"), the three verbs (§7), knot (§2), socket (§6), unchecked (§5), dissolved (§5), Statement (§4), lodge and fetch (§7).

**The standing check.** Each bold term and answer word was read against "please, use my language, it was precise for a reason" and "core speaks core". Human words used as core terms, for him to read: law, record, promise (§1, version 37's opening, kept as the test); liar (§1, the stranger's sentence, in the place he asked for it); knot (draft 26's word, not his); socket (his); mandate (his); keeper (his); lodge, relay, fetch (his); warning (his); pointer, statement (header 2's); root (draft 26's, for the Terms act's id). None is his own save where marked; "knot", "pointer", "statement" and "root" are the ones to read first.

Version 37's words that the check found in the frame, each explained: "shared" (§1, "shared language", version 37's own test); "referral" (§7 "No line", header 2's own list of what the header never carries); "claims" (§5, "what it claims to be", draft 26 §3.6's gloss of invalid); "void", "disputed", "unknown", "pending" (§5, the last bullet naming the standing texts' words as not in the list, and the rail's four words, Money 15's); "updated" (§1, "Nothing in MOR is updated", version 37's own S25, his "Nothing is ever updated").

## Not written

1. **The report block**: left out of the frame, held for Nobody, allegedly. The MOR lead's proposal stands at `docs/lead/proposals/report-block-2.md`; the answers (9) hold it until he reads it.
2. The sub-act rule (W13).
3. Sets of acts.
4. The successor (Development's).
5. The first hop (Envelopes').
6. The clock, the time reference, collectives, grants, clones, versions, the control model, the keeper's record: gone, as the ground lists them.
7. A retelling of any layer; a glossary; a template in a companion.
8. The signing schemes and encryption by name: Identity's and Envelopes' parts, never the frame (the rules that never bend).

## Flaws found

By the stop rule, each with the line it fails on. None was resolved; each is named.

1. **The direction against the numbering.** §3 says a layer judges "by its own rules and by those of the layers below it, and by nothing above", and numbers Development 5, above Money 3 and Agreements 4. But Money 15 (rule 9, its dependencies) and draft 26 (§2) read Development's format: a specification's fields 5, 11 and 13, and the tasks table. Either "below" is not the numbering, or Development is not above Money and Agreements, or what Money and Agreements read of Development is not a rule but a format. The line it fails on: §3, "A layer judges an act by its own rules and by those of the layers below it, and by nothing above." Question 1.
2. **One word for bytes outside a format.** §2 says bytes outside a format put "the act outside its format", and §5's list has no word for that state: draft 26 says "not an Agreements act", Money 15 "not a Money act", Envelopes 12 "invalid", version 37 "invalid". The frame's §9 lists it; the one closed list (answers 1) cannot be closed until it is answered. The line it fails on: §5, "Every answer of the core is one of the words below, and no other". Question 2.
3. **An act that reaches no text.** §4 makes the link compulsory for four layers and §5 gives no word for an act whose route reaches no text, or runs through an act the verifier does not hold ("unchecked" fits the second; nothing fits the first). The line it fails on: §4, "Every act of Envelopes, Money, Agreements and Development MUST have a way to find its text". Question 3.

## For each layer's part

- **Identity** (9): its word for an act under a scheme not implemented; whether its acts may carry `for`; the direction's exception (judged in Identity alone); the encoding and conventions written once; the signer's line; "Written for people"; the relay's identifier (homes); bring unknown, pending, void, disputed, scoped to the one list or say what cannot be; tasks 1 to 3 with their questions.
- **Text** (4): the Text act's definition as the frame uses it; canonical text's rule as §7's least form relies on it (no tab, no trailing space); task 4; its answers.
- **Envelopes** (10): outside, inside, signature and the act id over the outside; the one CBOR shape and `spec`, `type`; public and private; hints; the reference (`refs`); client conformance whole; the relay and what is trusted; task 5; anchoring (task 11) defined; the route of its acts to a text; the bare bake's rule once; the first hop.
- **Money** (4): the frame uses its words as they stand (settled, the rail's four words, receipt, invoice, tasks 6, 7, 16, 17); the route `text`; the fee line of header 2 is its; "not a Money act" against §9's question 2.
- **Agreements** (7): the warning at its head; `for` and the root, 5.6.3's rule for acts with no `for` (to check for every layer); the K-letters to the numbers 18 to 24 (or as decided, question 4); as anchored, per anchoring, relied on, set aside, dissolved, met: when; the stated where and the list of C14; the receiver line of header 2; what a fork means for its acts.
- **Development** (6): a specification's fields and publishing; "a changed specification is a new specification"; a cMIP's declared tasks (field 2); the Module; how a relay program states what it does; the successor; one document, one fingerprint; which kinds of specification exist (the extensions field gone).

## For the codemeister

1. The frame changes no byte: no code, vector or key was touched; the hash below is of a document, not a format.
2. `Spec::mir_file_hash` was run on `docs/mir/MIR.md` as Money's and the header's sessions ran it; the frame is not yet a Text act and has no act id.
3. If the frame's §2 words (act id over the outside; closed maps; `spec`, `type` inside) differ from `core/` as it stands, the code is right and the frame waits on Envelopes: list it, change nothing.
4. The task numbers 18 to 24 are the frame's placeholders (question 4); no number enters a vector until decided.

## For the Dubsar Suite

1. Nothing in the frame is to be used bare: Agreements is always a cMIP (§8).
2. How the building blocks are used, every rule book, every example and every "how to" is Dubsar's (§1, his words); the frame gives only the sockets, the words and the format.
3. The header is the client's: a Dubsar client writes it by tool from bytes, compares it by the template (§7), and decides itself what a mismatch does.
4. The report block, when he decides on it, will be a cMIP's or Dubsar's unless he says otherwise.

## What needs a choice

For the MOR lead, one batch. Each with the scribe's lean and the principle line it rests on.

1. **The direction against the numbering** (flaw 1). Does "below" in §3 mean the numbering, or dependence as each part states it? Lean: dependence as each part states it, with the numbering kept only for where a format names a layer; then §3's sentence reads "by the rules of the layers its part depends on". Principle: "you guys keep inventing problems where there are none..." (the numbering was his, for the reader; the rule is about judging).
2. **One word for bytes outside a format** (flaw 2). Is such an act answered "invalid" (version 37, Envelopes 12) or "not an X act" (draft 26, Money 15)? Lean: "not an act of that layer", one wording, in the list as the gloss of invalid's edge, since draft 26 and Money 15 are the redrafted texts. Principle: "Agreed. Whatever the verifier can do alone is always best." (the verifier can tell this alone, so one word suffices).
3. **An act that reaches no text** (flaw 3). Lean: not valid, by the rule its part gives the route; unchecked where the route runs through an act not held. Principle: "please, use my language" (the words exist; no new one).
4. **Agreements' task numbers.** K1, K2, K3, K4, K5, K7, K9 are written 18 to 24. Is K4 (ending condition) Development's old 9 (condition evaluation) under its new name, and K9 (keepers) old 13 or 15? Lean: fresh numbers, as written: the old questions were the old text's, and a number is never reused. Principle: "Nothing is ever updated, it’s new acts."
5. **5.6.3 for every layer.** Does "an act with no `for` is made in its signer's own name only and is never later counted as made for anyone" hold for Identity, Text, Envelopes, Money, Development? Lean: yes, and the frame may say it without "to check". Principle: "Protect the unknown parties."
6. **A cMIP's declared tasks.** §6 says a verifier counts a cMIP only for the tasks it declares (Development's field 2). Does that line belong in the frame, or in Development's part only? Lean: the frame, as it is a guarantee no cMIP may break. Principle: "The known parties are protected by their signatures, or the signature scheme they agreed to."
7. **G8.2, G8.4.** Each fails outside Agreements (above). Do they go to Agreements' part as its own rules, or are they dropped? Lean: Agreements' part. Principle: "Are you creating rules for exceptions that are covered by logic?"
8. **Mandate.** §4 uses "mandate" for what looks like acting for a person. Is that the ledger's sense (6 December, "The core's words")? Lean: yes; if not, the sentence goes. Principle: "please, use my language".

**Only Nobody, allegedly, can answer**, set apart, no lean:

9. The report block: in the frame, in a part, a cMIP's, or Dubsar's.
10. The frame's human words: knot, pointer, statement, root (above, "The standing check"): his language, or not.
11. Whether the italic head of the frame (the draft's marking) stays in the hashed text until the freeze, or leaves at the next draft.

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/MIR.md` at b1097319. Results: every quotation of him in the frame found word for word in `docs/decisions.md` (five quotations); "MICS" and "a MIR" absent as names; clock, time, collective, grant, clone, version (outside his quoted warning), control, sub-act, glossary absent; version 37's words of the audit's §4 absent save the eight explained above ("The words"); no key, signing word, bech32m string, onion address, port, hash literal, IP address or personal name; no line ends in a space; no tab; only `docs/mir/` touched since 8314abb; every section of the frame traced in the companion's §2; every bold term in the companion's words table. The trace to the ledger, the lead's notes, the audit's still-true rows and the texts at the named commits is the companion's §2, line by line, read by hand.

**The stranger** (a fresh reader given the frame alone) answered the five questions; its answers are in the summary below. It understood least: the direction's exception (reworded); "shown" as the answer of what rests above (one clause added); anchoring (defined where first used); the header's rule for acts with no block (header 2's, left as it stands, listed for Envelopes' and Agreements' parts); `refs` (defined where first used). The first, second, third and fifth were fixed without a choice; the fourth is header 2's rule and stays.

## The counts

| | |
| --- | --- |
| Lines (non-empty) | 112 |
| Words | 5,422 |
| Bold terms | 72 |
| Tasks numbered | 17 (1 to 7, 11, 16 to 24; 8 to 10 and 12 to 15 held, never reused) |
| Markings "waits on" | 24, on 21 lines |
| Markings "to check" | 5 |

## The hashes

Of `docs/mir/MIR.md` at b1097319, computed last, after every other edit:

- tagged, by `Spec::mir_file_hash`: `d6f844510fdd942e5b8474d80f0a0988e0a7468c7f6b1c66b3f8d0355b052f88`
- plain, by `sha256sum`: `2bf1306269cb9bfeaec7a55f9012f53d515df610fc6d11b216b0cb1d7269a9db`
