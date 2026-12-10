# The MIR, common frame: report of session F2

*The scribe's, 10 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 3b7f1802 (session F1's last commit). Version 37 stays the record; nothing is merged until both have read it. F1's report is in this file's history at 3b7f1802.*

## In plain words

The frame's first draft named three flaws and asked eleven questions. All eleven were answered, by Nobody, allegedly, or by the MOR lead, and this pass writes the answers in and nothing else. The biggest change is how the layers relate. Identity is the ground: everything rests on it, and an act of Identity is judged in Identity alone. Text, Envelopes, Money and Agreements stack on it, and only among those four does a layer judge by the layers below it and answer "shown" of what rests above. Development is read by every layer and gives no verdict on another layer's act; no layer waits on it. The list of answers gains one wording, "not an act of that layer", for bytes outside a format, and is now closed. An act whose route reaches no text is not valid, or unchecked where the route passes through an act the verifier does not hold. The report block leaves the core: it is a cMIP's, listed for the Dubsar Suite. No answer was stopped at.

## What F2 changed

| F2 | Item | Where | What was written | Stopped |
| --- | --- | --- | --- | --- |
| (a) | Flaw 1: the direction | §3 | six layers by count; Identity the ground, judged alone; the direction among the four that stack; Development read by every layer, no verdict on another's act, no layer's verdict waiting on it; "ground" in plain words, not bold; "free electron" not written; the scribe's lean not written | no |
| (b) | Flaw 2: bytes outside a format | §2, §5, §9 | "not an act of that layer", one wording, said with the layer's name, in the list; "the list is closed"; §9's item gone; the list's last bullet: "brings its answers to the list, or says what in it cannot be" became "gives its answers in this list's words" (the list being closed; for the MOR lead to read, question 2) | no |
| (c) | Flaw 3: an act that reaches no text | §4, §7, §9 | **not valid**, by the rule its part gives the route; **unchecked** where the route runs through an act not held; no new word; §9's item gone | no |
| (d) | 4: task numbers | §6, §9 | 18 to 24 stand; "(listed)" gone from the seven rows and from the rows of 8 to 10 and 12 to 15; §9's item gone; "a number is never reused" stands | no |
| (e) | 5: `for` in every layer | §4 | "In every layer, an act with no `for` is made in its signer's own name only, and MUST NOT later be counted as made for anyone (to check: the MOR lead's reading). An act of Identity never carries `for` (to check at Identity's part)."; the opening "Any act MAY carry `for`" became "Any act but an act of Identity MAY carry `for`", to agree with it | no |
| (f) | 6: declared tasks | §6 | "a guarantee no cMIP may break"; added to the list of what no cMIP may break; "to check" gone; how a cMIP declares them waits on Development | no |
| (g) | 7: G8.2, G8.4 | report, companion | not written; listed for Agreements' part, G8.2 with the note that "Time is the cMIPs' business" may take it away altogether | no |
| (h) | 8: mandate | §4 | kept as it stood, in the ledger's sense, an agreement of its own; no change to the frame's line | no |
| (i) | His three: the report block | MIR.md, §9 | absent from both (it was never written in the frame); listed for the Dubsar Suite as a cMIP's; the companion's line moved to "What left, and where" | no |
| (i) | His three: knot, pointer, statement, root | report, companion | kept; their "for him to read" marks gone | no |
| (i) | His three: the italic head | head | kept; "this head stays until the freeze" added; "first draft, session F1" became "second draft, sessions F1 and F2" | no |

Written 9 (a to f, h, and the head and the four words of (i)); listed 2 (g, and the report block of (i)); stopped 0. Counted as the eleven: written 9, listed 2, stopped 0.

**§3 before** (F1, 3b7f1802):

> The core is six layers, each depending on those beneath it. They are numbered in this order wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. Nothing works without Identity, layer 0. Each layer has one part of this document, called by its layer's name; a layer's acts, its rules and its sockets are written there, and nowhere else.
>
> **The direction.** A layer judges an act by its own rules and by those of the layers below it, and by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. So whether an act made for an agreement counts in that agreement's name is Agreements' to answer (§4); the layer the act is of answers shown, naming the agreement, never valid in that name. The direction holds from Text upward: an act of Identity is judged in Identity alone, by Identity's rules, whatever rests on it (to check; waits on Identity).

**§3 after** (F2):

> The core is six layers, counted from Identity and numbered so wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. The numbers count the layers; the direction between them is below. Each layer has one part of this document, called by its layer's name; a layer's acts, its rules and its sockets are written there, and nowhere else.
>
> Identity is the ground: everything rests on it, and nothing works without it. An act of Identity is judged in Identity alone, by Identity's rules, whatever rests on it.
>
> **The direction.** Text, Envelopes, Money and Agreements stack, in that order, on Identity. Among these four, a layer judges an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. So whether an act made for an agreement counts in that agreement's name is Agreements' to answer (§4); the layer the act is of answers shown, naming the agreement, never valid in that name.
>
> Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and no layer's verdict waits on Development.

"By Identity's, on which everything rests" is the scribe's reading of "Identity the ground, everything rests on it": every act of the four is signed, and its signature is checked by Identity's rules (§2). Without it the narrowed sentence would have Text judge by nothing but its own rules. Listed for the MOR lead to read (question 1); not a stop, since it keeps what the first draft's "the layers below it" already said of Identity.

**Sizes**, by `wc -l` and `wc -w`: `MIR.md` 160 lines and 5,422 words before, 162 lines and 5,456 words after; non-empty lines 112 before and after. `MIR-companion.md` 210 lines before, 220 after.

## What waits on a layer

Thirty markings "waits on", on 23 lines (F1's script counted 24 markings on 21 lines; this pass's script counts every occurrence, and gives F1's text 31 on 24 lines: one marking is gone, the direction's, which is his now). By layer:

- **Identity** (12): identity as the hash of its genesis act; the scheme and the binding; the verifier's check of signature and binding; its word for an act under a scheme not implemented; the encoding written once in its part; the signer's line (`prev`, position, summary); "Written for people" (`mid`, `mact`, `mspec`, `mwork`); the relay, homes; its answers (unknown, pending, void, disputed, scoped); tasks 1 to 3. Gone since F1: whether an act of Identity may carry `for` (now "never", to check at Identity's part) and the direction's exception (now his).
- **Envelopes** (13): outside, inside, signature; the act id over the outside; deterministic CBOR in one shape; the specification and type fields; public and private acts; hints; client conformance as a whole; the reference (`refs`); task 5; the relay, nothing trusted unsigned; its answers; the route of its acts to a text.
- **Development** (5): a specification's fields and its publishing; how a cMIP declares its tasks; the Module; its answers; one document, one fingerprint (§9).
- **Text** (4): canonical text; the Text act; task 4; its answers.
- **Money, Agreements** (0): their texts are redrafted; the frame takes their words as they stand.

## The seven reader rules

| Rule | Holds everywhere | Now |
| --- | --- | --- |
| G7.3 (what is latest: as shown) | yes | rule 1 |
| G8.1 (who stated a thing about the world) | yes | rule 2 |
| G8.2 (a time inside an act is its signer's claim) | fails in Identity and Envelopes, and names time | not written; listed for Agreements' part, where "Time is the cMIPs' business" may take it away altogether (F1's eight, 7) |
| G8.3 (no value moved on any act but a receipt) | yes | rule 3 |
| G8.4 (fillings and legs with whoever confirmed them) | fails outside Agreements | not written; listed for Agreements' part (F1's eight, 7) |
| G9.1 (unchecked where something is lacking) | yes, the word waiting on Identity, Envelopes, Development | rule 4 |
| G9.2 (where a verifier stops) | yes | rule 5 |

## Flaws found

None left open. F1's three are answered and written: the direction (a), one wording for bytes outside a format (b), an act that reaches no text (c). Writing them exposed no new flaw under the stop rule. Two gaps the stranger found are listed below as questions, not flaws: what Development's own acts are judged by, and the wording "one check, not two verdicts".

## For each layer's part

- **Identity** (9): "An act of Identity never carries `for`" (to check at Identity's part; the MOR lead's, resting on "don’t mess with identity"); its acts judged in Identity alone, as the ground (the frame states it; the part gives the rules); its word for an act under a scheme not implemented, which must be a word of the closed list; the encoding and conventions written once; the signer's line; "Written for people"; the relay's identifier (homes); unknown, pending, void, disputed, scoped given in the list's words; tasks 1 to 3 with their questions.
- **Text** (4): the Text act's definition as the frame uses it; canonical text's rule as §7's least form relies on it; task 4; its answers in the list's words.
- **Envelopes** (11): its "invalid" for bytes outside a format becomes "not an Envelopes act" (F1's eight, 2); outside, inside, signature and the act id; the one CBOR shape and `spec`, `type`; public and private; hints; the reference (`refs`); client conformance whole; the relay and what is trusted; task 5; anchoring (task 11) defined; the route of its acts to a text, by which an act reaching none is not valid; the bare bake's rule once; the first hop.
- **Money** (3): the frame uses its words as they stand; "not a Money act" is now the frame's wording; the fee line of header 2.
- **Agreements** (8): the warning at its head; `for` and the root, 5.6.3 now said in the frame for every layer; the K-letters become 18 to 24, fresh numbers; G8.2 (which "Time is the cMIPs' business" may take away altogether) and G8.4; as anchored, per anchoring, relied on, set aside, dissolved, met: when; the stated where; the receiver line of header 2; what a fork means for its acts.
- **Development** (7): what its own acts are judged by, since it is read by every layer and outside the four that stack (question 3); a specification's fields and publishing; how a cMIP declares its tasks (field 2), the frame keeping the guarantee; the Module; how a relay program states what it does; the successor; one document, one fingerprint.

## For the codemeister

1. The frame changes no byte: no code, vector or key was touched; the hashes below are of a document, not a format.
2. `Spec::mir_file_hash` was run on `docs/mir/MIR.md` from a throwaway crate in the session's scratchpad that depends on `core/` by path; it gives F1's tagged hash for F1's text at 3b7f1802 (`d6f84451…`), then the hash below for this one.
3. Fresh numbers 18 to 24 for Agreements' seven tasks; 8 to 10 and 12 to 15 are never reused. Where `core/` or a vector holds Development draft 12's old numbers for Agreements' tasks, list it, change nothing, until Agreements' part is written.
4. "Not an act of that layer" is one answer for every layer; where the code answers Envelopes' bytes outside a format "invalid", that changes at Envelopes' part, not before.

## For the Dubsar Suite

1. **The report block** is a cMIP's, built within one from what the core has: a call and a report as Statements of a kind a cMIP defines, the halves tied by a knot, the check answered in the core's words, an unanswered call an absence (the MOR lead's description, to which he answered "Agreed for the previous one"). The MOR lead's proposal, `docs/lead/proposals/report-block-2.md`, is the record to start from.
2. Nothing in the frame is to be used bare: Agreements is always a cMIP (§8).
3. How the building blocks are used is Dubsar's (§1); the frame gives only the sockets, the words and the format.
4. The header is the client's: a Dubsar client writes it by tool from bytes, compares it by the template (§7), and decides itself what a mismatch does.

## What needs a choice

For the MOR lead, one batch, each with the scribe's lean and the principle line it rests on.

1. **"By Identity's, on which everything rests"** (§3). The narrowed direction says a stacked layer judges by its own rules, those of the stacked layers below it, and Identity's. Is that his "everything rests on it", or does it say more? Lean: it is, and stays. Principle: "Are you creating rules for exceptions that are covered by logic?" (a stacked act is signed; its signature is Identity's to check).
2. **The list's last bullet** (§5). With the list closed, "each of those parts brings its answers to the list, or says what in it cannot be" became "gives its answers in this list's words". Right? Lean: yes; a part that finds no word asks, it does not add one. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
3. **Development's own acts** (§3; the stranger's second sentence). Development is outside the four that stack; by which rules are its own acts judged, Identity's and its own? Lean: Development's part says it, the frame adding nothing now. Principle: "Whatever the verifier can do alone is always best." (the part can state it; the frame need not guess).
4. **"One check, not two verdicts"** (§5, valid; the stranger's third sentence). Lean: the companion says which two (the layer's and the cMIP's), the frame's line unchanged. Principle: "Yes, the text should be just that. Everything else goes into companion documents for the few who might be interested."
5. **"Neither replacing the other"** (§2, §5, fork; the stranger's first sentence). The frame never says what replacing is. Lean: leave it to each part, as "what a fork means … is that layer's part" already says. Principle: "Nothing is ever updated, it’s new acts."
6. **The guarantee's "something"** (§6; the stranger's fourth sentence): "counts only alongside something the party who benefits cannot produce alone". Lean: unchanged; Agreements' and Money's parts say what it is in their acts. Principle: "Protect the unknown parties."
7. **`for` in block matching** (§7, matching; the stranger's fifth sentence): "(then, whose `for` is the act's)" names a line that is not a common line. Lean: header 2's rule, kept; Agreements' part gives the `for` line. Principle: "please, use my language" (header 2's words stand until its layer's part).

**Only Nobody, allegedly, can answer**: none this pass.

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/` at 78ce435, all pass:

- every one of the eleven written or listed, none stopped (eighteen tests, one per thing each item asks);
- the list closed: "the list is closed" in §5, and §9 holds three items, none on an answer (the keys of `for` and `text`; the identifier of a relay; one document, one fingerprint);
- "report block" absent from `MIR.md`; "G8" absent; "(listed)" absent;
- "clock", "time", "collective", "grant", "clone", "sub-act", "glossary", "MICS" absent from `MIR.md`, as whole words, case ignored;
- every quotation of him in `MIR.md` (sixteen of twenty-five characters or more) found word for word in the ledger or the principles; every quotation of him added to the companion found word for word, typos kept ("1.Mandate is fine."); F1's one quotation with "..." marking an elision ("Fingerprint was the first one, its MOR name, then the tasks it uses...") found in its parts; every quotation of the MOR lead's F1's eight found word for word in the note;
- nothing forbidden in `MIR.md`, `MIR-companion.md` or this report: no key, signing word, address, onion, IP address, port, access detail, hash literal in the frame or companion, personal name or nickname; no line ends in a space; no tab;
- only `docs/mir/` touched since 3b7f1802.

**The standing check**, as F1 ran it: each bold term and answer word read against "please, use my language, it was precise for a reason". Human words used as core terms: law, record, promise (§1, version 37's opening); liar (§1, the stranger's sentence in his asked place); warning (his); socket, mandate, keeper (his); lodge, relay, fetch (his); knot, pointer, statement, root (the texts' words; "They all work for me"). New in F2: "not an act of that layer" (the redrafted texts' wording, made one); "ground" (his image, in plain words, not bold, not a term); "stack" (the MOR lead's word in "the four that stack", which he answered "Yes, I think that is best"). "Free electron" is not written.

**The stranger**, a fresh reader given `MIR.md` alone:

1. Which judge which: "Identity is the ground: an act of Identity is judged in Identity alone … Text, Envelopes, Money and Agreements stack on Identity in that order, and each judges an act by its own rules, by those of the stacked layers below it and by Identity's, never by those of a layer above. … Development sits outside that stack: every layer reads it and may use what its part defines, but it gives no verdict on another layer's act, and no layer's verdict waits on it." As the frame means it.
2. Bytes outside a format: "not an act of that layer", with the layer's name. An act whose route reaches no text: "not valid"; through an act not held: "unchecked". As the frame means it.
3. Understood least: fork's "replacing" (§2); by which rules Development's own acts are judged (§3); "one check, not two verdicts" (§5); the guarantee's "something" (§6); "(then, whose `for` is the act's)" in matching (§7). None was fixed: each needs a choice, and each is a question above (5, 3, 4, 6, 7).

## The counts

| | F1 | F2 |
| --- | --- | --- |
| Lines (`wc -l`) | 160 | 162 |
| Lines (non-empty) | 112 | 112 |
| Words (`wc -w`) | 5,422 | 5,456 |
| Bold terms (occurrences, this pass's script) | 116 | 117 |
| Bullets in the closed list | 10 | 11 |
| Tasks numbered | 17 (1 to 7, 11, 16 to 24) | 17, the same, none a placeholder |
| Markings "waits on" (this pass's script) | 31, on 24 lines | 30, on 23 lines |
| Markings "to check" (the head's included) | 5 | 4 |
| Open items in §9 | 6 | 3 |

## The hashes

Of `docs/mir/MIR.md` at this pass's last edit of it (cf4648a; no later commit changes it), computed last:

- tagged, by `Spec::mir_file_hash`: `23411ff01fad071962e5edb096018e01b6da4d6dda57eaa963e1d399f67cce71`
- plain, by `sha256sum`: `d50f692f42da7864e62b918a97b432ad3f7d21a4bcb95e74fd59482ecaea0a58`
