# The MIR, common frame: companion

*The scribe's, sessions F1 and F2, 10 December 2026. A record of work, not a decision: what left the frame and where, why each line of `MIR.md` stands and on what, the words as the ground gives them, and each word of version 37 the frame drops. No verifier reads this; nothing in it binds.*

The frame is `docs/mir/MIR.md`. Its sources, named below by short name:

- **the ledger**: `docs/decisions.md` at 8314abb, entries named by their heading and date;
- **the ground**: `docs/lead/notes/2026-12-10-ground-for-the-common-frame.md` (the MOR lead, 10 December 2026), its eight holdings numbered as it numbers them;
- **the answers**: `docs/lead/notes/2026-12-10-answers-mics-audit-and-outbox.md` (the MOR lead, 10 December 2026), its fifteen answers numbered as it numbers them;
- **F1's eight**: the same note's section "F1's eight" (pull request 572), the MOR lead's answers to the first draft's questions, numbered as it numbers them; every line the lead's, to check, but where it quotes him;
- **the ground entry**: the ledger's "The frame's first draft: the report block leaves; the ground, the four and the free electron" (10 December, 15:45 to 16:44, on main at 3fbbbba), his words in it quoted exactly, its "Arrived at (to check)" lines the lead's;
- **the audit**: `docs/reviews/fable-mics-audit.md` (branch claude/mics-audit-1yr154), rows by their labels (P, S, C, I, T, E, M, A, D, R, O, G);
- **version 37**: `spec/02-MOR-MICS-v37.md`, the record, read and not edited;
- **draft 26**: `docs/agreements-from-scratch/draft-26.md` at 3d887056, with its companion;
- **Money 15**: `docs/money-redraft/MIR-money-draft-15.md` at 6fda2ee4;
- **header 2**: `docs/header/header-section-draft-2.md` at e60cc942 (the header's second draft, as the header session left it);
- **the standing texts**: Identity draft 16, Text draft 11, Envelopes draft 12, Development draft 12, on main;
- **the principles**: `docs/lead/principles.md`.

## 1. What left, and where

| What version 37 held | Where it is now | Ground |
| --- | --- | --- |
| The retelling of each layer (the six "MIR:" sections, 73 to 332) | Each layer's part of the MIR, and nowhere else | ground, "What the frame does not hold"; his words: "One common frame, that opens with what the mics were and then goes in detail layer by layer." (ledger, "One document, the MIR", 9 December) |
| What the MICS was | The record: version 37 stays in `spec/` as the record; the frame does not retell it | answers 1 and the prompt's "version 37 stays the record" |
| Collectives, grants, clones, versions, the control model, the keeper's record, abandonment, stakes and shares, claims, publications, price tags, split service, termination, negotiation | Gone from the core; what rebuilds any of them is a cMIP's, from Agreements' sockets | ledger: "That is gone. It was replaced by the concept of agreement as a party" (6 December); "A collective as such does not exist in MOR anymore" (27 November); "Agreed. Grants can be built with safer mechanics elsewhere" (2 December); "Nothing is ever updated, it’s new acts." (principles); audit §4 |
| The clock and the time reference | Gone; anchoring, task 11, Envelopes' | ledger, "No clock on MOR" (2 December): "No such thing as a clock on MOR. There is anchoring."; "Time is the cMIPs' business" (6 December); answers 5 |
| Sub-acts | Not written; Agreements' own rule, if any, in its part | answers 13 (W13); ground |
| Sets of acts | Not written | answers 8; ground |
| The successor protocol ("MOR 2", "cloned across") | Development's part | answers 12; ground |
| The first hop | Not written; Envelopes' | ground |
| The report block | Left the core: a cMIP's, built within one from what the core has; listed for the Dubsar Suite. Not in the frame, nor in §9 | his words: "Can it be created within a cMIP or does it need something in the core?" and, on the MOR lead's answer that it can, "Agreed for the previous one" (the ground entry); the MOR lead's proposal stands in `docs/lead/proposals/report-block-2.md` as the record |
| Draft 25's reader rules G8.2 (a time inside an act is its signer's claim) and G8.4 (fillings and legs reported with whoever confirmed them) | Not written in the frame; listed for Agreements' part. G8.2 may leave altogether, read there by "Time is the cMIPs' business" | F1's eight, 7; the ledger, "Time is the cMIPs' business" (10 December): "Yes, the core documents should only state the bare minimum." |
| The glossary | Dropped; every word defined in bold where first used | answers 11; ledger, "Only rules in the hashed text" (24 November) |
| The header's template as a companion | Dropped; the rules and the common lines are in the hashed text, §7 | answers 3; ledger, "The header's form is the MICS's" (26 November) |
| Reasoning, advice, history ("Why six layers", "Guiding question", the design rules, reviewers' notes, the Dubs' stand-in rows) | The companion documents and the record; Dubsar for how the blocks are used | answers 14; his words: "Yes, the text should be just that. Everything else goes into companion documents for the few who might be interested." (ledger, "Only rules in the hashed text") |
| The extensions field, xtypes, "a cMIP plugs in three ways" | The extensions field is gone; which kinds of specification exist waits for Development's part | answers 10 |
| "Outside the core": the cMIPs the MICS named as wanted | Dubsar | CLAUDE.md, "MOR is MOR" |
| "Open before freeze" | §9 of the frame holds only the parameters the frame's own lines depend on; the rest is each part's | ledger, "One freeze" |
| The acknowledgement rule ("A like is never an acknowledgement") | Waits for Identity's and Envelopes' parts | answers 11 |
| "An act counts only where it is held" with its list (receipt, acknowledgement, keeper record) | Written in the frame only as the part that holds for every layer (§2, "Held, or not held"); the rest is Agreements' on the stated where | answers; audit C14 |
| The bare bake's rule (money sent to a bare bake) | Once, in Envelopes' part | answers; audit S10 |
| The vow | Leaves Envelopes; a cMIP's | ledger; header 2, "No line" |
| Transport | Not specified; how a relay program states what it does is Development's part | ledger, "Not a town square" (8 December): "we did say that transport is not specified, only how to specify transport is"; "A shared language for transport" (30 November) |

## 2. Why each line of the frame is there, with its source

"Written" means the line is written as the source gives it; "lead's reading" means it stands on the MOR lead's note and is marked to check in the frame.

### Title and head

- "MIR: MOR Inscribed Rules". His words: "The whole document needs a name, MIR is maybe the best, the MIR document." (ledger, "One document, the MIR", 9 December). The expansion is version 37's glossary entry for MIR, kept; "a MIR" as a name for one layer's text is not used.
- The italic head: the prompt's demand that nothing be decided; the ground's "waits on" and "to check" markings. Kept, marked to stay until the freeze (F2): his words: "Keep until the freeze yes" (the ground entry). It is part of the hashed text.

### §1 Purpose

- "MOR is the law where bytes can prove it, and keeps the record where they cannot" and the three sentences after it: version 37, "The test" (P1 to P3, still true); the audit's "still true" rows P1 to P3.
- "The record becomes an evidence and accounting layer…": the stranger's sentence, in its exact words; his words: "An evidence and accounting layer…. That bit has to complement the opening definition of MOR" (ledger, "An evidence and accounting layer", 24 November). Beside the opening, as he asked.
- "The core states the bare minimum", with his quote of 10 December: the prompt's "his rule for the text"; the ledger, "Ready to truly write" (10 December). The "and…" is kept as he wrote it: "It was room for what I might have forgotten."
- "The core gives the language, and nothing else": the principles: "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under."
- The admission test: version 37's "Admission test" (S18, still true), "module" written "cMIP or Module" since both exist now (§6).
- "Once frozen, the core never changes. Nothing in MOR is updated": version 37, S25 (still true); the principles: "Nothing is ever updated, it’s new acts."; "published or signed again" for version 37's "uploaded or signed again", since an uploader lodges and a text is published (§7).

### §2 The act

- Act, outside, inside, signature: version 37's glossary "Act" and "Every act has an outside and a locked inside" (C-rows); Envelopes draft 12, rules 1 to 6. Waits on Envelopes.
- One signer: version 37, "One signer per act" (still true, O28); Identity draft 16, "Every verifier gives the same answer" and its checks on every act. Identity as the hash of its genesis act: version 37's glossary, Identity draft 16. Waits on Identity.
- Fingerprint, tagged hashes, `MOR/`: version 37, "Hashes" (C5, still true); Development draft 12 rule 15 ("the prefix"; D15 still true). "Named by fingerprint": draft 26 §1, words. Act id computed from the outside, signature apart: Envelopes draft 12; the core library's act id (`MOR/act` over the outside). Waits on Envelopes. "Never by a place": draft 26's words, "named by fingerprint … and nothing else".
- How an act is signed, scheme, binding: version 37, "Signatures" (C6, C7); Identity draft 16, rule 5 and rule 9 ("A verifier that cannot tell…"). The signing word itself is not written (the rules that never bend). Waits on Identity.
- Deterministic CBOR, closed maps, written once in Identity's part: version 37, "Encoding" (C1, still true); Identity draft 16, Part three. Canonical text in every text field: version 37 (C-row "Canonical text"), Text draft 11. Every act names its specification and type: Envelopes draft 12, the act's CDDL (`spec`, `type`); Development draft 12. A specification is a Text act, named by its act id: the ledger, "A specification is a Text act" (27 November), marked to check there, written here as it stands; "a changed specification is a new specification": Development draft 12 ("MIRs have no creator", kinds), version 37's "A malformed specification is no specification" is left to Development's part. Waits on Development.
- Public and private act: version 37, Envelopes row and glossary; Envelopes draft 12, rules 13 to 16. Waits on Envelopes.
- The signer's line (`prev`, position, running summary): Identity draft 16 and Envelopes draft 12 (the outside's fields); version 37, "Identity chain and sequences". Waits on Identity and Envelopes.
- Knot: draft 26 §1, "Knots are a concept of all of MOR, not of Agreements alone", and its words: "each such naming: the order acts give by naming one another, across acts and layers, read in fields, never in an act's content". "Between two acts of which neither so names the other, no order is shown": draft 26 §5.13 and version 37's "Every 'before' is judged inside one named chain" (C9's half that stands), in the frame's words since no chain is named.
- Fork: draft 26 §3.6 ("fork" is an answer); version 37's "Chains and forks" (C16: "fork is now an answer, not a verdict under six names"). What a fork means for a layer is that layer's: answers 1 (one closed list, each part says of what).
- Hints never decide: Envelopes draft 12, rule 25 and following; version 37's "Timestamps are hints, never load-bearing" (C9, the half that stands); "hint" is Envelopes' word. Waits on Envelopes.
- Held, or not held: version 37, "An act counts only where it is held" (C14, first sentence still true); answers: only the part that holds for every layer is written; draft 26 §3.6, "unchecked".

### §3 The six layers, and the direction

- Six layers, numbered by count, "nothing works without it": version 37, "Structure" (S1, still true); his words: "Layers is fine I think, because arguably they are. … Nothing works without identity, layer 0, text is layer 1, and so on." (ledger, "Six layers", 6 December). "The numbers count the layers; the direction between them is below" (F2): F1's flaw 1 (the direction against the numbering); F1's eight, 1: "Six layers by count".
- One part per layer, "and nowhere else": ground, "What the frame does not hold" (the retelling of any layer); the prompt.
- The direction: his words: "So the MICS only need to add the direction of the relationship" and "Yes pls. In the end… it’s really useful when it is under agreements" (ledger, "The direction of the relationship", 1 December); answers 2 (in the frame once, with `for`); audit O27 (still true). "Shown, naming what it rests on" is draft 26 §3.6's "shown" and its qualifier "as shown".
- Identity the ground, everything resting on it, an act of Identity judged in Identity alone (F2): his words: "Probably why I gave that spiel about identity being ground and development being free electrons" and, of the MOR lead's "six layers by count; Identity the ground, judged alone; the direction among the four that stack; Development read by all and giving no verdict on another layer's act", "Yes, I think that is best" (the ground entry); F1's eight, 1. The first draft's "to check" on this line is gone, the line being his now. "Ground" is his image, written in plain words and not in bold; it is not a term.
- The direction among the four that stack, Text, Envelopes, Money and Agreements (F2): the same words; F1's eight, 1: "the rule stays as he gave it, narrowed to the four". "By Identity's, on which everything rests": the frame's reading of "Identity the ground, everything rests on it", since every act of the four is signed and its signature checked by Identity's rules (§2). The scribe's first lean, "dependence as each part states it", is not written (F1's eight, 1).
- Development read by every layer, giving no verdict on another layer's act, no layer's verdict waiting on it (F2): the same words ("development being free electrons"); F1's eight, 1. "Free electron" is his image, not a term, and is not written in the frame; what it says is written in plain words.
- Client, client conformance, "every client implements Identity, Text and Envelopes": version 37's glossary "Client" and "Client conformance" (still true rows C13, S22's second half); Envelopes draft 12, rules 29 to 32. "A rule that only the signer's own client can honour is marked client conformance": header 2, "Client conformance: matching"; draft 26's own marking. Waits on Envelopes.

### §4 The common fields

- `for`, "only agreements are acted for": his words: "I’d make it agreement only, with the under still needed?" and "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" (ledger, "Only agreements are acted for", 1 December); answers 2 (`for` alone, under gone). "No one acts in a person's name": his words: "Under seems to be a small cost. But restricting to agreements somewhat of a safety…" and "Agreed. Grants can be built with safer mechanics elsewhere" (ledger, "No one acts in a person's name", 2 December). The root as the Terms act's act id: draft 26 §3.1. Mandate as an agreement: the ledger, "The core's words: the delegate, delegating, checks" (10 December): "1.Mandate is fine."; draft 26 5.6.3. Kept in the ledger's sense, an agreement of its own, never acting in a person's name (F2; F1's eight, 8). No change to the frame's line. "In every layer, an act with no `for` is made in its signer's own name only" (F2): draft 26 5.6.3; F1's eight, 5: "yes … The frame says it; the mark stays "to check" as the lead's", resting on "Protect the unknown parties" and "No one acts in a person's name". "An act of Identity never carries `for`", with "any act but an act of Identity MAY carry `for`" (F2): F1's eight, 5, the lead's, to check at Identity's part, resting on his "don’t mess with identity" (ledger, "Delegation's two homes"). "Valid or not valid … naming the cMIP or the Terms": draft 26 §3.6 and §5.6.
- `text`, the compulsory link: his words: "One link to force that could be worth it. Link to text. Text being the universal layer with identity it ties it all to the two." and "The link is compulsory, how it is delivered, directly or indirectly may vary" (ledger, "Every act links to a text", 27 November); "Identity does not need it, as it is universal on the protocol. Text does not need a text companion either." (ledger, "Identity and Text need no text link", 29 November); answers 14 (W14: written as a common field, Identity's and Text's excepted, to check). The routes named (Money's `text`, Terms' `body`, Statements' `terms`): Money 15 and draft 26, as header 2's routes table lists them. Text act as a Text act whose payload is canonical text any client can show: Text draft 11. The field's key: §9. An act whose route reaches no text is **not valid**, by the rule its part gives the route; **unchecked** where the route runs through an act not held (F2): F1's eight, 3, "as leaned … No new word"; the frame's §9 item on it is gone.

### §5 The answers

- One closed list, "and adds no word of its own", "the list is closed" (F2): answers 1; F1's eight, 2; draft 26 §3.6 ("Every answer of this text is one of these words, and no other"); Money 15, "the core's words"; his words: "The MICS, I assume they are overarching rules" (ledger, "How a reader answers goes to the MICS", 24 November).
- "A verifier answers questions; it does not decide disputes": draft 26 §3.6's opening. "Names the rule, the cMIP or the acts it rests on, and states its reason": draft 26 §3.6.
- Shown, not shown, unchecked, invalid, valid, not valid, fork, with their glosses: draft 26 §3.6, each in its words, shortened. "Not valid is not invalid": draft 26 §3.6. "A default a cMIP gives itself is named 'by this cMIP's default'": draft 26 §3.6 and §4 (defaults); his words on defaults in the ledger ("Valid, for the whole of Agreements", 29 November).
- Dissolved, not dissolved; met, not met: draft 26 §3.1 and §3.6; his words: "an agreement either exists or not. dissolved, not dissolved." (audit §4). Settled, not settled: Money 15.
- As shown, as anchored, per anchoring, relied on, set aside: draft 26 §3.6 (the qualifiers); the ledger, "The core's words" (6 December): `anchoring`, "as anchored", relied on, set aside stay.
- The rail's four words: Money 15 (valid, invalid, pending, unknown as the rail Module's, with its fingerprint and the trusted party); audit C15, M2 (still true). Kept apart, as the prompt asks.
- Not an act of that layer (F2): F1's eight, 2: "one wording, in the closed list, as the redrafted texts have it"; draft 26 ("not an Agreements act"), Money 15 ("not a Money act"). Envelopes' "invalid" for this case changes at Envelopes' part (F1's eight, 2). §2's closed-map sentence names it; the frame's §9 item on it is gone.
- The last bullet (unknown, pending, void, disputed, scoped): the standing texts use them (Identity draft 16, "A verifier that cannot tell answers unknown"; Envelopes draft 12; Development draft 12); audit C15 to C18; answers 1. Waits on those parts. "Brings its answers to the list, or says what in it cannot be" became "gives its answers in this list's words" (F2), since the list is closed (F1's eight, 2); listed in the report for the MOR lead to read.
- The reader rules: draft 25's G7.3, G8.1 to G8.4, G9.1, G9.2, read in the draft 26 companion's section "For the MICS" (3d887056); his condition: each must hold outside Agreements (ledger, 18 November). The frame writes the five that hold everywhere (G7.3 as rule 1, G8.1 as rule 2, G8.3 as rule 3, G9.1 as rule 4, G9.2 as rule 5), each reworded only where draft 25's words were Agreements' (G7.3's "per anchoring" dropped, since anchoring is Agreements' qualifier; G8.3's "any act but a receipt" kept, "checked as Money's part says" for draft 25's Control reading). G8.2 (a time inside an act is its signer's claim) and G8.4 (fillings and legs with whoever confirmed) are not written: the report says in which layer each fails. Both are listed for Agreements' part, G8.2 with the note that "Time is the cMIPs' business" may take it away altogether (F2; F1's eight, 7; §1 above).

### §6 Sockets

- Task or socket, "every field that names a cMIP is a task, and nothing else is": Development draft 12 (rule 8, the task table); version 37's "A hand-off with no task number is no task" (S14, the rule still true: "a proven offer names its own proof checker" dropped with the thing); draft 26 §4 (sockets); his words: "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it" (principles). "A task says its one question, what it accepts, what it produces, and whom it makes you trust": version 37's "Tasks" and Development draft 12. One cMIP per socket: Development rule 8; audit A9, O9 (still true). Defaults: draft 26 §4; "the default is always one of the declared options, never a third rule": draft 26.
- cMIP: version 37's glossary, shortened to the socket sense (extension and xtype gone, answers 10); "Anyone may write one": version 37, "Adoption by opt-in; no registry" (still true). Named by its fingerprint, "its MOR name": his words: "Fingerprint was the first one, its MOR name, then the tasks it uses..." (ledger, "The header's lines, one by one", 29 November). "Declares every task it fills": Development draft 12 (field 2). "A verifier counts a cMIP only for the tasks it declares", kept in the frame as a guarantee no cMIP may break, and added to the list of what no cMIP may break (F2): F1's eight, 6: "in the frame: a guarantee no cMIP may break". How a cMIP declares them waits on Development.
- Module: version 37's glossary "Module"; "signs nothing, holds nothing and is paid nothing by itself": version 37's "Evidence of use comes from a party, never from a Module" (still true, O-rows); Money 15 (a rail Module). Waits on Development.
- "Every cMIP and Module gives its answer with its ground; a verifier … never computes it itself": version 37's "Tasks" (still true, S-rows); Development draft 12.
- What no cMIP may break: draft 26's guarantees (A10, still true): "a record which decides status or money counts only alongside something the party who benefits cannot produce alone"; "every protection others hold over a party needs that party's signature to change" (version 37's "Guarantees every model meets", the two that stand with the control model gone; audit A10). "Who signed, what names what, a fork, the words": the frame's own sections.
- The task table: Development draft 12's table for 1 to 7 and 11; Money 15 for 16 and 17 and "K8 is not reused"; the seven K-letters of draft 26 (K1 Body, K2 Completion, K3 Power, K4 Ending condition, K5 Spot, K7 Kind, K9 Keepers) given the next free numbers 18 to 24: answers 4 (one numbering, K-letters leave at Agreements' part), the prompt (f). The numbers 8, 9, 10, 12 to 15 are held and never reused: the prompt ("numbers never reused"). The numbers 18 to 24 stand and are no longer placeholders; the "(listed)" marking is gone from the table and the frame's §9 item on it with it (F2): F1's eight, 4: "fresh numbers, 18 to 24; a number is never reused."
- "Anchoring is task 11, Envelopes'": Development draft 12's table (11, Envelopes, anchoring); answers 5; his words: "Yes pls. Clock is shorthand for anchored to a clock specified by a module" (ledger, "No clock on MOR", 2 December). Nothing more is written: answers 5 ("nothing more").

### §7 The header, and the three verbs

Every line of §7 is header 2's, in its words or shortened, except where noted; the ledger entries are those header 2 rests on.

- "The header is the client's, never the verifier's": header 2's first rule; his words: "Yes, it is the purpose I think. It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”" (principles). "The test for a line": header 2; the same words of his.
- Which acts; acts of Identity and Text carry none: header 2; his words: "identity needs no text that I can think of. It”s all for the verifier to manage." (ledger, "The header's lines, one by one", 29 November); "Identity and Text need no text link" (29 November).
- One template, statement and pointer, "Written for people" labels, "a value is shown in the core's names only": header 2; his words: "Yes, it shows, but limited to what the core can know" (ledger, 29 November, the kind line); "core speaks core" (ledger, "No pin").
- Positions counted from 0 in the bytes, shown from 1: header 2.
- The common lines C1 to C5: header 2's table, its forms kept word for word where they are rules, shortened where they repeat a layer's lines. C4's words "none, where the act's type has no route yet" rest on header 2's routes table, which gives Envelopes' and Development's acts no route yet.
- "Whether an act is valid … is never a line": header 2, "No line"; his words on the kind line (above).
- The words' header is lines inside the text; written by a tool; text first; blocks; the least form; the routes; matching; "No line": header 2, in order. "So yes, text has to come first, and the other act(s) point to it. What matters is that code act states “find my human form here”" (ledger, "The header: text first", 29 November). The fee line and the receiver line of header 2 are a layer's lines (Money's, Agreements'), left to their parts: answers 3 ("a layer's own lines left to that layer's part"); his words on them stand in the ledger (29 November: "22 yes to the fee, so there is no lies about it."; "Absolutely. So, impersonators have a tougher game to play").
- The routes paragraph: "not valid; … unchecked" (F2), as §4 above.
- Statement, pointer: kept, header 2's words; his words on the four words the first draft set apart (knot, pointer, statement, root): "They all work for me" (the ground entry).
- The "No line" list: header 2's list, less the items that named things gone (the version a purchase names, a vow, a referral kept since it is header 2's own word for a thing the header never carries).
- The three verbs: his words: "Agreed. An uploader lodges, the relay relays, and the client fetches." (ledger, "Agreements gets an introduction", 27 November, 07:27 to 07:37); "to force a relay to behave a certain way other than accepting the lodge, relaying the act, and let clients fetch it. It can, it does not mean it has to." (ledger, "A keeper is a relay", 28 November, 10:01); answers 6 (the three verbs named, the relay's statement Development's). "Reads nothing and vouches for nothing": version 37's relay rule (R1, R2, still true). "Nothing a relay says is trusted unless it is signed": Envelopes draft 12 (R-rows). Homes and keepers as relays in roles: version 37's glossary ("Home", "Keeper"); the ledger, "A keeper is a relay". Transport not specified: his words: "we did say that transport is not specified, only how to specify transport is" (ledger, "Not a town square", 8 December); "Yes. I don’t want to define anything, I just want them to define things in a way everybody understands." ("A shared language for transport", 30 November); the principles: "The language serves this purpose: this relay code does this, and where possible, does this this way".

### §8 The warning

- His two lines, word for word, apostrophe included: the prompt; the ledger, "Not to be used bare, bigger in the prompts" (28 November) and the principles: "In agreements, everything is a cMIP. Never to be used bare". Its place in the frame and again at the head of Agreements' part: answers 15 (W17).

### §9 Open technical parameters

- Each item is a value the frame's lines depend on and no source fixes: the keys of `for` and `text` (no text gives them for every layer); the identifier of a relay (draft 26 5.8.1 names a keeper "by an identifier"; Identity's homes are Identity's); one document, one fingerprint (the ledger, "One freeze"; Development draft 12's kinds).
- Gone from §9 (F2), each answered: the one word for bytes outside a format (F1's eight, 2); an act that reaches no text (F1's eight, 3); the numbers 18 to 24 (F1's eight, 4). The report block was never in it, and is not.

## 3. The words, as the ground gives them

The frame's bold terms, each with where its sense comes from. "His" means the word is his, in the ledger or the principles; "the texts'" means the redrafted texts use it in this sense; "version 37's" means it stands in version 37 and the audit marks it still true.

| Word | Whose | Where |
| --- | --- | --- |
| MOR, the core, the MIR | his | "One document, the MIR" (9 December); version 37's "MIR" expansion kept |
| verifier | the texts' | draft 26 §3.6; Identity draft 16 |
| layer, part | his, the texts' | "Six layers" (6 December): "Layers is fine I think" |
| cMIP | version 37's | glossary, shortened to the socket sense |
| act, outside, inside, signature | version 37's | glossary "Act"; Envelopes draft 12 |
| signer, identity | version 37's | glossary "Identity"; Identity draft 16 |
| fingerprint, act id | the texts' | draft 26 §1 ("named by fingerprint"); the core library's act id |
| scheme | version 37's | "Signatures"; Identity draft 16 |
| canonical text | the texts' | Text draft 11; version 37's "Canonical text" |
| specification, type | the texts' | Development draft 12; Envelopes draft 12 |
| public act, private act | version 37's | Envelopes row; Envelopes draft 12 |
| knot | the texts', his | draft 26 §1; "They all work for me" (the ground entry) |
| fork | the texts' | draft 26 §3.6 |
| client | version 37's | glossary "Client" |
| `for`, root, agreement, Terms | the texts', his | draft 26 §3.1; "Only agreements are acted for" (1 December); root: "They all work for me" (the ground entry) |
| mandate | his | "The core's words: the delegate, delegating, checks" (10 December): "1.Mandate is fine."; an agreement of its own |
| valid, not valid, shown, not shown, unchecked, invalid, fork | the texts' | draft 26 §3.6; Money 15 |
| not an act of that layer | the texts', the lead's | draft 26, Money 15; F1's eight, 2 |
| Text act, text | his, the texts' | "Every act links to a text" (27 November); Text draft 11 |
| dissolved, met, settled | his, the texts' | "an agreement either exists or not. dissolved, not dissolved."; Money 15 |
| as shown, as anchored, per anchoring, relied on, set aside | his | "The core's words" (6 December) |
| rail, receipt | the texts' | Money 15 |
| keepers | his | "A keeper is a relay" (28 November) |
| task, socket | the texts', his | Development draft 12; draft 26 §4; "Only the sockets matter" (10 December) |
| Module | version 37's | glossary "Module" |
| statement, pointer, template; shown, not compared; shown: not a line to compare | the texts'; statement and pointer his | header 2; "They all work for me" (the ground entry) |
| anchoring, anchored | his | "No clock on MOR" (2 December): "Clock is shorthand for anchored to a clock specified by a module"; draft 26 §4.2 |
| reference (`refs`) | version 37's | "Acknowledgements and references" (E6: "A reference says look at this"); waits on Envelopes |
| relay, uploader, lodge, fetch | his | "An uploader lodges, the relay relays, and the client fetches." (27 November) |
| client conformance | version 37's | "Client conformance"; header 2 |

**Human words used as core terms**, for the standing check: "law" and "record" (§1, version 37's own opening, kept as the test); "promise" (§1, version 37's); "liar" (§1, the stranger's sentence, kept in his asked place); "warning" (§8, his word); "lodge", "relay", "fetch" (his words for the three verbs); "knot", "pointer", "statement", "root" (the texts' words; "They all work for me"); "socket" (his: "Only the sockets matter"); "mandate" (his, kept over "agent"); "keeper" (his, "A keeper is a relay"). "Ground" and "free electron" are his images, not terms: the first stands in §3 in plain words, not bold; the second is not written.

## 4. Each word of version 37 the frame drops

From version 37's glossary and common conventions, with the audit's §4 table. "Dropped" means the frame does not use it; where a layer's part may still need it, the layer is named.

| Word of version 37 | Dropped because | Where, if anywhere |
| --- | --- | --- |
| MICS, MOR Inscribed Core Spec | the document is the MIR | the record |
| a MIR (one of six) | one document, parts | the record |
| MIP | reserved for a successor; Development's | Development's part |
| clone, "Clone, never modify" | the thing is gone; new acts | nowhere |
| version (of an act or agreement) | "no versions"; new acts | nowhere; the word stands only in his quoted warning, of a text |
| clock, time reference, "No clock", timestamps | anchoring, task 11 | Envelopes' part |
| control, control model, "Guarantees every model meets" | gone; a power in the Terms | Agreements' part (power) |
| delegate, delegation, on behalf | gone; mandate | Agreements' part |
| keeper record | gone; the stated where | Agreements' part |
| abandonment, abandonment clause | gone; the ending condition | Agreements' part |
| key grammar | gone | Identity's part, if any grammar |
| collective, decisions chain, actions chain, done, line, record, area, departed holder, closing, closure, fork of a collective, mark, tie rule, owners' consent | gone; an agreement as a party | Agreements' part, its cMIPs |
| stake, share, issuance, succession plan | gone; a cMIP's | nowhere |
| claim (of a work), release to the public domain, work, work hash | gone from the core; "work" waits on Envelopes | Envelopes' part (work hash) |
| publication, proven delivery, promised delivery, partner, split service, split agreement, purchase, price tag, counted tag | gone; invoice, receipt; the split cMIP | Money's part (invoice, receipt) |
| grant, grant key, scoped key | gone | nowhere ("scoped" waits on Identity) |
| ownership agreement | gone | nowhere |
| termination | dissolved, not dissolved | Agreements' part |
| negotiation message | gone | nowhere |
| deal, "a deal ends by a clone" | gone; an agreement | Agreements' part |
| contest, contested, disputed (as verdicts) | the contest stays as an act; disputed is Identity's until its pass | Agreements' part (the act); Identity's part |
| void, "counts for nothing" as an umbrella | not valid, invalid | nowhere |
| unknown (as the core's verdict), pending (as the core's), "Invalid beats unknown", "Fail closed, scoped" | unchecked; the rail's words are the Module's | Identity's, Envelopes', Development's parts until their pass; Money's part (the rail) |
| update | new acts | nowhere |
| acknowledgement, "A like is never an acknowledgement", witness act | waits on Identity and Envelopes | Identity's and Envelopes' parts |
| extension, xtype, "a cMIP plugs in three ways" | the extensions field is gone; kinds wait on Development | Development's part |
| vow | leaves Envelopes; a cMIP's | nowhere |
| referral | a thing the header never carries | §7 "No line" only |
| receiver (as an act) | the payee pointer | Money's part |
| payment claim, settlement receipt, creditor's release, fulfils, conversion service, payment cMIP, rail Module (as glossary entries) | Money's own | Money's part |
| audit, home, homeless rotation, inbox, operator, route, self-hosted, sequence, succession (Identity), encryption key, chain key, chain, genesis, machine profile | Identity's and Envelopes' own | their parts |
| bake, "From bake to publication", upload (as the verb) | Envelopes' own; "lodge" for the relay's side | Envelopes' part |
| judge, chain of judgment, "A judge never handles what it judges", good faith, double entry, flow and vault, evolutionary model, specialized fork, MOR 2 | reasoning, advice, or gone | the record; Development's part (successor) |
| layer rule | the frame's §3 says it in other words | §3 |
| belongs to (Agreements) | `for`, Agreements' | §4; Agreements' part |
| glossary | no glossary | nowhere |
