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
- Client, client conformance, "every client implements Identity, Text and Envelopes": version 37's glossary "Client" and "Client conformance" (still true rows C13, S22's second half); Envelopes draft 12, rules 29 to 32. "A rule that only the signer's own client can honour is marked client conformance": header 2, "Client conformance: matching"; draft 26's own marking. Waits on Envelopes. "Such a rule holds only in a client that is not taken; the bytes cannot tell" (I2): the compromised-client audit's F4 (`docs/reviews/fable-compromised-client-audit.md`, pull request 575, a finding); the answers to I1 and the audit (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`), "The audit's F4, one sentence in the frame's §3", the lead's, to check.

### §4 The common fields

- `for`, "only agreements are acted for": his words: "I’d make it agreement only, with the under still needed?" and "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" (ledger, "Only agreements are acted for", 1 December); answers 2 (`for` alone, under gone). "No one acts in a person's name": his words: "Under seems to be a small cost. But restricting to agreements somewhat of a safety…" and "Agreed. Grants can be built with safer mechanics elsewhere" (ledger, "No one acts in a person's name", 2 December). The root as the Terms act's act id: draft 26 §3.1. Mandate as an agreement: the ledger, "The core's words: the delegate, delegating, checks" (10 December): "1.Mandate is fine."; draft 26 5.6.3. Kept in the ledger's sense, an agreement of its own, never acting in a person's name (F2; F1's eight, 8). No change to the frame's line. "In every layer, an act with no `for` is made in its signer's own name only" (F2): draft 26 5.6.3; F1's eight, 5: "yes … The frame says it; the mark stays "to check" as the lead's", resting on "Protect the unknown parties" and "No one acts in a person's name". "An act of Identity never carries `for`", with "any act but an act of Identity MAY carry `for`" (F2): F1's eight, 5, the lead's, resting on his "don’t mess with identity" (ledger, "Delegation's two homes"). Its marker "(to check at Identity's part)" is now "(Identity)" (I2): no format of Identity's part lists `for`; the answers to I1, 12. "Valid or not valid … naming the cMIP or the Terms": draft 26 §3.6 and §5.6.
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
- "The check protects the reader of a text another's tool wrote; where one taken client writes the text, its header and the act, they match, and the check sees nothing" (I2), after matching: the compromised-client audit's F15, a finding; the answers to I1 and the audit, "The audit's F15, one sentence in the frame's §7", the lead's, to check. His words the audit reads it on: "I meant if for the client. It's the human check of the verifier. One end is byte, the other humans." (the ledger, "The header is the client's", 29 November; the audit reads F15 on it).
- Statement, pointer: kept, header 2's words; his words on the four words the first draft set apart (knot, pointer, statement, root): "They all work for me" (the ground entry).
- The "No line" list: header 2's list, less the items that named things gone (the version a purchase names, a vow, a referral kept since it is header 2's own word for a thing the header never carries).
- The three verbs: his words: "Agreed. An uploader lodges, the relay relays, and the client fetches." (ledger, "Agreements gets an introduction", 27 November, 07:27 to 07:37); "to force a relay to behave a certain way other than accepting the lodge, relaying the act, and let clients fetch it. It can, it does not mean it has to." (ledger, "A keeper is a relay", 28 November, 10:01); answers 6 (the three verbs named, the relay's statement Development's). "Reads nothing and vouches for nothing": version 37's relay rule (R1, R2, still true). "Nothing a relay says is trusted unless it is signed": Envelopes draft 12 (R-rows). Homes and keepers as relays in roles: version 37's glossary ("Home", "Keeper"); the ledger, "A keeper is a relay". Transport not specified: his words: "we did say that transport is not specified, only how to specify transport is" (ledger, "Not a town square", 8 December); "Yes. I don’t want to define anything, I just want them to define things in a way everybody understands." ("A shared language for transport", 30 November); the principles: "The language serves this purpose: this relay code does this, and where possible, does this this way".

### §8 The warning

- His two lines, word for word, apostrophe included: the prompt; the ledger, "Not to be used bare, bigger in the prompts" (28 November) and the principles: "In agreements, everything is a cMIP. Never to be used bare". Its place in the frame and again at the head of Agreements' part: answers 15 (W17).

### §9 Open technical parameters

- Each item is a value the frame's lines depend on and no source fixes: the keys of `for` and `text` (no text gives them for every layer); the identifier of a relay (draft 26 5.8.1 names a keeper "by an identifier"; Identity's homes are Identity's: since I2 the item says that Identity's part names a home by its operator's identity, the rest waiting on Envelopes; the answers to I1, 12); one document, one fingerprint (the ledger, "One freeze"; Development draft 12's kinds).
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

## 5. Identity's part

*The scribe's sessions I1 to I4, 10 and 11 December 2026. A record of work, not a decision: what left draft 16 and where, why each rule of the part stands, the words given in the frame's list, and the scenarios draft 16 carried, walked on the part. No verifier reads this; nothing in it binds.*

The part is `docs/mir/MIR.md`, "Identity", after the frame. Its sources, by short name:

- **draft 16**: `spec/MIR-identity-draft-16.md` on main (1,114 lines, 21,933 words), the record, read whole and not edited; its rules by number, its checks by name and step;
- **the ground for Identity**: `docs/lead/notes/2026-12-10-ground-for-identity.md` (the MOR lead, 10 December 2026): the two rules and the lead's reading of them, the three moves, what stays; every line the lead's, to check, but where it quotes him;
- **the answers**: `docs/lead/notes/2026-12-10-answers-mics-audit-and-outbox.md`, its outbox answers 1 to 4 and its F2's seven;
- **the ledger**: `docs/decisions.md` on main, entries named by heading and date;
- **the audit**: `docs/reviews/fable-mics-audit.md` (pull request 567), rows I1 to I13 and section 5;
- **draft 26** at 3d887056 (pull request 292), its §2 and §3.6; **Money 15** at 6fda2ee4 (pull request 509), its dependencies and declarations;
- **the research**: the MOR2 case study (pull request 558), its 2.3 on rule 34's seam; the cryptography (pull request 554), its section 2; Nostr's outbox (pull request 566), its section 5 and questions 2 and 3; each a finding, not a decision;
- **the Dubs' stand-in rows** naming Identity: DubLaw I1 to I3, DubPay I1, DubWeb 14 to 17, on Dubsar's main;
- for I2: **the answers to I1** (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, the MOR lead, 11 December 2026, on main), its "I1's thirteen" by number and "For Identity's second pass", every line the lead's, to check, but where it quotes him; the ledger's two entries of 11 December, "The chain signature leaves Identity; the vault stands" and "Why two keys; a client is published; what a thief signed and another relied on"; **the client audit** (`docs/reviews/fable-compromised-client-audit.md`, pull request 575, not merged), its F4 and F15 only, a finding.

### 5.1 The two rules, and the three moves

His: "Something tells me… don’t mess with identity" (the ledger, "Delegation's two homes; don't mess with identity", 1 December). His: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" (the ledger, "Ready to truly write", 10 December). The lead's reading of the two together (the ground for Identity, to check): what Identity's rules decide is not changed and nothing is added; what served only things that are gone is removed; everything else is said once, at the bare minimum. The part is written by those three moves and no fourth. Where the moves would have changed what a rule decides, the part keeps the rule and the report names the place.

### 5.2 What was removed, each with his line

Counted in draft 16 as whole words, case ignored.

| Removed | His line | In draft 16 | What went |
| --- | --- | --- | --- |
| **The collective**: the identity whose genesis declares no signing key and names a founding agreement, signed by a chain key; its rotation installing no signing key and no kept tip; its homeless rotation as its own escape endorsement; its succession confirmed by a chain signature "under its key grammar"; everyday check 4; the one-way door in the genesis format | "That is gone. It was replaced by the concept of agreement as a party" (the ledger, "Six layers; the collective is gone from Identity", 10 December) | "collective" 40 (39 and one plural) | rule 1's second paragraph; rule 7's third case; genesis check 2's second branch; rotation check 4's exception; everyday check 4; rule 53's second sentence and the paragraph "For a collective, which has no signing key"; the fourth paragraph of "A succession is declared by the rotation and confirmed by the successor"; "the pair" paragraph after rule 34; the collective paragraph of "Tasks"; the "Collective" entry of "Words used"; `? 0` and `? 2` in the genesis and rotation formats, now required; the `mid` label's "a person's, a collective's, an agent's"; the type table's two notes; the two scenarios (3, 5.8b) |
| **The old grant**: the scoped key, a key of a person that an act of a higher layer installs, limited to a scope that layer defines; the grant key; the answer word "scoped" | "Agreed. Grants can be built with safer mechanics elsewhere" (the ledger, "No one acts in a person's name", 2 December); "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" ("Only agreements are acted for", 1 December) | "scoped" 21, "grant" 11 | rule 8 whole (its number named where it falls); the scoped-key branch of everyday check 2 and its "A scoped act whose binding the verifier has not held"; the scoped-key sentences of rule 5, rule 34 ("never with a scoped key") and the private-link list; "Scoped key" of "Words used"; rule 16's second sentence ("Delegated authority uses grants"); the bridges sentence of "Tasks" ("built on these cMIPs and on grants"); the scenarios on a grant key (3, 5.5c's second half) |
| **The keeper's record**: rule 34's second bullet; "save the exception stated there for keeper records"; the paragraph "Agreements' exception for a keeper's record"; the keeper in everyday check 2 ("or a named keeper recorded it before recording the escape"); "Keepers MUST (see Agreements)" of rule 23; "no keeper record" in the list of what nothing binding may be | "It’s a service people can run to serve agreements, not a must, I’d say" (the ledger, "The keeper's ordered record is a service, not the core", 28 November); "to force a relay to behave a certain way other than accepting the lodge, relaying the act, and let clients fetch it. It can, it does not mean it has to." ("A keeper is a relay", 28 November) | "keeper" 21 | what makes a left-out act kept is an acknowledgement by another identity, as the part already has it (rule 34); the MOR2 case study's 2.3 found the bullet reads to nothing under draft 26 ("keeper record" 0, "rule 41" 0, "rule 42" 0, "type 2" 0 in draft 26) |
| **What draft 16 held only for Agreements as it was**: the chain signature (type 16, section 7, its checks; "stake transfers", "a seller's sale"; its mentions in receipt check 1, "Which rotation counts", everyday check 2, the escape endorsement's binding, rule 29's stated cost); every Agreements rule cited by its old number (rules 6, 10, 41, 42, 58, 73 to 80, 76, 84, 91: 13 citations); "the transfer"; "versions" of an agreement ("a relied-on version's completeness") | the ground for Identity: "removed where nothing else rests on it" and "The chain signature is the case to look at first"; "Nothing is ever updated, it’s new acts." (the principles) | "chain signature" 32, "stake" 3, "Agreements rule" 13, "transfer" 4, "version" (of an agreement) 1 | see 5.4 for what was found to rest on the chain signature |
| **Clock and time** | "No such thing as a clock on MOR. There is anchoring." (the ledger, 2 December); "Yes, the core documents should only state the bare minimum." ("Time is the cMIPs' business", 10 December) | "clock" 3, "time" 6 | "It is never a time" (receipt), "No clock is needed" (objections), "No clock, no anchor, no higher layer" (finality), "There is no clock to say what comes after the ending" (rule 15), the "most of the time" phrases, the reasoning's "Unknown when the picture is partial" |
| **MICS** | "MICS" retires: "One document, the MIR" (the ledger, 9 December) | "MICS" 3 | "every structure the MICS hashes or signs" → "the core"; "no format of the MICS allows" → "of the core"; "as the MICS says of such rules" |

### 5.3 What was taken out, and where

To this companion, or left to the record (draft 16 on main), by the bare minimum ("Yes, the text should be just that. Everything else goes into companion documents for the few who might be interested.", the ledger, "Only rules in the hashed text", 24 November; the answers' 15):

- **"How to read this MIR"**, the four-part plan and the marks: the record. The part's head says how it is read in three sentences.
- **"Words used in this MIR"**, the glossary: dropped; each word is defined in bold where first used in the part's §2 (the answers' 12: "No glossary").
- **Every *In short*** (15): the record.
- **Every stated cost** (18 occurrences, 16 costs): the record, listed here by rule so that none is mistaken for an oversight: rule 8's client without Agreements (gone with the grant); rule 17's "anyone can see that a private link act exists, never with whom"; receipt check 5's operator who can no longer void a thief's receipt that counted; rule 29's Module that may abandon a rotation which counts, and the owner robbed of both keys; rotation check 7's broken client that voids its own line; the chain signature's ceremony (gone with it); the succession's "confirmation does not stop a thief holding the chain key from naming … an identity of the thief's own"; rule 44's conflict that never ends; rule 49's objection signed with a stolen operator key until the operator rotates; rule 53's collective (gone); finality's honest owner "re-homed without audit unless they endorse"; "A verifier that cannot tell"'s tip that turns from valid to void once its line arrives; "Inclusion proofs travel"'s proofs lost with the home; "Written for people"'s length against hexadecimal and the 90-character bound; rule 4's self-hosted risk, said in the rule itself and kept.
- **The reasoning** (33 bullets): the record. By title: the hash is the identity, not a key; two keys with different jobs; schemes are named, not fixed; genesis is signed with the signing key; rotations are large by design; the identity chain holds keys only; sequences, not one history; nothing relied on is silently erased; a home verifies but does not vouch; homes are relays, run by operators; receipts make homes answerable; auditors cosign homes' logs; contested, not frozen, and never backwards; the log counter covers every identity; two forms of home rule, one default; self-hosting is a trust model; first held wins; links exist for signing in and for bridges; high-risk settings ride on the chain key; every protection the owner chooses is removable by the chain key alone; succession rides on rotation; a succession needs both sides; evidence stands only with its signer; unknown when the picture is partial; reliance is a deliberate act; one signer per act; the signature is outside the act id; nobody dies with their home; anyone can find anyone; losing the chain key is permanent; protected history; both keys always get out; the way out.
- **The italic commentary beside each rule** (the thief, the accomplice, the censor, the journalist): the record.
- **The freeze scenarios**: the record; walked on the part in 5.8.
- **Every example of use**: the where-it-lives example (an address), the bech32 lengths, "a vow, an offer, an agreement and a publication are acts", the device example of rule 24, the witness act's example sentence (its content kept in rule 11 as what the client says: that it keeps the act visible, valid by reliance, and that it is public), "signing in", "bridges".
- **"Parameters"**: its settled list is the part's §3; its open items are the part's §6; "Not in MOR 1" is §6's second item.
- **"Dependencies"**: the part's §1 last paragraph, less the keeper.

### 5.4 What was kept only because something rests on it, and what

- **The chain signature, looked at first.** Out, by his answer (I2): "If it is not needed, why keep it." (the ledger, "The chain signature leaves Identity; the vault stands", 11 December); the part no longer names it, type 16 not reused. The vault stands as it was, changed only with the chain key, by a rotation (rule 31): "Yes, it does match." (the same entry). What I1 found, kept as the record: Draft 16 says Agreements uses it ("Agreements' forks, closings and stake transfers"); draft 26 names it nowhere ("chain signature" 0; "leftover" 0); Money 15 names it nowhere; no Dubs' stand-in row names it. Within Identity it rests on one thing: the third of three means by which a successor confirms a succession, "by a chain signature of the successor naming the rotation, which a collective signs under its key grammar", whose stated cost ("a collective, which signs no everyday act, confirms by one chain-key ceremony") and whose scenario (5.8b, "a collective's so") tie it to the collective; a person has the other two means (a link confirmation, a witness act). The audit's I12 reads "the collective's confirmation: gone with the collective". So nothing else was found to rest on it, and by the ground's rule ("removed where nothing else rests on it") it is not written: type 16 and section 7, its checks, its mentions in receipt check 1, "Which rotation counts", everyday check 2 ("never a chain signature") and the escape endorsement's binding. The part says where it fell (the type table; the end of §4.6; the succession's confirmation), each "to check", and the report lists it first. Its format, from draft 16, kept here as a record the MOR2 case study may take up (the same entry, the lead's, to check): `chain-signature-payload = { 0 => hash, 1 => uint, 2 => chain-key-commit, 3 => hash }`, outside `signer` and no `binding`, inside no `prev`, signed by the chain key the previous chain act committed, competing for its position as a rotation does, judging no act, changing only the next commitment.
- **The declarations slot** (rule 31; genesis field 4, rotation field 8): kept because Money 15 rests on it (the vault, the routing declaration and the custody declaration "sit in Identity's declarations slot (Identity rule 31)"). Draft 16's "high-risk settings defined by higher MIRs" is written "declarations whose kinds the parts above define (Money's part)".
- **The witness act** (rules 10, 11; type 15): kept because draft 26 §2 rests on it ("The witness act (rule 10), by which one identity relies on another's act") and the ledger made reliance a witness act (26 November). Rule 11's second paragraph (a client keeps a copy of what it witnesses) is kept as client conformance.
- **Rule 34's acknowledgement bullet**: kept because draft 26 §2 rests on it ("acts left out or disowned by a key change, and those kept because another relied on them (rule 34)") and because it is what Identity decides; its keeper bullet gone (5.2).
- **The two keys as Money's two pots**: rules 6 and 7 kept as Money 15 cites them ("the signing key and the chain key (Identity rules 6 and 7)"); rule 7 narrowed to "a rotation" with the collective's genesis and the chain signature gone.
- **A relay's identifier**: for a home, its operator's identity (the part, "A home's address": "A home is named by its operator's identity; a relay has none of its own"), which is what draft 26 reads for a keeper "by its identifier as a relay, which Identity and Envelopes give" and DubLaw's I2 asks; the frame's §9 item stays open for Envelopes' half.
- **The `successor` shape** `[ protocol, identifier ]`, shared with the link claim: kept, both resting on it.
- **The inclusion and consistency proofs** and the Merkle tree (RFC 9162): kept, audit resting on them; "How a client asks a home for them" is transport's, Development's part (the ledger, "A shared language for transport").
- **The three tasks**: kept, the frame's table resting on them (1 to 3).

### 5.5 Draft 16's rules, by number

Rules keep draft 16's numbers in the part, so that draft 26's and Money 15's citations stand. "Written" means written as draft 16 has it, in the frame's words; "changed" says what and why.

| Draft 16 | In the part | Change |
| --- | --- | --- |
| How to read; Purpose; Dependencies; Words used | §1; §2 | the plan and the marks to the record; the glossary folded into §2; the dependencies' keeper gone |
| Rule 1 | rule 1 | the collective's second paragraph removed |
| Rules 2, 3 | rules 2, 3 | written; rule 3 marked client conformance (it is told to the owner by a client) |
| Rule 4 | rule 4 | "contested for good" written as "a fork nothing resolves" |
| Genesis checks 1 to 5 | §4.1 | check 2's collective branch removed |
| Verification procedures | §4.2 | the chain signature's and "which value counts" renumbered to the part's sections; "unknown" → unchecked |
| Rule 5 | rule 5 | the scoped key's clause removed; "and counts" kept from everyday check 2 |
| Rule 6 | rule 6 | written |
| Rule 7 | rule 7 | "a rotation, a chain signature, or the genesis of an identity that declares no signing key" → "a rotation" |
| Rule 8 | not written | the scoped key's; its number named where it falls |
| Rule 9 | rule 9 | "unknown" → unchecked; the frame's §3 cited |
| Checks on every act 1 to 4 | §4.2 | "unknown" → unchecked |
| Everyday checks 1 to 4 | §4.2 | check 2's scoped-key branch, its keeper, and check 4 (the collective) removed; "pending" → unchecked, naming the rotation and the receipts lacking; "invalid" split into invalid (the key is not the one set) and not valid (the binding names no act that counts); "disputed" → valid by reliance |
| Section 3's public rule and private links | rule 17 | "Every act of this MIR is public, except a private link" and the private-link list written into rule 17 with draft 16's rule 17; "unknown" → unchecked; "void" → not valid; the scoped-key line removed |
| Rules 10, 11 | rules 10, 11 | written; rule 11's second paragraph (the client keeps a copy) kept as client conformance; the example sentence written as what the client says |
| Rules 12, 13 | rules 12, 13 | written; "voids the thief's routes act" → "leaves … not valid" |
| Rules 14, 15 | rules 14, 15 | written; rule 15's "holds the termination in its history" → "names the termination, directly or through acts that name it" (the frame's knot) and its clock sentence gone |
| Rule 16 | rule 16 | "Delegated authority uses grants (Agreements)" removed |
| Rule 17 | rule 17 | see above |
| Which value counts 1 to 5 | §4.3 | "A disputed act never counts" → "An act valid only by reliance (rule 34) never counts"; "contested routes" → a fork of the routes chain; the Agreements paragraph (a contest, rule 76) removed |
| Rules 18 to 22 | rules 18 to 22 | written; rule 20's two italic notes written as the rule's second sentence ("The same evidence is not promised") |
| Rule 23 | rule 23 | "Keepers MUST (see Agreements)" removed |
| Rules 24, 25 | rules 24, 25 | written; the device example of rule 24 gone |
| Receipt checks 1 to 6 | §4.4 | "receipt" → home receipt; check 1's "chain signature" removed; check 4's "contested" → a fork; check 5's "void" → not valid, "shown as disputed, as a keeper's record … does (Agreements rule 42)" → valid by reliance; check 6's "contesting" → "shown against that chain position, and decides nothing" |
| Resolving an operator; A home's address | §4.4 | written; "a relay has none of its own" added from the frame's §7 (a relay is operated by an identity), to check |
| Rules 26 to 28 | rules 26 to 28 | rule 26's "Rotation is expected to be rare" to the record; rule 28's "pending" → unchecked, naming the receipts lacking; its two italics to the record |
| Rule 29 | rule 29 | written whole, its two client-conformance paragraphs kept; "contested" → a fork; "chain signature" removed; its stated cost to the record |
| Rule 30 | rule 30 | "or chain signature" removed |
| Rule 31 | rule 31 | "Higher MIRs define the kinds" → "The parts above define the kinds" |
| Rule 32 | rule 32 | marked client conformance (it addresses clients and key Modules) |
| Rotation checks 1 to 7 | §4.5 | check 4's collective exception removed; check 7's "unknown" → unchecked |
| Which rotation counts 1 to 5 | §4.5 | the chain signature's parenthesis removed; "void" → not valid; "contested for good" → "a fork nothing resolves" |
| A rotation that does not count | §4.5, "A fork of the identity chain" | "not counting" → not valid, naming the rotation that counts; written as what resolves a fork of the chain, since the frame's §2 leaves that to each part |
| What stops a chain | §4.5 | the seven reasons kept, three renamed: "the genesis unknown" → "the genesis unchecked", "pending" → "none counts yet", "cannot tell" → "evidence that cannot be judged", "contested" → "a fork"; the italics to the record |
| Rules 33, 34 | rules 33, 34 | rule 34's keeper bullet and the keeper's exception removed; "void" → not valid; "disputed" → valid by reliance; "pending" → unchecked; "never with a scoped key" removed; the pair (the collective) removed |
| Evidence counts only while its signer's chain keeps it | §4.6 | written, less the keeper's exception and the pair; "void" → "left out or disowned" |
| Rule 35 | rule 35 | its client sentence marked client conformance |
| Every verifier gives the same answer | §4.6 | "keeper records" dropped from what verifiers hold; the list of binding things ("no keeper record, payment, discharge of a debt, agreement, fork or closing") written as "reading and following the identity MAY rest on it, and nothing else MAY: for every other purpose the answer is unchecked", so that Identity names no other layer's act (to check); "re-homed without audit" → as shown, naming the attempt |
| A verifier that cannot tell answers unknown | §4.6, "A verifier that cannot tell" | "unknown" → unchecked; "void" → not valid under rule 34; "invalid beats unknown (Envelopes rule 30)" → "unless a rule it can apply shows the act invalid"; the scoped key removed; the italics to the record |
| Rule 36 | rule 36 | "disputed acts" → "acts valid only by reliance" |
| Part two's head; section 7 (chain signatures, its checks) | not written | see 5.4 |
| Rules 37 to 39 | rules 37 to 39 | written |
| A succession is declared and confirmed | §4.7 | the chain signature means removed (to check); "a collective's seat", Agreements rule 84, the italics and the stated cost to the record; "home, keeper or auditor" → "home or auditor" |
| Rules 40 to 45 | rules 40 to 45 | "contested" → a fork; rule 42 retitled "A rule changed in a fork waits", "pending" → unchecked, naming the fork; rule 44's stated cost to the record |
| Conflicting receipts 1 to 3 | §4.8 | "receipt" → home receipt; "void" → not valid; the italics to the record |
| Rules 46 to 52 | rules 46 to 52 | rule 49 retitled "One objection undoes it", "voids" → "makes … not valid"; rule 52 marked client conformance; the italics and stated costs to the record |
| The homeless procedure 1 to 5 | §4.9 | written; the italics to the record |
| Objection and absence statement checks | §4.9 | "voided by its signer's rotation" → "its signer's rotation left out"; "voids nothing" → "undoes nothing"; the clock sentence gone, the act-id sentence kept as a rule's reason |
| Rule 53 | rule 53 | the collective's sentence removed; "voided" → "made not valid" |
| Escape with both keys; the escape endorsement | §4.10 | the collective paragraph removed; the chain signature's binding exception removed; "contested" → a fork; "abandoned" made a bold term |
| Finality; rules 54, 55; Re-homed without audit | §4.11 | "void" → not valid; "no keeper record, payment, …" → "for every purpose but reading and following … unchecked"; "shown as 're-homed without audit'" → "answered as shown, naming the attempt"; the italics and stated costs to the record |
| Rule 56; Log summaries and audits 1 to 3; Inclusion proofs travel | §4.12 | "contested" → a fork; "voided by the auditor's rotation" → "the auditor's rotation left out"; the client sentence of "Inclusion proofs travel" marked client conformance; the italics to the record |
| Part three: encoding, formats, Written for people, the envelope, objects table, shared parts, types, each format | §3 | "MICS" → "the core"; "every MIR" → "every part"; "invalid" for a map outside its format → not an act of that layer (the frame, §2); the tags list kept to Identity's two, each other part naming its own (to check); `MOR/law/leftover` gone (draft 26 has it nowhere); "Development rule 26" and `IDENTITY` → the frame's §9; the collective's two optional fields made required; type 16 and the chain signature format out; "Receipt" → "Home receipt"; the `mid` and `mact` glosses shortened; the example address gone; "signing words stay words" not written; "unknown" → unchecked; "Envelopes rule n" → "waits on Envelopes" |
| Part four: tasks | §5 | the three tasks in the frame's table form; "the hash of the module" → "the fingerprint of the Module"; the bridges sentence (grants) and the collective paragraph removed; the cMIP's answer words kept apart as the frame keeps the rail's (to check) |
| Reasoning; Parameters; Freeze scenarios | 5.3, §6, 5.8 | the record; §6; walked below |

### 5.6 The words given in the frame's list

Each of draft 16's answer words, with the frame's word (§5 of the frame) that now says it, and the rule it rests on. None changes what a rule decides; the report's "What needs a choice" lists the three the MOR lead is asked to read.

| Draft 16 | In the part | Where | Why it says the same |
| --- | --- | --- | --- |
| valid | **valid** | everywhere | the frame's word |
| invalid, where the act's own bytes and the acts it names fix the failure (the encoding, the formats' values, the schemes' lengths, a signature that fails, a genesis or rotation that fails its checks, a key in a signature that is not the one its binding set, a witness act with `objects`, a routes act of version 0) | **invalid** | §2, "The answers"; each check | the frame's invalid: "the act itself shows it: no act the verifier does not hold could make it count" |
| invalid, where the chain's state as held decides (an act bound to a rotation that does not count because another counts there; an act bound to a homeless rotation an objection undid) | **not valid**, naming the rule and the act it rests on | everyday check 2; "A fork of the identity chain"; "Re-homed without audit" | the frame's invalid is never given where an act not held could change the answer; a conflicting home receipt, or an objection, could; the frame's not valid is "that check's answer where the act does not pass", and is not invalid |
| a map outside its format ("makes the act invalid") | **not an Identity act** | §3, "Formats" | the frame's §2 and §5, F1's eight, 2 |
| void (a rotation's judgement; an objection's) | **not valid**, naming the rotation or the objection | rules 34, 49, 55; receipt check 5; "Which rotation counts" 2 | the act does not pass the rule as the acts held stand, and acts not held (an acknowledgement, a later objection's undoing) could change it: the frame's not valid |
| not counting (a rotation that passes its checks and loses at the home rule) | **not valid**, naming the rotation that counts | §4.5, "A fork of the identity chain" | as void: revisable, not fixed by bytes |
| disputed (void but relied on: "valid and shown as disputed") | **valid**, every answer about it naming rule 34: "valid by reliance" | §2, "The answers"; rule 34; "Which value counts"; receipt check 5; rule 36 | the answer was valid in draft 16 too; what "disputed" added, that the act counts for no latest-value choice and is shown with what relied on it, is carried by the rule the answer names, which the frame requires of every answer; "relied on, set aside" is not used, the frame giving it to Agreements' part and draft 26 saying it "is not Identity's 'disputed'" |
| pending (an act bound to a rotation that does not count yet; a rotation whose receipts are short of the rule; a position where none counts yet) | **unchecked**, naming the rotation and the home receipts lacking | everyday check 2; rule 28; rule 34; rule 42; "What stops a chain" | the verifier lacks acts a rule needs (the home receipts); "a missing act never becomes a yes, and never a no" |
| unknown (a scheme not implemented; an act not held; a line below a kept tip not rebuilt; a chain not resolved; a link nobody can fetch) | **unchecked**, naming what is lacking | rule 9; the checks on every act 4; rotation check 7; §4.6, "A verifier that cannot tell"; rule 17 | the frame's unchecked, in its own words ("a cMIP named by fingerprint, an act named in a field that it does not hold, or the answer of a relay a rule names") |
| cannot tell (a position where evidence the verifier cannot judge would change which rotation counts) | **unchecked**, the reason "evidence that cannot be judged" | "What stops a chain"; §4.6 | as unknown; the reason is stated, as the frame asks of every answer |
| scoped | not written | — | gone with the grant |
| contested (a position, a rotation, routes) | **fork**: of the identity chain, which the home rule resolves, or nothing resolves (rule 4) but the escape; of the routes chain, which the owner resolves by rotating | rule 4; "Which rotation counts" 2; §4.5, "A fork of the identity chain"; rules 40, 42, 44; "Which value counts" 3 | two acts naming the same predecessor, neither replacing the other, is the frame's fork; a contested position is exactly two rotations at one position that the home rule has not resolved; what resolves it is this part's to say (the frame, §2) |
| contesting (a receipt voided by its operator's rotation that another acknowledged) | "shown against that chain position, and decides nothing" | receipt check 6 | it decided nothing in draft 16 either; no answer word is needed for what decides nothing |
| re-homed without audit (an answer resting on the verifier's own failed attempt) | **as shown**, naming the attempt; **unchecked** for every purpose but reading and following | §4.6; §4.11 | the frame's as shown is "naming what the answer rests on"; its unchecked covers "the answer of a relay a rule names, which cannot be reached" |
| final, provisional, gone, proven dishonest, abandoned, counts, conflict | kept as terms, in bold | §2 | none is an answer: each is a state a rule reads, and the answer about the act is one of the frame's words |
| the seven reasons a chain stops | kept, three renamed | "What stops a chain" | reasons, not answers; "the genesis unknown" → "the genesis unchecked", "pending" → "none counts yet", "cannot tell" → "evidence that cannot be judged", "contested" → "a fork" |
| the cMIPs' words in tasks 1 and 3 (valid, invalid, pending, unknown) | kept as the cMIP's, apart from the core's | §5 | as the frame keeps the rail's four words (its §5): "They are the Module's words about the proof, kept apart from the core's"; to check |

### 5.7 The part's words

Bold terms new in the part, each with whose it is: genesis, owner, signing key, chain key, identity chain, position, rotation, sequence, everyday act, binding, kept tip, kept ancestry, disowned, home, address hint, operator, self-hosted home, self-hosted identity, home rule, authoritative, threshold, log summary, auditor, audit, cosigned, counts, route, outbox, inbox, name, link, link claim, link confirmation, link termination, declaration, declarations slot, end, homeless rotation, gone, objection, absence statement, closure, escape endorsement, final, provisional, proven dishonest, abandoned, conflict, inclusion proof, consistency proof: all draft 16's, in its words, save **home receipt** (draft 16's "receipt", qualified because the frame defines **receipt** as Money's; to check) and **end** (the MOR lead's name for the declaration, at I4, replacing I3's **transfer**; to check). No word the frame defines is defined again: the part uses the frame's act, signer, identity, act id, fingerprint, scheme, specification, type, public act, private act, knot, fork, client, client conformance, relay, Module, cMIP, task, canonical text, and the answers.

**Human words used as core terms**, for the standing check ("please, use my language, it was precise for a reason, to avoid falling in traps..."): home, owner, operator, auditor, escape, abandoned, gone, dishonest, conflict, disowned, homeless, closure, objection, absence (draft 16's, every one; "home" is in the ledger in his words); "end" (his, 11 December: "It”s really an end to the identity on MOR1."), which replaces "transfer" (5.12); "receipt" (his, of homes, 28 November: "the question shrinks to a receipt", the lead's words in his exchange); "the ground" (his, the frame's). "Thief", "accomplice", "censor", "journalist" are not written in the part.

**Words that are not his**, for him to read (brought current at I4): **home receipt**, draft 16's "receipt" qualified because the frame's **receipt** is Money's, a qualified name and not a new word (the answers to I1, 4); **end**, as the name of the declaration, the MOR lead's, to check (the answers to I3, 1), his word "end" made a name; "the holder", in "where the holder continues", the lead's (the same); **version**, draft 16's word for the routes counter (type 3, field 0), kept as a counter of new acts though "version" left Agreements (the answers to I1, 8); **taken**, of a client, in the frame's §3 and §7 sentences, the client audit's word in the lead's sentences (F4, F15, to check). "Kept separately, for safety" and "single use", in the part's two-keys sentence, are his (the ledger, 11 December); "has no place in a client", there and in rule 32, is the lead's wording of his "storing it in a client makes no sense" (the answers to I2, I2's 1); "included commentary" is his (the ledger, "Specs, included commentary, additional commentary"); `protocol-id` is the scribe's, a format's name (5.11).

### 5.8 The scenarios draft 16 carried, walked on the part

Draft 16's 31 freeze-scenario bullets (suite v37's numbers), each walked on the part: still applies, with the rule it exercises; or gone, with his line.

1. Genesis, homes and routes, including an inbox route: rule 1, the genesis format, the routes format. Applies.
2. Rotation by chain key, delivered at the home; pending until the home rule is met: rules 27, 28; the answer is unchecked, naming the home receipts lacking. Applies, the word changed.
3. Receipts naming real acts; a forged receipt changes nothing; conflicts only between genuine rotations; dishonesty bound to a position: home receipt check 1, rules 44, 45. Applies.
4. Competing rotation: first held by the homes that count wins; home acceptance policies; the lost device with a backed-up signing seed: rules 30, 24, 25, 32, 40. Applies.
5. Home rules: authoritative, majority, majority by default; self-hosted default: rule 2. Applies.
6. Self-hosted identity rotating with no receipt; the stated cost: rule 4, rule 28's last sentence; the cost in the rule. Applies.
7. Identity chain of key events; rotation keeps the named acts' ancestry in each sequence; excluded or disowned acts void, or disputed if acknowledged or recorded; later genuine acts kept: rules 33, 34, 35; not valid, or valid by reliance where acknowledged; "recorded" (the keeper) gone. Applies, less the keeper.
8. Routine rotation keeps unacknowledged history: rule 33. Applies.
9. A witness act keeps a disowned post visible as disputed; a like-style reaction carrying `acks` keeps nothing, being invalid: rule 10, rule 34 (valid by reliance); the reaction's invalidity is Envelopes' (which acts may carry `acks`; waits on Envelopes). Applies.
10. Audit requirement dropped by the rotation that drops it: rule 56. Applies.
11. Closure by rotation; a stolen operator key cannot close a home: rule 50, rotation check 6, rule 6. Applies.
12. Homeless rotation: closure, objection, auditor absence statements judged by the auditors in force before it, the vanished home's audited history proved by the proofs the owner carried; receipts from the new homes; final once the next rotation counts, yet still beaten by a rotation the old homes held; re-homed without audit never final by the next rotation, a censored reader, a thief's second rotation voided with the first: the homeless procedure, rules 49, 54, 55, "Inclusion proofs travel". Applies, "voided" read as not valid.
13. Escape with both keys past a hostile home, including after a refused normal rotation: rule 53, §4.10, rule 29's second exception. Applies.
14. An escape abandoning a rotation: the acts bound to it judged as rule 34 judges an act outside a kept ancestry, disputed where relied on; a sale its chain signature placed standing once complete (3.9ak): the first half applies (everyday check 2, §4.10); the second half is gone with the chain signature and Agreements' sale ("That is gone"; "Nothing is ever updated, it’s new acts.").
15. A receipt that counted keeps counting after its operator's closing rotation keeps nothing; an audited owner's position contested by a rival dropping the audit, never the thief's outright (5.7c, 5.7d): home receipt checks 4 and 5. Applies, "contested" read as a fork.
16. A succession confirmed by a chain signature, a collective's so (5.8b): gone with the collective and the chain signature (5.4).
17. Several unlinked identities; linking signed by both, ended by either; public or encrypted: rules 14, 15, 17. Applies.
18. Succession: rules 37 to 39, §4.7. Applies, by two means of confirmation.
19. Linking an outside identifier; signing in after a rotation: the link claim's proof, task 3, rule 33. Applies.
20. Rotation to a signing key of a new scheme; unknown to a client without it (8): rule 9, the scheme table; unchecked. Applies, the word changed.
21. Two identities on disjoint relays reaching each other through homes and routes: rule 12. Applies.
22. A collective's genesis …; an everyday act signed as the collective, invalid; a genesis declaring no signing key and no Agreements declaration, invalid (3): gone ("That is gone. It was replaced by the concept of agreement as a party"). What remains of it is the format itself: a genesis without field 0 is not an Identity act.
23. An act signed with a person's grant key: scoped under Identity, judged by Agreements; … unknown or not the grantor's (3): gone ("Agreed. Grants can be built with safer mechanics elsewhere").
24. A chain signature: pending until its home receipts it; … a spent chain key revealed again never counting (3.9aa): gone with the chain signature (5.4); "a spent chain key revealed again never counting" survives for rotations in rule 30 and "Which rotation counts".
25. Evidence voided by its signer's rotation: an objection signed with a stolen operator key and witnessed by an accomplice, disowned by the operator's rotation, voids nothing, and the exit counts; a cosignature of a forged log summary disowned by the auditor protects no receipt; a witness act disowned by its signer keeps no post disputed (5.7e): "Evidence counts only while its signer's chain keeps it"; the objection checks 1; log summaries and audits 3. Applies.
26. An objection signed with a stolen operator key, before the operator rotates: the homeless rotation voided, the stated cost; the owner holding both keys leaves at once by the escape (5.7e): rules 49, 53. Applies; the cost is in the record.
27. A position contested at a self-hosted home: a thief's rotation and the owner's served at one position; contested, nobody wins; the air-gapped Module signs the owner's escape only on the competing rotation's bytes; the escape counts (5.7f): rule 4, rule 29's client conformance, §4.10. Applies, "contested" read as a fork nothing resolves.
28. A rotation invalid for a home rule left in place that no longer fits, and the owner's next signature with the same chain key; the Module signs it only on the identity chain checked offline (5.7g): rotation check 5, rule 29's last paragraph. Applies.
29. A reader holding the rotation and the kept tip but not the whole line: the first post unknown, never void, until the line arrives; a scoped act whose binding is not held, unknown, never invalid (5.5c): the first half applies (rotation check 7, "A verifier that cannot tell"; unchecked); the second half is gone with the grant.
30. An identity born under a signing scheme a client lacks: its rotation the client can verify, and every act under it, unknown, never invalid; … the chain's resolution stops at the genesis unknown (8.4): rule 9, "What stops a chain" (the genesis unchecked). Applies, the word changed.
31. A succession declared to the journalist by a stranger's rotation: shown as declared, never followed, since the successor has not confirmed it: §4.7, "Clients show a declared succession as declared until it is confirmed, and follow it only confirmed." Applies.

Counted: 31 bullets; 24 apply whole, 3 apply in part (7, 14, 29), 4 are gone (16, 22, 23, 24, the last clause of 24 kept), each gone one with his line above.

### 5.9 The frame's twelve

Listed in the report ("The frame's twelve"); the companion's §2 entries for those lines are read with the part now written: "One signer" (Identity), "How an act is signed" (two lines corrected, one word given: unchecked), "How an act is written" (the encoding is the part's §3), "The signer's line" (Identity's half confirmed), §5's last bullet (Identity's words given), the three tasks, "Written for people", the relay and homes.

### 5.10 The second pass, I2

*The scribe's session I2, 11 December 2026: one pass placing answers already given. Each change with its answer and its source; nothing in it is a decision.*

| # | Change in `MIR.md` | Answer | Source |
| --- | --- | --- | --- |
| 1 | §2, "Valid by reliance": "(to check: the report)" gone; ""relied on, set aside" stays Agreements' own (the frame, §5)" added | valid, every answer naming rule 34; "relied on, set aside" Agreements' own | the answers to I1, 1 |
| 2 | none: §2's "Not valid" already says it | not valid where an act not yet held could change the answer, by the frame's gloss | the answers to I1, 2 |
| 3 | none: §2's "Unchecked", everyday check 2, rule 28 and "What stops a chain" already give each reason | unchecked, each with its reason | the answers to I1, 3 |
| 4 | §2, "Home receipt": ": to check" gone | home receipt kept; it joins the words that are not his (5.7) | the answers to I1, 4 |
| 5 | the type table's note: "16 is not written in this part (the companion, 5.4)"; the paragraph at the end of §4.6 gone; §4.7's parenthesis on draft 16's third means gone. "Chain signature" is in the part 0 times | out; its format kept in 5.4 | his: "If it is not needed, why keep it." (the ledger, 11 December); the answers to I1, 5 |
| 6 | none | "nothing else MAY rest on it" stays, Identity's qualification of its own answer | the answers to I1, 6 |
| 7 | none | the cMIPs' words in tasks 1 and 3 kept apart | the answers to I1, 7 |
| 8 | none; "version" joins the words that are not his (5.7) | kept for the routes counter | the answers to I1, 8 |
| 9 | none; listed in the report for Envelopes' part | a route's stated cost is Envelopes' part | the answers to I1, 9 |
| 10 | none | the tags as written | the answers to I1, 10 |
| 11 | none | no definition of "reading and following the identity" | the answers to I1, 11 |
| 12 | the frame's §4: "(to check at Identity's part)" → "(Identity)"; the frame's §9, the identifier of a relay: "Identity's part names a home by its operator's identity (Identity); the rest is Envelopes' part (waits on Envelopes)" | the two markers changed | the answers to I1, 12 |
| 13 | none | "recovery": nothing to write | the answers to I1, 13 |
| b | §2, after **Chain key**: "There are two keys so that they can be kept separately, for safety: the chain key is single use, and storing it in a client makes no sense." Rule 32 left as it is | why two keys, said where they are introduced | his: "When we introduce the two keys, we need to make it clear that we came up with two keys SO they could be kept SEPARATELY for safety reasons." and "The chain key signature is single use, storing it in a client makes no sense." (the ledger, 11 December); the answers to I1, "For Identity's second pass" |
| c | none: rule 34 as written | an act a thief signed and another relied on stays valid | below |
| d | the frame's §3, after the client-conformance mark: "Such a rule holds only in a client that is not taken; the bytes cannot tell." | F4, the lead's, to check | the client audit, F4; the answers to I1 |
| e | the frame's §7, after "Client conformance: matching": "The check protects the reader of a text another's tool wrote; where one taken client writes the text, its header and the act, they match, and the check sees nothing." | F15, the lead's, to check | the client audit, F15; the answers to I1 |
| head | the part's head: "second draft: the scribe's sessions I1 and I2, 10 and 11 December 2026" | mechanical | |

**What a thief signed and another relied on.** Rule 34 already answers it: an act its signer's rotation left out or disowned, which another identity acknowledged, is valid by reliance, every answer naming the rule. His words: "The key was not kept safe, the vendor did everything right." (the ledger, "Why two keys; a client is published; what a thief signed and another relied on", 11 December). Nothing in the part changes.

**What of the client audit waits, and where** (the answers to I1, "The audit's thirteen for the lead"): the client as its own kind of specification, Development's part; one sentence under the warning at the head of Agreements, that how a theft is settled is in the cMIP the parties chose, Agreements' part; the window in which a taken signing key redirects the flow, beside Money's rules 2 and 3, Money's part; Development rule 12's "cloning", Development's part; a place on an act where a community could hang a link to a published client, Envelopes' and Development's grounds. A route's stated cost (the answers to I1, 9) waits for Envelopes' part.


### 5.11 The third pass, I3

*The scribe's session I3, 11 December 2026: one pass writing three of his decisions and the MOR lead's answers already given. Each change with its decision and its source; nothing in it is a decision. Every reading below is the lead's, to check, but where it quotes him.*

Its sources, beyond those above: the ledger's three entries of 11 December, each read whole, "Specs, included commentary, additional commentary", "Disowning stays in Identity; relying moves to Agreements" and ""Disputed" joins the answers; succession retires from Identity; leaving for another protocol is a transfer"; and **the answers to I2** (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, its section "I2's five … and what Identity's third pass (I3) places", the MOR lead, 11 December 2026, 13:55, pull request 579), items 1 to 8; and, for the frame's §5 last bullet alone, **the answers to T1** (`docs/lead/notes/2026-12-11-answers-text-and-ground-for-envelopes.md`, "T1's eight").

| # | Change in `MIR.md` | Decision or answer | Source |
| --- | --- | --- | --- |
| a1 | rule 32: "A client keeps the signing key, and a separate key Module the chain key, which has no place in a client. They SHOULD come from separate seeds, on separate devices where possible, and both seeds SHOULD be backed up." | rule 32 tightened, against I2's lean | the answers to I2, I2's 1; his: "The chain key signature is single use, storing it in a client makes no sense." (the ledger, "Why two keys; a client is published; what a thief signed and another relied on", 11 December) |
| a2 | rule 34's "unless relied on" out (item c below) | out of Identity | the answers to I2, I2's 2; the ledger's second entry |
| a3 | none | the stranger's five sentences stay | the answers to I2, I2's 3 |
| a4 | the part's head: its sentence on "to check" dropped; "second draft" → "third draft", "I1, I2 and I3"; "What Identity's rules decide is draft 16's" → "…, save where his decisions of 11 December change it (the companion, 5.11)" | dropped; the rest mechanical | the answers to I2, I2's 4 |
| a5 | none | "taken" stays | the answers to I2, I2's 5 |
| b | the frame's §1, a paragraph after its last: "**Included commentary.** A passage marked *included commentary* is, in the words of Nobody, allegedly, "Commentary aimed at ensuring the core is used properly." It makes no rule, and no verifier reads it. All other commentary is outside the MIR."; §2, **Chain key**: "*Included commentary.* Two keys, so that they can be kept separately, for safety: the chain key is single use, and has no place in a client."; the frame's §8: "*Included commentary.*" before the warning | the mark, said once; the two-keys sentence marked and made shorter; the warning marked | his: "It does, I think we can make it a bit more elegant. This is actually commentary rather than specs. Keep it where it is for now, but marked as “included commentary”." and "I think that is the right line. Commentary aimed at ensuring the core is used properly." (the ledger, "Specs, included commentary, additional commentary", 11 December); the answers to I2, 1 |
| c | rule 34: "**Rule 34. Acts left out or disowned are not valid.** If it lies outside the kept ancestry, or within it but disowned, it is **not valid**, every answer about it naming this rule and the rotation." Its acknowledgement clause, "valid by reliance", the acknowledgement's three conditions and its unchecked case out; §2's "Valid by reliance" out; §2's "Not valid": "and nobody relied on" → "(rule 34)"; rule 36 out ("Rule 36 is not written"); everyday check 2: "not valid, or valid by reliance (rule 34) where another identity acknowledged it before the escape" → ": not valid"; "Which value counts": its sentence on acts valid only by reliance out; home receipt check 5: "and is valid by reliance (rule 34)" → "and stays **valid**, every answer naming this check"; home receipt check 6 out; "Evidence counts only while its signer's chain keeps it": "an acknowledgement", "acknowledged or not" and its last sentence out, the paragraph kept; "Every verifier gives the same answer": "acknowledgements" out of what verifiers hold; the objection checks 1 and log summaries 3: "acknowledged or not" out | an act its signer's rotation left out or disowned is not valid, naming the rule and the rotation; what exists only for reliance leaves; the evidence paragraph stays | his: "But, we cannot do without the disown and rely. So, maybe narrowing where rely can be used is the answer."; "Agreed. It”s the only layer that needs it."; "So, the dispute is the agreement and all that follows" (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December); the answers to I2, 2 |
| d | type 15 out of the type table, its format and section; rules 10 and 11 out ("Rules 10 and 11 are not written"); **Witness act** out of §2; §4.3's title "witness" out; the everyday checks "(types 2 to 15)" → "(types 2 to 14)"; the link confirmation's paragraph on confirming a succession (by a witness act among others) out; the type note: "Types 11, 15 and 16 are not defined, and no such number is reused"; §1: "for acknowledgements" out of what Identity reads of Envelopes | the witness act leaves, and its use to confirm anything | his: "Succession is something I did not consider yet for the new structure. I think the way we had it was wrong… an entire identity should not become someone else’s. What can become someone else’s?" and "Feels right, yes" (the ledger, ""Disputed" joins the answers; …", 11 December); the answers to I2, 3 |
| e | rules 37 to 39 and "A succession is declared by the rotation and confirmed by the successor" out ("Rules 37 to 39 are not written"); §4.7 retitled "Transfer", holding "**The transfer.**"; **Succession** and **successor** out of §2; **Transfer** (to check: the MOR lead's name) in §2; the rotation's field 9 out ("Field 9 is not written, and never reused"); the objects table's row "Link confirmation (7), of a succession" out, "the first five rows" → "the first four rows"; "Which value counts": its item 2, Succession, out, items 3 to 5 renumbered 2 to 4, task 2's citation "Which value counts", 4 → 3; the shape `successor` renamed `protocol-id`, the link claim's field 0 written `protocol-id` | succession retires; the transfer stays, as one declaration by the chain key | his: "It feels like most of this should be doable with agreements with a “inheritance” cMIP."; "Yes pls. To me exit from MOR1 into MOR2 is not succession, it’s identity (and more) transfer to a new protocol"; "Feels right, yes" (the ledger, the same entry); the answers to I2, 4 |
| f | §2, **Declaration**: "The parts above define the kinds and what they mean (Money's part)" → "The layers' parts and cMIPs' specifications define the kinds and what they mean"; rule 31's last sentence the same; the genesis format's comment the same | the slot's sentence widened; the format unchanged | the answers to I2, 5 |
| g | the frame's §5: "- **Disputed**: of an act in an agreement that its maker disowned and another party relied on: Agreements' part says when."; its last bullet: "(unknown, pending, void, disputed, scoped)" → "(unknown, pending, void, scoped; and disputed, of an act another's acknowledgement kept, as Identity's draft 16 had it, which is not this list's **disputed**)", the rest of the bullet as T1 left it | **disputed** joins the closed list, for Agreements | his: "Looks like it is needed, only for agreements" (the ledger, ""Disputed" joins the answers; …", 11 December); the answers to I2, 6; the answers to T1 |
| h | none: listed in the report for Agreements' part (item 7), Development's part (item 8) | not written here | the answers to I2, 7 and 8 |

**What left, and on which line of his.** Counted as whole words, case ignored, in draft 16 / in the part at 2cf23c33 / in the part now:

| What left | His line | Count | What went |
| --- | --- | --- | --- |
| **Reliance**: rule 34's "unless another identity acknowledged it", "valid by reliance", rule 36, and the sentences that existed only for them | "Agreed. It”s the only layer that needs it." (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December) | "relied" 14 / 6 / 0; "reliance" 4 / 8 / 0 ("valid by reliance" 6 in the part before); "acknowledg…" 28 / 17 / 0; "disputed" 18 / 1 / 0 | item c above: rule 34's clause and its three conditions and unchecked case; §2's bullet; rule 36; everyday check 2's branch; "Which value counts"'s sentence; home receipt check 6; check 5's wording; three "acknowledged or not"; the evidence paragraph's last sentence and its "an acknowledgement"; "acknowledgements" in "Every verifier gives the same answer"; §1's "for acknowledgements" |
| **The witness act**: type 15, rules 10 and 11, its use to confirm a succession | the same entry and ""Disputed" joins the answers; …" (the lead asked whether the witness act leaves Identity; his answer turned to succession, then "Feels right, yes" to the split that takes it out) | "witness" 22 / 15 / 0 | item d above |
| **Succession**: rules 37 to 39, the confirmation, the rotation's field 9, the word | "I think the way we had it was wrong… an entire identity should not become someone else’s." and "To me exit from MOR1 into MOR2 is not succession, it’s identity (and more) transfer to a new protocol" (the ledger, ""Disputed" joins the answers; …", 11 December) | "succession" 40 / 24 / 0; "successor" 21 / 12 / 0 | item e above |

`acks` stays twice in the part, both in Envelopes' shape (§3, "The envelope": the inside's fields; an identity-chain act's `acks` not read): Envelopes' to keep or drop (the report, "For Envelopes' part").

**The transfer's reading** (the answers to I2, 4; the lead's, to check). A transfer is a declaration (rule 31) under Identity's own specification, `IDENTITY`, of kind 0, its value a `protocol-id`, `[ protocol, identifier ]`, the old successor shape, for a protocol other than MOR: this identity continues on that protocol, as that identifier there. It rides on the chain key, as every declaration does; the latest that counts stands, and a null ends it (rule 31; "Which value counts", 1). It is confirmed as that protocol's link cMIP says (task 3). It ends nothing, and gives no authority. Kind 0 is the scribe's number, the first kind Identity defines (the report, "For the codemeister"). Not written, and reported: whether the same declaration may name another MOR identity (among people, that is an agreement under an inheritance cMIP); old §4.7's client lines (a declared succession shown as declared until confirmed; followed only confirmed; the owner told when the successor has not confirmed), which the answer does not carry; and that task 3 accepts a link claim, not a transfer (the report, "Flaws found").

**What 5.4 recorded, now superseded.** 5.4 kept the witness act because draft 26 §2 rests on it, and rule 34's acknowledgement bullet because draft 26 §2 and Identity rest on it; I3 takes both out by his decisions, and draft 26's lines change at Agreements' part (the report, "For Agreements' part"). 5.4's "`successor` shape … kept, both resting on it" now reads: the shape kept as `protocol-id`, the link claim and the transfer resting on it. 5.6's row "disputed … valid by reliance" is now: not valid, naming rule 34 and the rotation; the frame's **disputed** is Agreements' alone.

**The scenarios of 5.8 that change.** 7: excluded or disowned acts are not valid; "disputed if acknowledged" gone with reliance. 9: gone with the witness act; what is left of it, whether a reaction may carry `acks`, is Envelopes'. 14: the first half reads "not valid" without "disputed where relied on". 16 and 18: gone with succession; 18's case leaving MOR is the transfer. 25: the objection and the cosignature apply; "a witness act disowned by its signer keeps no post disputed" gone. 31: gone with succession.

**The words, brought current** (5.7 above is changed to match): **witness act**, **succession**, **successor** and **valid by reliance** are no longer in the part; **transfer** is new, the MOR lead's name, to check; **included commentary** is his; `protocol-id` is the scribe's name for the shape draft 16 called `successor`, a format's name, not a word of the core; "has no place in a client", in the two-keys sentence and rule 32, is the lead's wording of his "storing it in a client makes no sense" (the answers to I2, I2's 1).


### 5.12 The fourth pass, I4

*The scribe's session I4, 11 December 2026: one small pass on Identity's part alone, writing his decision of 11 December, 19:37 to 19:42, and the MOR lead's reading of it. Each change with its decision and its source; nothing in it is a decision. Every reading below is the lead's, to check, but where it quotes him.*

Its sources, beyond those above: the ledger's entry "The transfer is an end, one way; the pointer while alive is a link" (11 December, 19:37 to 19:42), read whole, and, for the commentary's test alone, "Envelopes' three: a reply's delivery, the layer's name, what a locked bake shows; and when commentary is included" (21:14 to 21:25); and **the answers to I3** (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, its section "I3's four … and what Identity's fourth pass (I4) places", the MOR lead, 11 December 2026, 19:50, pull request 582), items 1 to 4.

**The end's reading, with his lines.** What MOR sees when a holder leaves it is an end: by the chain key, this identity ends on MOR, one way, and it may name where the holder continues, a protocol other than MOR and an identifier there. His: "It”s really an end to the identity on MOR1. That’s all that MOR1 sees, plus a pointer to the other protocol. That makes it two things. Could the second one (the pointer) be useful even while the MOR1 identity is stil “alive”?" and "So, adding the end turns it one way only" (the ledger, "The transfer is an end, one way; the pointer while alive is a link", 11 December). The pointer while the identity lives is the link that already exists (the lead's, in the same exchange: two-way, signed with the signing key, giving no authority, one side of which may be an account on another protocol). One that names MOR has no use: "I don’t see a use for it and we should word the one we keep in a way that does not encourage trying to use it for something else." (the same entry). So the part says what the end is, and nothing of what could be passed, followed or inherited.

| # | Change in `MIR.md` | Decision or answer | Source |
| --- | --- | --- | --- |
| a | §4.7 retitled "The end", "**The transfer.**" replaced by "**The end.**" and "**One way.**" and a sentence "An end gives no authority, and moves nothing."; §2's **Transfer** → **End** (to check: the MOR lead's name); §2's "Not valid": "an act its signer signed after an end (§4.7)" added; everyday check 2: one sentence added (an act bound to the rotation that carries an end that counts, or to a later rotation, not valid, naming §4.7); "Which rotation counts": step 6 added (no position after an end is evaluated; a later rotation not valid, naming §4.7); §1: "and how it ends" | the end, by the chain key, one way; a pointer naming MOR not valid; no authority, nothing moved; "ends nothing" gone | his three lines above; the answers to I3, 1 |
| b | none beyond a: the part says what an end is, its value, when it counts and what follows; it says nothing of what is passed, followed, confirmed or inherited | worded so as not to invite another use | "I don’t see a use for it and we should word the one we keep in a way that does not encourage trying to use it for something else." (the same entry); the answers to I3, 2 |
| c | §4.7, after the rule: "*Included commentary.* An end is not the way to say where else the holder is while the identity lives: that is a link (rule 14). Nor is it a way to pass anything to another person, or out of an agreement: passing anything between people on MOR is an agreement's business, and what the identity owes in agreements stays standing after its end." | two of the lead's clauses written, read against his test; two not (the report, "The commentary against his test") | his test: "no need to repeat what yeh specs say. It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" (the ledger, "Envelopes' three: …", 11 December); the answers to I3, 3 |
| d | §3, "The envelope": "nor are its `acks`, `refs`, …" → "nor are its `refs`, …"; the one `acks` left in the part (E1 had dropped the other) | no act carries `acks` | E1's report, flaw 5; his: "Agreed. It”s the only layer that needs it." (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December) |
| e | none: reported (the report, "What an end does to homes, names, links, the pointer and the vault") | not written | the answers to I3, 4 |
| — | the part's head: "third draft", "I1, I2 and I3" → "fourth draft", "I1 to I4"; "(the companion, 5.11)" → "(the companion, 5.11 and 5.12)" | mechanical | |

**What the transfer was, and why it went.** I3 wrote, at §4.7: "**The transfer.** A transfer is a declaration (rule 31) under this part, `IDENTITY`, of kind 0, whose value is a `protocol-id` (§3): this identity continues on that protocol, as that identifier there. It is made by the chain key, like every declaration; the latest that counts stands, and a null value ends it (rule 31). It is confirmed as that protocol's link cMIP says (task 3). It ends nothing: the identity, its keys, its homes and its acts stand as before. It gives no authority." It read his "it’s identity (and more) transfer to a new protocol" (the ledger, ""Disputed" joins the answers; …", 11 December) as a declaration that leaves the identity standing. He read it otherwise: what MOR sees is an end, plus a pointer (above). The transfer's three parts go each its way: the end stays, one way, where the transfer "ends nothing" and "a null value ends it"; the pointer stays as the end's optional value; the confirmation by task 3 is not written, task 3 accepting a link claim and not a declaration (I3's flaw 1), and the lead's answer that a reader checks the pointer through a link claim to the same identifier (the answers to I3, 2) is a reader's, which the part does not need to say. The shape `protocol-id` stays, the link claim and the end resting on it; kind 0 stays the scribe's number. "Transfer" is no longer a word of the part ("transfer" 0).

**What 5.11 recorded, now superseded.** 5.11's "**The transfer's reading**" is I3's, and stands as the record of that pass; the end replaces it. Its three items reported and not written are answered by the lead (the answers to I3): a declaration naming another MOR identity is not valid (item 1); old §4.7's client lines are not carried (I3's question 3, as leaned); task 3's gap no longer arises, the end asking no confirmation.

**The words, brought current** (5.7 above is changed to match): **transfer** is no longer in the part; **end** is new, as the declaration's name the MOR lead's, to check, from his "an end to the identity on MOR1"; "MOR1" is written "MOR", the MIR naming no version of itself, and a `protocol-id` naming MOR is one whose protocol is `mor`, as §3 writes it; "where the holder continues" is the lead's.


## 6. Text's part

*The scribe's session T1, 11 December 2026. A record of work, not a decision: what left draft 11 and where, why each rule of the part stands, the words given in the frame's list, the four findings of the client audit read against the part, and the scenarios draft 11 carried, walked on the part. No verifier reads this; nothing in it binds.*

The part is `docs/mir/MIR.md`, "Text", after Identity's part. Its sources, by short name:

- **draft 11**: `spec/MIR-text-draft-11.md` on main (175 lines, 3,591 words), the record, read whole and not edited; its rules by number, its sections by name;
- **the ground for Text**: `docs/lead/notes/2026-12-11-ground-for-text.md` (the MOR lead, 11 December 2026): the rule and the three moves, what stays, what the redrafted texts and the frame need; every line the lead's, to check, but where it quotes him;
- **the ground for Identity**: `docs/lead/notes/2026-12-10-ground-for-identity.md`, for how the rule was read for Identity's part; **the answers**: `docs/lead/notes/2026-12-10-answers-mics-audit-and-outbox.md` (F1's eight, F2's seven) and `docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, the latter's last section read only for what this pass must not write;
- **the ledger**: `docs/decisions.md` on main, entries named by heading and date;
- **the audit**: `docs/reviews/fable-mics-audit.md` (pull request 567), rows T1 to T7; **the client audit**: `docs/reviews/fable-compromised-client-audit.md` (pull request 575, not merged), its point 1 and findings F1, F2, F3 and F5, each a finding, not a decision;
- **draft 26** at 3d887056 (pull request 292), its §2, 5.2.2 and 5.2.6; **Money 15** at 6fda2ee4 (pull request 509), its dependencies and its `text` field;
- **the Dubs' stand-in rows** naming Text: DubLaw T1, DubPay T1, DubWeb 18, on Dubsar's main (d6f003f);
- **the core**: `core/src/text.rs` and `core/vectors/README.md`, read for the codemeister's list only.

### 6.1 The rule, and the three moves

His: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" (the ledger, "Ready to truly write", 10 December). Read as for Identity's part (the ground for Text, the lead's, to check): what Text's rules decide is not changed and nothing is added; what served only things that are gone is removed; the rest is said once, in the frame's words. The part is written by those three moves and no fourth. Where a move would have changed what a rule decides, the part keeps the rule and the report names the place.

### 6.2 What was removed, each with his line

Counted in draft 11 as whole words, case ignored.

| Removed | His line | In draft 11 | What went |
| --- | --- | --- | --- |
| **The grant and the grant key**: a text signed with a scoped key naming, as its one object, `[grantor, grant]`; "whether the grant backs it is Agreements' to judge"; the grant among what the protocol speaks in text; "grants" among the acts shown as plain text by default; "a grant" among the acts before which bidirectional controls are shown | "Agreed. Grants can be built with safer mechanics elsewhere" (the ledger, "No one acts in a person's name", 2 December); "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" ("Only agreements are acted for", 1 December) | "grant" 17, "scoped" 1 | rule 14's first case and its Identity rule 8 and Agreements rules 73 and 80; the Purpose's "grants"; rule 6's "and grants" and "a grant"; the reasoning's first pointer; the scenario on a grant key |
| **The collective and a collective's decision**: a text signed for a collective by a member or a grantee naming, as its one object, `[collective, decision]`; the collective as "an identity whose genesis declares no signing key" (Identity rule 1); "whether the signer acts for the collective … is Agreements' to judge"; the verifier that implements Text but not Agreements, answering unknown for one object of either shape | "That is gone. It was replaced by the concept of agreement as a party" (the ledger, "Six layers; the collective is gone from Identity", 10 December) | "collective" 18, "decision" 14 | rule 14's second case, its client-conformance sentence (the latest decision held) and its Agreements rule 58; the bold paragraph after rule 14 and its stated cost (a collective whose decisions are sealed leaves its texts unknown); the reasoning's second pointer and "a collective's log"; the scenario on a text for a collective |
| **The clone and versions of an agreement**: "a clone" among the acts before which bidirectional controls are shown; "each version stays a plain text act" | "Nothing is ever updated, it’s new acts." (the principles; the ledger, "Nothing is updated: new acts", 28 November); "Guarding its end, and forcing the creation of knots used to order stuff" ("No versions: the chain guards the end and forces knots", 28 November); "I laughed… because to me it still always the same question." ("The clone is the new agreement", 27 November) | "clone" 2, "version" (of an agreement or a text) 1; the other 12 are the pinned Unicode version | rule 6's "or a clone"; the chained-texts paragraph's "version" (the paragraph itself is in 6.3) |
| **The two pointers in `objects`**: "A text act belongs to no core chain, save two pointers", the grantee's to its grant and the collective's text to its decision | the two lines above | the paragraph after rule 14 and the reasoning's "A text act is closed" ("its only pointers being the two of rule 14") | what stands is draft 11's own rule without its two exceptions: a Text act carrying `objects` is invalid, "a text act belongs to no chain but its signer's sequence" (rule 14) |
| **Rule 6's list** of what is shown before signing: "agreements, terms and grants"; "terms, a grant or a clone (Agreements)" | the lines above; the frame's §4, an agreement being "one Terms act … and the acts made within it" | the two lists | written "Terms and the acts made within an agreement" and "Terms" (to check: the report, question 1) |
| **The stated cost** beside the collective's case | gone with it | 1 | the one stated cost of draft 11 |
| **Time** | "Yes, the core documents should only state the bare minimum." ("Time is the cMIPs' business", 10 December) | "time" 4, "clock" 0 | all four are "most of the time": the mark's gloss in "How to read this MIR", the four-part plan, Part one's title and its plain summary: the record (6.3). None was a rule, and none is in the part |
| **MICS** | "MICS" retires: "One document, the MIR" (the ledger, 9 December) | "MICS" 1 | "under the MICS's common convention for every specification (Envelopes rule 30)" → "not a Text act (the frame, §2 and §5)" |

### 6.3 What was taken out, and where

To this companion, or left to the record (draft 11 on main), by the bare minimum ("Yes, the text should be just that. Everything else goes into companion documents for the few who might be interested.", the ledger, "Only rules in the hashed text", 24 November; the answers' 15):

- **"How to read this MIR"**, the four-part plan and the mark: the record. The part's head says how it is read.
- **"Words used in this MIR"**: dropped as a glossary (the answers' 12); each word is defined in bold where first used in the part's §2, less the two the frame defines (canonical text, Text act) and "Format", written **text format** (6.7).
- **Part one's plain summary** (*How it runs most of the time*): the record.
- **The locking sentences** of "The text act" ("a public text carries its key, a private one is delivered to its recipients, possibly in a sealed container. A private text looks like any other act to a relay"): the frame's §2 says public and private once; the sealed container and what a relay sees are Envelopes' (waits on Envelopes).
- **Chained texts**: "Chained texts (a co-written document, a collective's log, a thread in one agreed order) are a cMIP's: each version stays a plain text act, and the cMIP carries the chain in a companion act of its own that names it." A statement of what is outside the core, not a rule a verifier applies: here. What it rests on stays in the part: a Text act carries no `objects` (rule 14), so a chain of texts is carried by another act that names them. The audit's T5 reads it "still true"; the collective's log is gone from its examples.
- **Every italic reason** beside a rule: rule 1's "(rules 7 to 12)" pointer; rule 6's "This is a rule for the signer's own client; no verifier can check it, which is why it is conformance and why Agreements' act types are named explicitly" (the frame's §3 says it once; the explicit act types are 6.2's row); "The empty string and bidirectional controls"' "isolates have legitimate uses in mixed-script text"; Part three's "Every client implements this MIR, so every client shows such an act invalid: a text act with no field 0, a byte string in field 0, a field 2, or type 7 under `TEXT` is not a text act anywhere" (walked in 6.9, 6); the Tasks' reasoning on the floor (below).
- **The reasoning** (10 bullets): the record. By title: one form, one hash; one final form; noncharacters and U+FEFF are out; what you sign is what you saw; the rules are fixed, not borrowed (with its one rare edge: a combining mark added to Unicode after the pinned version is treated as unassigned, so two orders of such marks could both pass; every verifier still agrees); no TAB; warnings, not rules, for lookalikes; every client can open text; a text act is closed; formats never lock text away. And the Tasks' reasoning: why the bound is the format's own declared markup, why a floor lies under every declaration ("the format's author writes that declaration, and the bound must hold against the publisher who picks the format"), why banning all punctuation would forbid markup, why a format keeps the order and keeps what it shows readable.
- **"Parameters"**: the pinned Unicode version is the part's §2 (settled, 17.0); "Maximum text length, if any: left to relays' storage policy" is the part's §6; "Language tags: not included; a format or a cMIP can carry them" is a statement of what is outside the core: here.
- **The freeze scenarios**: the record; walked on the part in 6.9.
- **"Dependencies"**: the part's §1 second paragraph; "Every client implements this MIR" is the frame's §3.

### 6.4 What was kept because something rests on it, and what

- **Rule 14's number, and the closed Text act.** Kept, and kept as rule 14 beside the act, because draft 26 cites it ("The words of Terms MUST be a Text act (Text, rule 14)", 5.2.2; "Text, draft 11. The Text act (rule 14)", §2) and Money 15 cites it four times ("the Text act this pointer links to, by act id (Text rule 14)"; the unit "named by the act id of the Text act"). What the rule now says is draft 11's rule without its two exceptions. DubLaw's T1 ("The act's form and id") and DubPay's T1 ("that a Text act is named by its fingerprint and read as signed") rest on the same.
- **The fields a Text act carries** (`to`, `refs`, `hint`; `prev`, position, summary): kept in rule 14 as draft 11 lists them, their shapes Envelopes' (waits on Envelopes); DubWeb's 18 asks "whether a text act still carries `refs`": it does.
- **`for` on a Text act**: the frame's §4 ("Any act but an act of Identity MAY carry `for`") and draft 26's `powers` (a power whose sort is "an act type of another layer, named as a pair", so a text made for an agreement under a power) rest on it. Nothing in draft 11 stands against it: its field list predates `for`, and rule 14's closed `objects` is not `for`. Written in §1 and rule 14; Text answers shown, naming the agreement (the frame, §3).
- **The text format's bound** (what a format may and may not hide): kept whole, as draft 11's one task; Development draft 12's task table cites it ("never what Text's floor protects"), and the frame's table names task 4.
- **Rule 6 as client conformance**: kept, the header resting on it (header 2: "written by a tool into the text an act finds, so that a person can compare an act's lines with that text by eye"; the audit's T6, "still true (the rule)").
- **Rules 9 and 10**: the least form of the words' header rests on them (the frame, §7, item 6: "Every line is canonical text (Text): no tab, no space at the end of a line"); the part says so after rule 13.
- **Rule 1's second paragraph** (invalid whatever else the verifier cannot read): kept, as the frame's §5 says of invalid; Envelopes draft 12's rule 30 ("Invalid beats unknown") is where it came from, and Envelopes' part says what it says of its own.
- **"The only native media"**: kept as draft 11's purpose line, with "grants" gone from its list (the audit's T1).

### 6.5 Draft 11's rules, by number

Rules keep draft 11's numbers in the part, so that draft 26's and Money 15's citations stand. "Written" means written as draft 11 has it, in the frame's words; "changed" says what and why.

| Draft 11 | In the part | Change |
| --- | --- | --- |
| How to read; Purpose; Dependencies; Words used | head; §1; §2 | the plan and the mark to the record; "grants" removed from the Purpose; the glossary folded into §2; "every MIR and cMIP" → "every part and every cMIP" |
| Part one's plain summary | not written | the record |
| Rule 1 | rule 1 | "invalid, not unknown (Envelopes rule 30, 'Invalid beats unknown')" → "invalid, not unchecked (the frame, §5: the act itself shows it)"; "text" → "text field" in the second paragraph |
| Rule 2 | rule 2, §4.3 | written; moved beside the other client rules |
| "The text act" (the paragraph before rule 14) | §3, the type table and "Text act (type 0)" | "an Envelopes MIR act of `type` 0 under the hash of this MIR, written `TEXT`" → the type table and the `TEXT` sentence (the frame's §9); the locking sentences → "public or private as any act is (the frame, §2)"; "an everyday act of its signer (Identity, §2)" added from draft 11's "the everyday fields" |
| Rule 14 | rule 14 | the two cases removed (6.2); "the everyday fields (`prev`, position and running summary, Envelopes rule 13)" → "the fields of the signer's line (the frame, §2)"; `for` added as the frame's §4 gives it; "A verifier that does not yet hold the signer's identity chain … answers unknown" → §2's unchecked, Identity's (the chain named, the decision named and the grant are gone); "a text act belongs to no chain but its signer's sequence" written from the paragraph after it |
| The bold paragraph after rule 14, and its stated cost | not written | gone with the collective (6.2) |
| Chained texts | not written | 6.3 |
| Rule 3 | rule 3 | "format" → "text format" |
| Rule 4 | rule 4 | retitled ("An unknown format" → "A text format the client lacks"); "Format is the only case where an unknown cMIP does not make an act unknown: the text itself is always understood (Envelopes rule 32)" → "A text format the verifier does not implement is lacking for no rule of this part, so it makes nothing unchecked (the frame, §5, rule 4): the text itself is always understood"; "only" not written (the report, question 4) |
| Rule 5 | rule 5 | written |
| Rule 6 | rule 6 | "agreements, terms and grants" → "Terms and the acts made within an agreement (Agreements; to check: the report)"; "terms, a grant or a clone (Agreements)" → "Terms (Agreements)"; the italic reason → "No verifier can check it (the frame, §3)" |
| Part two's head; "The six rules" | §4.1 | the head sentence kept as "The six rules" |
| Rules 7 to 12 | rules 7 to 12 | written; "space characters" and "noncharacters" made bold terms where draft 11 defines them |
| The empty string and bidirectional controls | §4.1, after rule 12 | written as the two rule sentences; the reason to the record |
| Rule 13 | rule 13 | "the verdict, invalid" → "the answer, invalid" |
| Part three: act format | §3, "Text act (type 0)" | "format: the cMIP that gives the text extra meaning" → "the text format: … (task 4)"; "is invalid, under the MICS's common convention for every specification (Envelopes rule 30)" → "are **not a Text act** (the frame, §2 and §5)"; the italic to the record (6.9, 6) |
| Tasks: Text format | §5 | the frame's table form, its one question, what it accepts, what it produces and whom it makes you trust (the question and the trust column are the scribe's words, draft 11 giving neither: the report, question 5); the bound written whole as a paragraph; "the floor" made a bold term where draft 11 first uses it in the rule; "a format" → "a text format"; "conformance, as rule 6" → the client-conformance sentence at the end; the italic reasoning to the record |
| Reasoning; Parameters; Freeze scenarios | 6.3; §2, §6; 6.9 | the record; the pinned version in §2, length bounds in §6, language tags here; walked below |

### 6.6 The words given in the frame's list

Each of draft 11's answer words, with the frame's word (§5 of the frame) that now says it, and the rule it rests on. None changes what a rule decides; none stopped.

| Draft 11 | In the part | Where | Why it says the same |
| --- | --- | --- | --- |
| valid | **valid** | §2; rule 3 ("any valid Text act") | the frame's word |
| invalid, where the act's own bytes show it (a text field that is not canonical; a text act carrying `acks`; one carrying `objects`) | **invalid** | §2; rules 1, 14 | the frame's invalid: "the act itself shows it: no act the verifier does not hold could make it count"; rule 1's "whatever else in the act the verifier cannot read" is the frame's own gloss, invalid never waiting on what is lacking |
| invalid, for a payload outside the format or a type Text does not define ("A text act whose payload is not in this format, or whose type is not 0, is invalid, under the MICS's common convention") | **not a Text act** | §2; §3 | the frame's §2 and §5: bytes that claim a layer's type and fall outside its format, one wording for every layer (F1's eight, 2); Identity's part gave its own the same way ("not an Identity act") |
| unknown (a verifier that does not hold the signer's identity chain, the chain named, the decision named or the grant; a Text-only verifier before one object of either shape) | **unchecked**, Identity's, with its reason: the act the binding names or the signer's chain not held; a scheme not implemented | §2 | the chain named, the decision and the grant are gone with their cases; what remains, the signer's chain, is what Identity's everyday check 2 already answers unchecked of every act; Text's own rules need no cMIP and no act the verifier might lack |
| "not unknown" (rule 1: invalid, not unknown, for a non-canonical text under a specification the verifier does not implement) | "not unchecked" | rule 1 | the frame's invalid is given wherever a rule the verifier can apply shows it, whatever else is lacking (Identity, §2, "Unchecked", says the same of Identity's) |
| "does not make an act unknown" (rule 4: a format not implemented) | "makes nothing unchecked" | rule 4 | the frame's reader rule 4 gives unchecked only "for every answer that depends on" the lacking cMIP; no answer of Text's depends on the text format's output |
| backed, not backed, unknown (Agreements' judgement of a grant key's text); nobody's; "counting for nothing in Agreements" | not written | — | gone with the grant and the collective (6.2) |
| a fork ("never a fork of another MIR's chain"; "a text act naming an agreement's head would read, by Envelopes rule 15 taken literally, as a fork") | **fork**: none of this part's | §2 | a Text act carries no `objects`, so it names no predecessor in any chain (the frame, §2: a fork is "two acts naming the same predecessor"); the frame leaves to each part what a fork means for its acts, and Text's answer is that it has none |

### 6.7 The part's words

Bold terms new in the part, each with whose it is: **text field**, **pinned Unicode version**, **bidirectional controls**, **space characters**, **noncharacters** (draft 11's, in its words, the last two made bold where draft 11 defines them in rules 10 and 11); **text format** (draft 11's "Format", qualified because the frame uses "format" for the byte form of an act, "Every map a format defines is closed", and names the task "Text format"; to check); **floor** (draft 11's word in the task's rule and reasoning, and Development draft 12's, "what Text's floor protects"; to check). No word the frame or Identity's part defines is defined again: the part uses the frame's canonical text, Text act, act, signer, identity, act id, fingerprint, scheme, specification, type, public act, private act, knot, fork, client, client conformance, cMIP, task, socket, `for`, agreement, Terms, root, and the answers; and Identity's everyday act, sequence, signing key, binding.

**Human words used as core terms**, for the standing check ("please, use my language, it was precise for a reason, to avoid falling in traps..."): "plain text" (draft 11's, undefined there and here: 6.8, F5); "lookalike characters" (draft 11's, rule 5); "markup" (draft 11's, the task); "floor" (draft 11's); "warning" (draft 11's rule 5, and his word in the frame's §8); "media" ("the only native media", draft 11's purpose); "the floor forbids", "refusing the document" (draft 11's). "Relying", in rule 1 ("they MUST before relying on it"), is draft 11's plain word, not Identity's rule 34 nor Agreements' (the report, question 6). "Thief", "accomplice", "censor" are not written. Of his words, the part quotes none directly: "the words of Terms" (§1) and "Text act" are the frame's, written from his "Link to text. Text being the universal layer".

**Words that are not his**, for him to read: **text format** (the frame's task name, for draft 11's "Format"); **floor** (draft 11's and Development's, not in the ledger); "Text act" written with a capital T throughout, as the frame bolds it, where draft 11 wrote "text act"; the task's one question ("How is this text displayed?") and its trust column (the scribe's words, the report, question 5).

### 6.8 The client audit's four, read against the part

The client audit (pull request 575) found, in its point 1, that the texts bound what a rendering shows and never what it does. Its four findings that touch Text are read here against the part as written; the lead's answer is no new core line, "plain text" being for a Dubsar document; nothing in the part changes for them. For each: whether anything in the part as written would mislead a careful reader into "render this".

- **F1. A rendering is bounded in what it shows, never in what it does.** The part says, of the text format, "produces a rendering for display", "may change how text looks", what it may hide, that it adds no text, keeps the order and hides nothing by styling (§5). No sentence of the part says a rendering fetches, embeds, follows or runs anything, and none says it does not. A careful reader of "how text looks" and "displayed" reads display, not action; the silence the audit found stands as it found it. Nothing in the part invites "render this" beyond showing characters; nothing forbids more. No rule changed.
- **F2. Address-shaped text is where a client looks, and the texts stop at looking.** The part's one address-shaped field is `refs`, "the acts or web resources it responds to or mentions" (rule 14), whose shape is Envelopes' (waits on Envelopes). "Mentions" says look, not follow; the part says nothing of what a client does with what it finds there. Nothing in the part misleads into following; the finding is Envelopes' and a Dubsar document's.
- **F3. Strings authored by third parties are shown with no bound.** A Text act's whole text is such a string. The part's own answer to the class is rules 3 to 6 (plain text always; the warnings on lookalikes and invisible characters; what you sign is what you saw) and the task's bound on what a format may hide: a reader is told the text may lie by lookalikes and invisible characters (rule 5) and that the bytes' order is what is shown. Nothing in the part presents a Text act's words as anything but its signer's words. No rule changed.
- **F5. "Plain text" is never defined.** The part uses "plain text" in rules 3, 4 and 6 and in the task, undefined, as draft 11 did; the ground asks that it not be defined here. A careful reader has rule 6's "character for character" and the task's "the characters it does not hide in the order of the bytes" beside it, and reads plain text as the characters themselves, shown; whether that rules out a rendering that does more is not said. The definition is for a Dubsar document for client builders, as the lead answered.

### 6.9 The scenarios draft 11 carried, walked on the part

Draft 11's 10 freeze-scenario bullets (suite v37's numbers), each walked on the part: still applies, with the rule it exercises; or gone, with his line.

1. Text universal across sub-networks (scenario 5): rules 3 and 4; the frame's §3 (every client implements Text). Applies.
2. Canonical text in every act (all scenarios): rule 1. Applies.
3. A text act with a format the receiving client lacks, displayed as plain text (scenario 5): rule 4. Applies.
4. Terms containing a bidirectional override, shown with the control visible before signing (scenario 1): rule 6. Applies to the signing of the Terms act; but the words of Terms are now a Text act named by `body`, signed before the Terms (draft 26, 5.2.2), and rule 6 speaks of the text of the act being signed: the report's flaw 1.
5. A formatted text act whose rendering hides only markup, adds nothing, and shows the rest in the order of the bytes (scenario 5): the task's bound (§5). Applies.
6. A text act with no field 0, with a field 0 that is not a text string, with a field 2, and one of a type Text does not define: invalid in every client: not a Text act in every client (§3). Applies, the word changed.
7. A text act carrying `objects` outside rule 14's two cases, invalid at every verifier, and never a fork of another MIR's chain; one carrying `acks`, invalid: rule 14, now any `objects`. Applies, widened by the removal.
8. A text for a collective, signed by a member with their own key, carrying as its one object `[collective, decision]`: gone ("That is gone. It was replaced by the concept of agreement as a party"). What remains of it is rule 14 itself: such a text carries `objects`, and is invalid.
9. A text act signed with a grant key, carrying as its one object `[grantor, grant]`: gone ("Agreed. Grants can be built with safer mechanics elsewhere"). What remains of it is the same: invalid under rule 14.
10. A cMIP act a client does not implement, carrying a text that is not canonical: invalid, not unknown: rule 1; invalid, not unchecked. Applies, the word changed.

Counted: 10 bullets; 7 apply whole (3 with the word changed or the case widened: 6, 7, 10), 1 applies with a seam named (4), 2 are gone (8, 9), each with his line.

### 6.10 The frame's four

Listed in the report ("The frame's four"); the companion's §2 entries for those lines are read with the part now written: §2's "How an act is written" (canonical text: confirmed, "(Text)"); §4's `text` line (the Text act: corrected, "an act of Text, type 0, whose payload carries one canonical text, which any client can show (Text)", since the payload is a map carrying the text and, optionally, its format); §6's task table (task 4: confirmed); §5's last bullet (Text's words given: "Identity's and Text's parts give their answers in this list's words"). The frame's §4 "(to check)" on Identity's and Text's acts needing no text link is not one of the four and was not touched: the part confirms Text's half (§1, "a Text act itself finds no text").

### 6.11 Citations to change

- **Draft 26** (at 3d887056): §2, "Text, draft 11. The Text act (rule 14), which carries the words of Terms" → Text's part, rule 14 (the number stands). 5.2.2 and 5.2.6: "(Text, rule 14)" stands. 5.2.2's and 5.2.6's "A Text act invalid under Text's own grammar rules is no Text act here": Text now gives two words, **invalid** (rule 1, rule 14) and **not a Text act** (§3); at Agreements' part, the sentence says which it means, or both. "Grammar rules" is draft 26's word for its own rules; Text's part says "validity rules".
- **Money 15** (at 6fda2ee4): "Text, draft 11" → Text's part; "(Text rule 14)", four times → stands; "The message is a text act like any other: it is no Money act" (the nowhere-to-pay note) → stands, "Text act".
- **The Dubs**: DubWeb 18's `Text, text` → `Text, Text act` (the part's §3, C3); DubLaw T1 and DubPay T1 rest on §3 and the frame's §2, nothing to change.

## 7. Envelopes' part

*The scribe's session E1, 11 December 2026. A record of work, not a decision: what left draft 12 and where, why each rule of the part stands, the one addition and its form, the words given in the frame's list, the three checks, the waiting lines, and the scenarios draft 12 carried, walked on the part. No verifier reads this; nothing in it binds.*

The part is `docs/mir/MIR.md`, "Envelopes", after Text's part. Its sources, by short name:

- **draft 12**: `spec/MIR-envelopes-draft-12.md` on main (545 lines, 10,075 words), the record, read whole and not edited; its rules by number, its sections by number and name, its format steps by name ("How it fits together", "Opening", "Addressing");
- **the ground for Envelopes**: `docs/lead/notes/2026-12-11-answers-text-and-ground-for-envelopes.md` (the MOR lead, 11 December 2026, pull request 580), its "What leaves", "Anchoring", "Relays", "Left as it is" and "The three checks"; every line the lead's, to check, but where it quotes him;
- **the grounds before it**: `docs/lead/notes/2026-12-10-ground-for-identity.md` and `2026-12-11-ground-for-text.md`, for how the rule was read for the parts before; **the answers**: `docs/lead/notes/2026-12-10-answers-mics-audit-and-outbox.md` (answers 5, 6, 11 and 13; the outbox's 1 to 4; F1's eight, 2 and 3; F2's seven) and `2026-12-11-answers-identity-and-client-audit.md` (I1's 9, a route's stated cost, given to this part; I3's item 3, the `acks` the Identity part waited on; the I4 plan, read only for what this pass must not write);
- **the ledger**: `docs/decisions.md` on main, entries named by heading and date, each read whole;
- **the audit**: `docs/reviews/fable-mics-audit.md` (pull request 567), rows E1 to E17 and the rows of other letters that name Envelopes; **the client audit**: `docs/reviews/fable-compromised-client-audit.md` (pull request 575, not merged), its findings F1, F2, F9 and F16 and its point 4; **the outbox research** (pull request 566, not merged), its questions 2 and 3 and rows B3 to B20; each a finding, not a decision;
- **draft 26** at 3d887056 (`docs/agreements-from-scratch/draft-26.md`), its §2 and every line naming Envelopes, `prev`, `acks`, a keeper or an anchoring; **Money 15** at 6fda2ee4 (`docs/money-redraft/MIR-money-draft-15.md`), its dependencies and every line citing an Envelopes rule;
- **header 2**: `docs/header/header-section-draft-2.md` at e60cc942 (pull request 433), its Envelopes lines V1 to V5, its routes table and its "No line";
- **Development draft 12**: `spec/MIR-development-draft-12.md`, its task table (5 and 11) and rule 22;
- **the Dubs' stand-in rows** naming Envelopes: DubLaw I2, V1, V2, V3; DubPay Mo5, Mo7, E1, E2, I1; DubWeb 4, 5, 11, 12, 13, on Dubsar's main (d6f003f);
- **the core**: `core/src/act.rs` and `core/src/envelopes.rs`, read for the codemeister's list only (the inside's keys 0 to 10, the type constants 0 to 5, the tags).

### 7.1 The rule, the three moves and the one addition

His: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" (the ledger, "Ready to truly write", 10 December). Read as for Identity's and Text's parts (the ground for Envelopes, the lead's, to check): what Envelopes' rules decide is not changed; what served only things that are gone is removed; the reasoning, the examples and the scenarios go to this companion, and the commentary aimed at ensuring the core is used properly stays in the part, marked *included commentary*, by his line: "I think that is the right line. Commentary aimed at ensuring the core is used properly." (the ledger, "Specs, included commentary, additional commentary", 11 December); the rest is said once, in the frame's words. One addition, and no other: the field by which an act of this part finds its text, which the frame's §4 requires of every act but Identity's and Text's, given its form (7.4, "The link"). Where a move would have changed what a rule decides, the part keeps the rule and the report names the place.

### 7.2 What was removed, each with his line

Counted in draft 12 as whole words, case ignored. The ground for Envelopes counted "clock" 4 and "time" 8, and the collective 7 mentions; the counts below are over the whole of draft 12, its reasoning, tasks, formats and scenarios included.

| Removed | His line | In draft 12 | What went |
| --- | --- | --- | --- |
| **The vow** (type 5): section 9 whole; its format ("Vow (type 5)"); its row of the type table; "A stream that needs a name before it ends takes a vow's"; the Purpose's "vows" | "Yes, it is not an envelope. It’s agreement for a specific case. It’s a cMIP. But, we keep the contest, and we apply it to all agreements" (the ledger, "The header's lines, one by one", 29 November, 10:36 to 10:38; the ground cites the entry rightly; the prompt for this session cites the line under "How many keepers are needed", where it is not: the report, "Flaws found") | "vow" 8 | type 5 is "not written in this part" and its number never reused (§3, the type table); what the contest is, and that it applies to every agreement, is Agreements' part's |
| **The collective**: "a collective is sealed to by sealing to each of its members, or by publicity; no act is sealed to a collective's own key" (section 3, with its Agreements rule 57); the outside's `to` for a collective's act and its key delivery (Agreements rules 57 and 60); the collective's two chains under rule 14 (Agreements rule 58); "A bake an act of a collective made … is the collective's, its uploader the collective … a Money-only wallet shows its uploader unknown" (rule 23); "places a member's signature on a collective's line" (rules 17 and 18, the reasoning); the vow's "one entry beside any a collective's chain needs" | "That is gone. It was replaced by the concept of agreement as a party" (the ledger, "Six layers; the collective is gone from Identity", 10 December) | "collective" 14 | every sentence named; rule 14 keeps its own reading of several entries (a merge, or two objects) without the collective's example; rule 23 keeps its own sentence without the collective's bake |
| **The grant and the scoped key**: "Key release may be delegated to a service through a grant (Agreements)" (section 3); the outside's binding "for a scoped key, the act installing it (Identity rule 8)" | "Agreed. Grants can be built with safer mechanics elsewhere" (the ledger, "No one acts in a person's name", 2 December) | "grant" 1, "scoped" 1 | both sentences; the binding's comment reads "the identity-chain act that bound the signing key (Identity, §2)" |
| **The keeper's record**: "or a keeper recorded it" (rule 18's commentary, among what keeps a post visible as disputed) | the audit's finding, through the ledger: "A line of Identity's rule 34 leans on a keeper's record that draft 26 no longer has" (the ledger, "The post-quantum door", 6 December, the research's finding, to check); gone with reliance (the next row) | "keeper" 1 (rule 26's "keepers", a relay's role, stays) | the sentence; a keeper stands only as a relay in a role Agreements' part gives (§2, "Relays"; rule 26) |
| **Acknowledgement as reliance**: section 6's rules 17, 18 and 19; the field `acks` (inside key 7); "Acknowledgement" in the words; the witness act (Identity type 15) wherever named; "disputed, not void"; the negotiation messages' paragraph (Agreements rule 52, type 18); the reasoning's "Acknowledgements are cheap, on purpose, and never stand alone" and "A like is never an acknowledgement"; the scenario "A text act carrying `acks` is invalid; a reaction under a cMIP carrying `acks` is invalid; a witness act keeps a disowned post visible as disputed; a buyer's claim does the same for a bake"; rule 30's "its acknowledgements" and "a text act signed under a scheme the verifier lacks that carries `acks`" | "Let,s be honest, this is truly a problem with agreements because they are the only acts that create obligations." and "Agreed. It”s the only layer that needs it." (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December); I3's item 3 (the answers, 11 December) | "acks" 10, "witness" 6, "disputed" 2 | checked first, as the ground asks: neither draft 26 at 3d887056 nor Money 15 at 6fda2ee4 carries or reads `acks` (the grep's hits in draft 26 are "lacks"; Money 15 has none), so `acks`, rules 17, 18 and 19 leave: "Rules 17, 18 and 19 are not written" (§4.6); "Inside key 7 is not written, and never reused" (§3). What reliance now is, is Agreements' part's |
| **Section 13's seller sentence**: "a seller who delivered a bought key into that window did nothing wrong, and still owes the buyer a new delivery once the owner has rotated, since the buyer paid and did not receive (Agreements)" | the ground for Envelopes: "Agreements' and its cMIP's; out. The window itself stays, as a stated cost" (the lead's, to check); his line under it: "Yes, the core documents should only state the bare minimum." | 1 | the sentence; the window stays as included commentary (§4.12) |
| **Clock**: "without a clock" (the Purpose); rule 16's title "Order without a clock"; the anchoring task's "a point on a named clock", "the clocks are Modules under it", "On a clock that counts blocks, the point is the block", "A clock's own data (a chain's headers)", "Bitcoin, a timestamp service"; the reasoning's "Order without a clock" and "MOR has no clock, but anchoring to one is a task" | "No such thing as a clock on MOR. There is anchoring." and "Humanity is yet to agree on the issue of date and time. I’d remove all mention of clock, where needed refer to anchored via the module or something similar" (the ledger, "No clock on MOR: there is anchoring", 2 December) | "clock" 14 | rule 16 is "Order"; the task is reworded on the Module (7.4, "Anchoring"); the Purpose's "without a clock" and the reasoning are here |
| **Time**: "most of the time" (the mark's gloss, the four-part plan, Part one's title and plain summary); "one-time key" (the container's CDDL comment, step 3 twice, the reasoning); "time references" (the anchoring task's reasoning: "Agreements for agreements' deadlines and time references") | "Time is the cMIPs' business" (the ledger, 10 December): "But why in Mor documents? It explains cMIPs stuff" | "time" 9: four "most of the time", four "one-time key", one "time references" | none was a rule; the mark and the plain summary are the record; the container's comment and step 3 read "no key of its own"; the reasoning is here |
| **MICS**: "every format of the MICS" (rule 1); "the MICS document" (section 1); "the MICS's common conventions" (rule 30); "far above any act the MICS defines" (the reasoning) | "MICS" retires: "One document, the MIR" (the ledger, 9 December) | "MICS" 4 | "the core", "every part", "the frame" |
| **What served the layers' old nouns**: "what ownership points to", "an explicit claim, its ownership written only by an ownership agreement, … sold only by a publication … or … by its uploader's price tag" (section 8); "For media on sale … delivered to each buyer"; "a tip naming the bake, or a payment of a price tag"; "Unless there is a publication, the tip goes to the uploader"; "A tip or a sale found through a publication goes through that publication, which pays its partners and the owners"; "Buying under a publication" whole; "a reposter earns through a role share where the owners' split plan offers one" (rule 20); rule 24's two bullets (a publication ended in Agreements, a price tag withdrawn in Money); "Money rule 17 … Money rule 24 reads the price tag" (rule 20); "paid live access is sold by a publication"; the reasoning's "The upload only stores" | the frame's companion, §1: collectives, grants, clones, versions, claims, publications, price tags, split service gone from the core, on his lines there; "That is gone. It was replaced by the concept of agreement as a party" | "publication" 13, "price tag" 8, "tip" 8, "buyer" 7, "claim" 7, "ownership" 4, "purchase" 3 | written in the frame's words: "What binds a work to anyone, and how it is sold, is Agreements'" (§4.8); "a payment naming the bake, Money"; "a payment made through an agreement goes as that agreement's Terms and cMIP say (Agreements)"; "access to it is sold under an agreement (Agreements)"; rule 24: "what ends an act of another layer is that layer's part" |
| **The relay transport cMIP** and **the relay market**: "is the relay transport cMIP's" (the Purpose, rule 28, step 3, the Parameters, the reasoning); "the relay market's business" (section 3, rules 11, 29, the reasoning) | "transport is not specified, only how to specify transport is" (the ledger, "Not a town square", 10 December); the three verbs: "Agreed. An uploader lodges, the relay relays, and the client fetches." (the frame's companion, §7) | "relay transport" 6, "relay market" 5 | "transport's, which is not specified"; "how a relay program states what it does is Development's part (the frame, §7)"; "the relays' own business, not the core's"; "the relay's business, above the core" |
| **The successor protocol's prefix** ("a successor protocol MUST use a different prefix, so that no act of one protocol can be replayed in the other (Development)") and "A specification other than a MIR, the MICS document or a test suite names its creator (Development)" (section 1) | the frame's companion, §1: "The successor protocol … Development's part" (answers 12); the extensions field and which kinds of specification exist wait for Development (answers 10) | 2 sentences | §4.1 keeps "Every tag used by MOR begins with `MOR/` (the frame, §2)"; the rest is Development's part's |

### 7.3 What was taken out, and where

To this companion, or left to the record (draft 12 on main), by the bare minimum ("Yes, the text should be just that. Everything else goes into companion documents for the few who might be interested.", the ledger, "Only rules in the hashed text", 24 November; the answers' 15):

- **"How to read this MIR"**, the four-part plan, the mark for commentary, "Normal text is the protocol": the record. The part's head says how it is read; *included commentary* is marked in the part's own words.
- **"Words used in this MIR"**: dropped as a glossary (the answers' 12); each word is defined in bold where first used in the part's §2, grouped as draft 12 grouped them (acts; locking and delivery; media; relays), less the words the frame defines (act, outside, inside, signature, specification, fork, public act, private act, uploader, relay, client, hint as a field) and Identity's (inbox, route, home, sequence, everyday act). "Upload" as the verb is the frame's "lodge" (§7).
- **Part one's plain summary** (*How it runs most of the time*) and **"What a relay sees"**: the record. What stands of the second is in §4.3: "A relay carries a sealed container as opaque bytes, and sees only its recipients, none for a delivery to a bare key, and its size", and in the frame's §2.
- **Every italic reason** beside a rule: section 1's "Since a specification's hash is unique, types can never collide, and no registry is needed"; rule 1's float sentence (RFC 8949 §4.2.1; Identity's encoding fixes floats to their shortest form, said once in Identity's §3); rule 2's "An application that needs deeper data carries it in a byte string, or as a media object"; rule 8's "They go through the same lock as everything else" (kept as the rule's own second sentence, in the frame's words); rule 9's "It binds whoever locks"; section 3's "An outside that hides its sender cannot be authenticated at all" and "Adding a recipient, opening the act or moving a capsule to another container stays impossible, by the capsules and the locks"; rule 11's "a buyer making public a key it bought is the same fact" (its first half stands as included commentary, §4.3); "Going public later"'s "for an embargo, a timed release, or disclosing a negotiation record"; rule 13's "A verdict given act by act would change with which predecessors a verifier happened to hold … the rotation is the remedy. No client is asked to warn about it."; rule 13's "These make it cheap to prove"; rule 18's and 19's; rule 20's "Other MIRs may read what a `refs` entry names" and its whole "Why" paragraph; section 7's "Four reaches, as a working picture … drafts never leave"; rule 22's reason (kept as the rule's own sentence: "It cannot be judged without the media's key, so it is no validity rule on the act"); rule 27's "an honest relay turned into a censor"; rule 28's "what the core guarantees about storage it guarantees through homes' receipts and logs"; rule 30's "strictness costs no flexibility" and "two verifiers say the same word"; rule 19's "A verifier needs the six MIR hashes".
- **The format commentary**: "No associated data is bound to the lock"; "The salt makes the inside commitment impossible to guess" (what stands is the salt's definition, §2); the `objects` example "such as a stake transfer on a work's chain and on the agreement's chain" (the two-entry reading stands, §3); X-Wing's "What is locked today stays locked if either half holds. The draft may change before it is final; revision 11, fixed by hash, does not."; "Why a key delivery cannot simply be a private act that carries its key locked inside"; the container's "The zero nonce is safe because every shared secret is fresh" and step 3's reason ("A signature by a one-time key belonging to no identity would prove nothing"); the running summary's "So `S(3)` over three acts is the summary a fourth act carries"; the bake's "its price, where it has one, is its uploader's price tag (Money), and selling under an agreement is a publication (Agreements)" (what stands: "A bake carries no price and names nobody it is made for: an upload only stores"); the encryption key's "an Identity act in spirit, defined here" (the type table reads "public (rule 8)").
- **The reasoning** (21 bullets): the record. By title: everything locked, so relays cannot harvest private content; direct messages do not stand out by kind; commit to the inside, not only the lock; salt the inside; one shape for every act; going public is one act; order without a clock; acknowledgements are cheap, on purpose, and never stand alone (gone with `acks`); a like is never an acknowledgement (gone with `acks`; the frame's companion §1 said it waited for Identity's and Envelopes' parts: nothing is left of it in the core, a reaction being a cMIP's act with no `acks` to carry); one size, the one readers need; a layer's rules use only that layer's data; the upload only stores; where to look, never what counts; delivery is the signer's interest; one depth for everyone; encryption for the long run; one place for the key exchange; all proof inside, none outside; judged where a whole line is held; a relay's store is the relay market's; strict formats cost no flexibility.
- **"Parameters"**: the running-summary test vectors are the part's §6; `XWING` is the part's §6; "Left to the relay transport cMIP" is the part's §6, written "transport's, which is not specified", with its one core sentence kept whole ("The core fixes only what a client checks of what it finds").
- **The tasks' reasoning**: "MOR has no clock, but anchoring to one is a task the core defines and accepts; it does not specify how. Every layer above may rely on it: Money for a lock change after a theft (Money rule 29), Agreements for agreements' deadlines and time references, absence-proof modules for presence": the record; what stands is the task's row and the Anchoring paragraph (§5), with no clock.
- **The freeze scenarios**: the record; walked on the part in 7.9.
- **"Dependencies"**: the part's §1, second paragraph; "Every client implements this MIR" is the frame's §3.

### 7.4 What was kept because something rests on it, and what

- **`acks`: not kept.** The ground's test was run first: draft 26 at 3d887056 and Money 15 at 6fda2ee4 neither carry nor read `acks` (7.2). So nothing rests on it, and it leaves with rules 17 to 19. Identity's part had kept `acks` twice "in Envelopes' shape" for this pass to keep or drop (the companion, 5.11): the one at a waiting line is dropped; the other, not marked waiting, is left and listed for I4 (7.10). The Text part's "A Text act carrying `acks` is **invalid**" is dropped at its waiting line; Text's §2 "Invalid" bullet still names `acks` and is not marked waiting: listed for Text's next pass (the report).
- **The rules' numbers.** Kept as draft 12 numbers them, so that the parts and drafts that cite them stand: Money 15 cites rules 9, 11, 14, 15 and 23 ("All acts are Envelopes acts"; invoices and receipts private by default "on rules 9 and 11"; "the bare bake rule 23"); Identity's part cites rules 1, 6, 12, 13, 17, 26 and §4.3, §4.7, §4.12 (7.10); the frame cites rules 1, 6, 7, 10, 13, 20, 25, 26, 30 (7.10); draft 26's §2 cites "The act … `prev` … sequences, chains and forks of chains; relays. The bake, the envelope and the envelope's chain, which Terms may name". A rule not written is named where it falls (rules 17, 18, 19, 28, 32), so that no number is reused and a citation to one finds the sentence that says where it went.
- **Rule 23, the bare bake's rule, once.** Kept whole, as a rule and with its included commentary (the stated cost: "Whoever uploads a bake, someone else's work included, receives the payments sent to that bake"), because Money 15 cites it and the frame's companion §1 says the rule lives "Once, in Envelopes' part" (answers; audit S10). "A tip" and "a price tag" are written "a payment naming the bake, Money"; "a publication" is "an agreement"; what Money's part makes of "payee pointer" is Money's.
- **Rule 13 and the running summary.** Kept whole, including "Position and summary are not checked act by act": Identity's §4.6 (kept ancestry) and its rotation check 7 rest on it, and the frame's §2 cites it (7.10).
- **The encryption key's chain and its "version".** Kept as draft 12 has it, "versioned in its own chain like routes", because Identity's routes act is read the same way and rule 8 names the type. "Version" is kept as the field's name (field 0) and read in the part as "a counter of new acts: nothing is updated (the frame, §1)", by his line "Nothing is ever updated, it’s new acts." (the ledger, 28 November). The places where the word could be misread are listed in the report ("Flaws found"): the CDDL comment "the encryption-key act it replaces" and "version 1 carrying field 1".
- **The fork of the encryption key's chain**, "contested from that point, as for routes" (section 13): kept, the word given as **fork**, resolved as Identity resolves a fork of the routes chain (§4.3, §4.12); Identity's part reads routes' forks so, and the window's commentary rests on it.
- **The window** (section 13's first bullet): kept as included commentary (§4.12), by the ground's line and the included-commentary test (someone could follow every rule and still lose every private delivery to a thief in that window without knowing it). The audit's F9 says the window is stated in Envelopes; the lead's answer to the client audit places Money's own statement of the window beside Money's rules 2 and 3, not here.
- **Rule 22, "shown"**: kept as a client's showing, not an answer: "A bake whose size … is shown so by the client that unlocks it … no answer of a verifier changes by it". Draft 12's "inconsistent" is not written (7.6).
- **The reference's signer form** (`[act, signer]`) and its client-conformance paragraph: kept whole, because the outbox research's first check turns on `refs` (7.8) and Identity's rule 12 ("any two identities can find each other") is where the form leads.
- **The media task (5)** at its number, with draft 12's words ("its interpretation for display or play"): kept, as the ground asks; the client audit's F1 (7.8) is listed, not written in.
- **Anchoring** (task 11): kept at its number, reworded with no clock, as the ground asks: "a cMIP takes any act's id and gives a proof that the act existed by a point; what it is anchored on is a Module under that cMIP; two anchorings are compared only where their Module says they can be. What a point is, the part does not say. The words 'anchoring Module' are the lead's, to check." Written so in §5, "Anchoring" marked "(the lead's words, to check)". Draft 12's **commitment** sentence ("An anchor may place a commitment naming its act: a hash the act determines under the specification that defines it") is kept, marked to check, because Money 15's open parameter rests on something of its kind ("A payment commitment … carried on the rail … is one such way") and draft 26 cites anchoring as "(Development, task 11)" four times; dropping it would change what the task accepts, which is a choice (the report, "What needs a choice"). "On a clock that counts blocks, the point is the block" is not kept: it says what a point is on one kind of Module, which the ground leaves to the Module.
- **The link.** The one addition. The frame's §4 says every act but an act of Identity carries a link to its text ("The link is compulsory, how it is delivered, directly or indirectly may vary", the ledger, "Every act links to a text", 27 November), Identity and Text excepted by his line ("Identity does not need it, as it is universal on the protocol. Text does not need a text companion either.", 29 November). Header 2's routes table reads the three types so: a bake "a field naming its text, by act id"; a key delivery "through the act it names, field 0"; an encryption key "none: read as Identity's, it finds no text". The part gives the least form the frame's §4 needs, in his words "App prepares both acts, text goes first, envelope follows." (the ledger, "The envelope follows its text", 29 November): the bake's field 9, `text`, the act id of its Text act (fields 7 and 8 never reused, so 9 is the next number: the scribe's, to check); the key delivery's route through field 0, with no field of its own; the encryption key finding none, as header 2 reads it, marked to check against the frame's §4 MUST. The field `for` (the frame's §4) is given inside key 11 (key 7 never reused, 8 to 10 taken): the scribe's number, to check (§6). Both keys are listed for the codemeister (the report).

### 7.5 Draft 12's rules, by number

Rules keep draft 12's numbers in the part. "Written" means written as draft 12 has it, in the frame's words; "changed" says what and why; "not written" names where the part says so.

| Draft 12 | In the part | Change |
| --- | --- | --- |
| How to read; Purpose; Dependencies; Words used | head; §1; §2 | the plan and the mark to the record; "vows", "acknowledge" and "without a clock" out of the Purpose; "a relay's statement of what it holds is the relay transport cMIP's" → Development's part (rule 28's line); the glossary folded into §2; the dependencies in §1's second paragraph; "Every client implements this MIR" the frame's §3 |
| Part one's plain summary; "What a relay sees" | not written | the record (7.3) |
| Section 1's head | §4.1 | "by hash" → "by fingerprint"; the successor's prefix and the creator sentence → Development's part; the order of checking kept; "invalid, whichever it finds first" → bytes failing rule 1 or 2 "not an Envelopes act", rules 3, 5, 7 "invalid"; "unknown" → unchecked |
| Rule 1 | rule 1 | "an unknown key, outside or inside, makes it invalid" → "**not an Envelopes act**"; "every format of the MICS" → "the encoding and its conventions being Identity's"; the float sentence → Identity's §3 |
| Rule 2 | rule 2 | "invalid, for every verifier" → "**not an Envelopes act**, for every verifier"; the italic to the record |
| Rule 3 | rule 3 | written |
| Rule 4 | rule 4 | "unknown, never valid" → "**unchecked**, never valid"; "the client" → "the verifier" |
| Rule 5 | rule 5 | written; "An act with one that is not is **invalid**" added as the rule's own answer, from section 1's head |
| Rule 6 | rule 6 | written; "the inside's hint, and a bake's fetch hints (field 6), among them" added from the bake's format (header 2's "No line") |
| Rule 7 | rule 7 | written; "one whose key does not is **invalid**" from section 1's head |
| Rule 8 | rule 8 | the list of Identity's act kinds (genesis, rotations, receipts, …, witness acts) not written: "Every act of Identity"; the witness act is gone; "(Identity, section 3)" → "(Identity, rule 17)"; the italic kept as the rule's second sentence |
| Rule 9 | rule 9 | written; "no verdict reads it" → "no answer reads it" |
| Section 3's head (Private) | §4.3 | the collective's sentence out; "Key release may be delegated to a service through a grant" out; "Group keys, subscriptions and rights management are access modules" out (what is outside the core, said nowhere in the part); "the recipient's current encryption key" → "that recipient's encryption key that counts" (Identity's word); "the relay market's business (rule 29)" out of the container paragraph; "Following the privacy principle, public receiver and private sender" → the sentence without its name; the italics to the record; "contested" → fork (7.6) |
| Rule 10 | rule 10 | "A client MUST NOT treat" → "A verifier MUST NOT treat"; "until then every such answer is **unchecked**" added from the frame's §2 |
| (the stranger's reading) | §2 "Not valid"; §3 "The route to a text"; §3 the container's CDDL | after the stranger's six (the report): **not valid** added to §2's answers for an act whose route reaches no text, the frame's §4 word, which §3 already used; "or holds and cannot open (rule 10)" added to the route's unchecked case; a comment that `locked-act` is the encoded `locked-act-content` and not itself locked |
| Rule 11 | rule 11 | written; "ignored and shown so" kept as the client's showing; the italic's first half kept as *included commentary* ("A recipient may show what it was given to anyone … nothing in the bytes can stop it"), its "buyer" half not written |
| Rule 12 | rule 12 | "is invalid, and a client MUST NOT treat its inner act as delivered" → "delivers nothing: a client MUST NOT treat its inner act as delivered, and the inner act is not held by it" (a container is not an act, so no answer word: 7.6) |
| Going public later | §4.3 | "The signer uploads" → "The signer, or anyone holding the key, publishes" (rule 11's "Anyone holding a key may deliver it"); the italic's examples out, its "with no copy and no new fingerprint" kept |
| Section 4 | §4.4 | "(Identity: every act other than genesis, a rotation and a chain signature)" → "(Identity, §2)" (the chain signature left Identity at I1) |
| Rule 13 | rule 13 | written whole; "verdict" → "answer"; "cannot be proven kept" → "cannot be proven kept, and is **unchecked** to a verifier that cannot rebuild the line (Identity, §4.6)"; the italics to the record |
| Rule 14 | rule 14 | the collective's example out; the rest written |
| Rule 15 | rule 15 | "the MIR that defines the object" → "the part that defines the object"; "and what resolves it" added from Identity's reading of routes |
| Rule 16 | rule 16 | retitled "Order" ("Order without a clock"); "(rule 6)" and "(the frame, §2)" added |
| Rules 17, 18, 19 | not written | "Rules 17, 18 and 19 are not written (the companion, 7.2)" at §4.6 |
| Rule 20 | rule 20 | "Other MIRs may read … Money rule 17 … Money rule 24 reads the price tag" → "no part reads what it means beyond that"; "a reposter earns through a role share where the owners' split plan offers one (Agreements)" out; the signer paragraph and the client-conformance paragraph written whole; the "Why" to the record |
| Section 7 | §4.7 | "Four reaches" to the record; "(Identity)" → "(Identity, §2 and §3, 'Routes (type 3)')"; "the relay market's business" → "the relays' own business, not the core's"; "propagates to other relays" → "passes acts on to other relays"; the first hop added ("not the core's … in a form that is a cMIP's", the ledger, 10 December); transport added ("not specified"); the route-per-scope cost added as *included commentary* (I1's 9, the answers of 10 December: 7.8) |
| Section 8's head | §4.8, §2 | the work hash and the bake to §2's definitions; "I uploaded this" → "that its signer lodged these bytes"; "what ownership points to" out; "For media on sale … each buyer" → "For media that is not public … each recipient"; "After unlocking, a buyer checks" → "a reader checks"; the claim, ownership, publication and price-tag sentence → "What binds a work to anyone, and how it is sold, is Agreements' (the frame, §4)" |
| Rule 21 | rule 21 | "before treating a purchase as delivered" → "before treating what it unlocked as the work, and before counting a delivery of it as made (Agreements)" |
| Rule 22 | rule 22 | "shown as inconsistent" → "shown so by the client that unlocks it"; the italic kept as the rule's own sentence, "no answer of a verifier changes by it" added (7.6) |
| Rule 23 | rule 23 | "a tip naming the bake, or a payment of a price tag naming the bake" → "a payment naming the bake"; "whatever publication also sells that bake" → "whatever agreement also sells that bake"; the collective's paragraph out; the italic "Unless there is a publication" out; "A tip or a sale found through a publication …" → "a payment made through an agreement goes as that agreement's Terms and cMIP say (Agreements)"; the stated cost kept as *included commentary*; "This rule is said once, here; Money's part cites it" added (the frame's companion, §1) |
| Buying under a publication | not written | gone with the publication and the price tag (7.2) |
| Parts, streams and live media | §4.8 | "the cMIP the bake names (its media type, field 0)" → "the media type the bake names (field 0, task 5)"; "paid live access is sold by a publication" → "access to it is sold under an agreement (Agreements), never by a bake"; the vow's sentence out; "the live media cMIP's" → "its media type's" |
| Section 9, Vows | not written | 7.2 |
| Rule 24 | rule 24 | retitled without "Retired" (the rule stands; type 3 is what is retired); "'I uploaded this' stays true" → "that its uploader lodged these bytes stays true"; "is of a type it does not define, and is invalid (rule 30)" → "Type 3 is not defined, and its number is never reused (§3)"; the two bullets on a publication and a price tag → "what ends an act of another layer is that layer's part"; "never a verdict" → "never an answer of a verifier"; "A witnessed act stays with whoever relied on it" out (the witness act is gone) |
| Rule 25 | rule 25 | "Relays carry, fetch and mirror the acts … uploaded to them" → "A relay takes in the acts, media and sealed containers lodged with it, relays them and lets clients fetch them (the frame, §7)" (the three verbs) |
| Rule 26 | rule 26 | written; "a relay is named by its operator's identity and has none of its own (Identity, §4.4)" added from Identity's part; "an inbox is a relay in another" → "the relay at an inbox route is a relay in another" (an inbox is a route, Identity's §2); "Homes and keepers … (Identity; Agreements)" |
| Rule 27 | rule 27 | written; the "censor" italic to the record |
| Rule 28 | not written | "Rule 28 is not written: a relay's statement of the acts it holds is no act of the core, and how a relay program states what it does is Development's part (the frame, §7)" |
| Rule 29 | rule 29 | "the relay market's business" → "the relay's own, not the core's" |
| Rule 30 | rule 30 | retitled ("Nothing under an unknown specification" → "Nothing under a specification the client lacks"); "shows such an act as unknown" → "answers such an act **unchecked**, naming the specification"; "Outside its format, invalid; not implemented, unknown" → **not an act of that layer** where implemented, unchecked where not (F1's eight, 2; the frame's §2 and §5); "names no specification: it is unknown to every client" → "unchecked to every verifier, naming that act"; "Invalid beats unknown" → §2's "Invalid" bullet, in the frame's words ("Where a rule the verifier can apply shows an act invalid, that is the answer, whatever else in the act the verifier cannot read"), its `acks` example gone; "This MIR's own types are judged so too … is invalid" → §2's "Not an Envelopes act" |
| Rule 31 | rule 31 | "an unknown specification" → "a specification it lacks"; "by its hash" → "by its fingerprint" |
| Rule 32 | not written | "Rule 32 is not written: … is Text's (Text, rules 3 and 4; the frame, §5, rule 4)": the frame's reader rule covers the exception, and Text's part says it of its own (the ground's "kept or dropped") |
| Section 13 | §4.12 | the window as *included commentary*; "voids the thief's act" → "leaves the thief's act not valid (Identity, rule 34)"; the seller sentence out (7.2); "contested from that point, as for routes" → "a fork from that point, as for routes (§4.3)" |
| Part three: The act | §3, "The act" | the outside's `to` comment without the collective; the binding's comment without the scoped key; key 7 not written ("never reused"); key 11 `for` added; "a timestamp or other hint" → "never load-bearing (rule 6)"; the italics to the record, less the `ref` sentence and the `objects` sentence, kept as prose |
| Encryption key and key delivery | §3 | written; "a client that does not implement it cannot seal to that key" → "a verifier"; "(a step of the freeze procedure)" → §6; the CDDL comment "version 0 invalid, version 1 without field 1, every later version with it" → "version 0 is no version, and an act carrying it is invalid, as is version 1 carrying field 1, or a later version without it" (the same rule, said as Identity's routes act says it); the "Why a key delivery cannot simply…" to the record; "Its 'version' is a counter of new acts" added |
| Sealed container | §3 | written whole; "no one-time key" → "no key of its own" (twice); step 3's "unauthenticated by design (section 3)" → "nothing on its outside is signed, and nothing in the core relies on it (rule 12)"; step 3's italic kept in part (the tag sentences, as a relay's own name for a container is a rule of what the core does not define), the rest to the record; step 4's "makes the container invalid" → "fails this step" (7.6); "the relay transport cMIP's business, under a tag of that cMIP's own" → "the relay's business, above the core" |
| The running summary | §3 | written whole; "`kept-tip` entry" → "kept tip"; "(Parameters)" → "(§6)"; the `S(3)` italic to the record |
| Bake (type 0) | §3 | field 9 `text` added (7.4); "(a media module)" → "(a Module)"; field 6 "where the locked bytes can be fetched" → "hints, never checked (rule 6)"; "reserved, never reused: a bake carrying either is invalid" → "not written, and never reused: a bake carrying either is outside its format" (7.6); the price italic → the last sentence of the bake's prose |
| Vow (type 5); Withdrawal (retired type 3) | not written | the type table's sentence: "Types 2, 3 and 5 are not defined, and no such number is reused" |
| Types defined by this MIR | §3, the type table | rows 2, 3 and 5 out of the table, into the sentence under it; type 4 "public (an Identity act in spirit, defined here)" → "public (rule 8)"; the C3 sentence added (the frame, §7) |
| Tasks | §5 | the frame's table form (its one question, what it accepts and produces, whom it makes you trust: the question and the trust column are the scribe's words, draft 12 giving neither); anchoring reworded on the Module (7.4); "A client that relies on an anchor carries the anchoring cMIP it names" kept as the paragraph's last sentence, "(rule 30)" added |
| Reasoning; Parameters; Freeze scenarios | 7.3; §6; 7.9 | the record; §6 holds the vectors, `XWING`, transport, the two keys and the encryption key's route (the last two the pass's own open items); walked below |
| (the frame's §7) The header lines | §3, "The header lines" | not in draft 12: header 2's V1 to V5, the routes table and "No line", written in the frame's form (the frame, §7); C5 said of this part |

### 7.6 The words given in the frame's list

Each of draft 12's answer words, with the frame's word (§5 of the frame) that now says it, and the rule it rests on. None changes what a rule decides. One stopped: the cMIP's name in "not an act of that layer" (the last row).

| Draft 12 | In the part | Where | Why it says the same |
| --- | --- | --- | --- |
| valid | **valid** | §2; rules 11, 15, 20 | the frame's word |
| invalid, where the act's own bytes show it: the lock or the commitments (rule 3); a text field not canonical (rule 5); a public act's key not opening it (rule 7); an Identity act or an encryption key that is private (rule 8); an everyday act with no `prev`, or two entries (rule 13); an encryption key of version 0, version 1 with field 1 or a later version without it, or an X-Wing key of another length (the format) | **invalid** | §2; rules 3, 5, 7, 8, 13; §3 | the frame's invalid: "the act itself shows it: no act the verifier does not hold could make it count" |
| invalid, for bytes that are not deterministic CBOR in the shape, or carry an unknown key (rule 1); that nest deeper than 128 levels (rule 2); for a type this MIR does not define (2, 3; rules 24 and 30); a payload outside Part three's formats (rule 30); a bake carrying field 7 or 8 (the bake's format); an act of type 3 ("Withdrawal") | **not an Envelopes act** | §2; rules 1, 2; §3 | the frame's §2 and §5: bytes that claim a layer's type and fall outside its format, one wording for every layer (F1's eight, 2); Identity's part gave its own the same way ("not an Identity act"), Text's "not a Text act". Rules 1 and 2 are the one place where the choice has an edge: draft 12 called malformed bytes "invalid", the frame says such bytes are no act (§2, "an act is … in the one shape Envelopes gives"); nothing a verifier does changes, and the report lists it |
| invalid, "as the MICS's common conventions say for every MIR and cMIP": an act whose type its specification does not define, or whose payload is outside its format (rule 30) | **not an act of that layer**, "said with the layer's name" | §2; rule 30 | the frame's §5 word for exactly this case, every layer's part giving its own; for a cMIP's type, the part says "with the cMIP named (to check)": the frame's list names layers, and a cMIP is no layer: **stopped**, the report's question |
| invalid, of a sealed container ("is invalid", rule 12; "A key given for a public act makes the container invalid", step 4) | "delivers nothing" (rule 12); "fails this step" (step 4) | rule 12; §3 | a container is not an act (§2), and the frame's answers are given of acts: no answer word fits, so the part says what happens, as draft 12's rule 12 already did in its second half ("a client MUST NOT treat its inner act as delivered") |
| unknown: a scheme the client does not implement (rule 4; section 1's head) | **unchecked** | rule 4 | the frame's unchecked: "the verifier lacks something a rule needs"; Identity's rule 9 says the same of its own |
| unknown: a specification the client does not implement (rule 30); "shown unknown by older clients" | **unchecked**, naming the specification | rule 30 | the frame's unchecked, with its reason named |
| unknown "to every client": an act naming as its specification content not in Development's format | **unchecked** "to every verifier, naming that act" | §2; rule 30 | the frame's unchecked; what Development's part makes of "no specification" is its own |
| unknown, of a bake's uploader to a Money-only wallet (rule 23's collective) | not written | — | gone with the collective (7.2) |
| "a client shows as unknown what it does not implement" (the plain summary) | not written | — | the record |
| void ("A rotation voids the signer's own acts after the kept tip"; "The rotation voids the thief's act") | **not valid** (Identity, rule 34) | §4.12 | Identity's part gives its word for an act a rotation leaves out |
| contested ("A fork in the encryption key's chain is contested from that point") | **fork**, "resolved as a fork of the routes chain is" | §2; §4.3; §4.12 | the frame's fork, Identity's resolution of the routes chain's fork (Identity, "Which value counts", 2); nothing of Envelopes turns on the word, and the vow's "pending, confirmed or contested" is gone |
| disputed ("becomes disputed, not void"; "visible as disputed") | not written | — | gone with reliance; the frame's **disputed** is Agreements' alone |
| pending (a sale's state) | not written | — | gone with the vow |
| inconsistent ("shown as inconsistent", rule 22) | "shown so by the client that unlocks it" | rule 22 | not an answer: a client's showing, which the frame's list does not name; draft 12 already said it "is not a validity rule on the act"; listed for the standing check (7.7) |
| "ignored and shown so" (rule 11, a key that does not open what it names) | the same words | rule 11 | the same: the act is valid by its shape; what is shown is the client's |
| a fork (rule 15; the vow's "the signer's fork, shown") | **fork** | §2; rule 15 | the frame's word; the vow's use gone |
| "Invalid beats unknown" | §2, "Invalid": "Where a rule the verifier can apply shows an act invalid, that is the answer, whatever else in the act the verifier cannot read" | §2 | the frame's §5 says it of invalid; Identity's and Text's parts gave the same of their own |

### 7.7 The part's words

Bold terms new in the part, each with whose it is: **locked bytes**, **locked hash**, **inside commitment**, **content key**, **salt**, **chain**, **predecessor**, **encryption key**, **bare key**, **key delivery**, **sealed container**, **capsule**, **work**, **work hash**, **media object**, **bake**, **bare bake** (draft 12's, in its words, the first six and "capsule" made bold where draft 12 uses them in its formats and glossary without defining some of them as words); **hint** (the frame's field, defined here as the inside's text field, since the frame says what a hint may not do and not what it is; to check); **going public** (draft 12's heading "Going public later", made a word because rule 11, the key delivery and §4.3 all use it); **media type** (draft 12's "media type, field 0", made a word for the Module a bake names, since "media module" and "media cMIP" both occur in draft 12 and the frame says "Module"; to check); **not an Envelopes act** (the frame's wording with this layer's name). No word the frame, Identity's or Text's part defines is defined again: the part uses the frame's act, outside, inside, signature, act id, fingerprint, specification, type, public act, private act, knot, fork, client, client conformance, cMIP, Module, task, socket, `for`, agreement, Terms, relay, uploader, lodge, relay, fetch, header line, and the answers; Identity's identity, signing key, binding, everyday act, sequence, kept tip, rotation, home, route, inbox, scheme, deterministic CBOR, tagged hash; Text's canonical text and Text act.

**Human words used as core terms**, for the standing check ("please, use my language, it was precise for a reason, to avoid falling in traps..."): "lodge", "relay", "fetch" (his three verbs, the frame's); "bake", "bare bake", "uploader" (draft 12's; "bake" is the texts' word since the MICS, not in the ledger as his); "going public" (draft 12's); "sealed container", "capsule" (draft 12's); "neutral carrier" (draft 12's, of the bake); "opaque bytes" (draft 12's, of what a relay carries); "merge", "branch" (draft 12's, of chains); "peaks", "bagged" (draft 12's, of the Merkle mountain range); "thief", "theft", "window" (draft 12's section 13; "window" is his line's word through the ground, "The window itself stays, as a stated cost"); "fail closed" (draft 12's section title, kept as §4.11's); "shown so", of a client's showing (draft 12's). "Point" in anchoring (draft 12's "a point on a named clock", kept without the clock) and "Module" are the frame's. Of his words the part quotes none directly; "nothing is updated" (§3) is written from "Nothing is ever updated, it’s new acts."

**Words that are not his**, for him to read: **media type** (the scribe's, for the Module a bake names); **not an Envelopes act** (the frame's form); "anchoring Module" (the lead's, marked so in §5); the task table's two questions ("What do these bytes show or play?", "Did this act exist by this point?") and its trust column (the scribe's words, draft 12 giving neither); "transport's, which is not specified" (the lead's reading of his "transport is not specified, only how to specify transport is"); "the relays' own business" for draft 12's "the relay market's business" (the scribe's, since "market" is a human word the frame does not use).

### 7.8 The three checks

Reported, not written in the part (the ground for Envelopes, "The three checks").

1. **A place to hang a link to a published client** ("If communities wish to build tags let’s check that they have what they need to build it above", the answers of 11 December). `refs` is the first place to look, and it is enough: a `ref` is "another act, by its id", "another act, and the identity that signed it" or "a web resource, and optionally the hash of what was there" (§3), and rule 20 reads a reference as "look at this" and nothing more. A community that publishes a client as a bake (or as any act) can be pointed at by any act's `refs`, by act id or by signer; a client published on the web can be pointed at by address, with the hash of what was there. Nothing in the part forbids it, nothing reads it, and no field would have to change. What the part does not give: a field that says *what kind* of thing a reference points at (a tag's meaning): that is the tag cMIP's, read from the referenced act itself, as rule 20 says a reader does. So: yes, above the core, from `refs`, with no change to Envelopes.
2. **The outbox research's two** (pull request 566, given to this part by the answers of 10 December). (a) *Does a reply to a public post "concern a counterparty" in section 7?* As written, no: §4.7 says "Clients SHOULD deliver an act that concerns a counterparty to that counterparty's inbox route", and draft 12's working picture of what concerns a counterparty (agreements, signatures, receipts, claims, key deliveries, obligations) is in the record, not in the part; a reply is a reference (rule 20), and the way back from a post to its replies "is left to the relays' market and the relay transport" (draft 12's Why, the record). The part says nothing either way, as the research found draft 12 did ("as written, no"). Whether a reply SHOULD reach the post's signer is a question for him, listed (the report). (b) *A route per scope as a stated cost* (I1's 9): written as included commentary in §4.7: "A reader following many identities across several scopes reaches as many places as identities and scopes it follows, and consults their homes besides (Identity, rule 23); whatever gathers them for a reader is a relay's service or a cMIP's, above the core, which can leave acts out and never fake them", from his lines "I’m not trying to build a town square." and "I think it’s worth encouraging Dubsar to look into “self hosted aggregating relays for the user’s needs”" (the ledger, 10 December). The Dubsar note is for the Dubsar Suite (the report).
3. **The compromised-client audit's findings that name Envelopes** (pull request 575). F1 (a rendering is bounded in what it shows, never in what it does): the media task's words "its interpretation for display or play" stand as draft 12 had them; the lead's answer to the audit was no new core line, "plain text" and the client's bounds for a Dubsar document. Nothing in the part says what a media type may *do*; nothing forbids it. F2 (address-shaped text is where a client looks): the part's address-shaped fields are the bake's field 6 ("where the locked bytes can be fetched: hints, never checked (rule 6)") and the web `ref` ("a web resource, and optionally the hash of what was there"); rule 6 now names field 6 among the hints, which draft 12 did not: the one sentence of the part that touches the finding, and it changes no answer. F9 (the window is stated in Envelopes): §4.12, as included commentary; Money's own statement goes beside Money's rules 2 and 3 as the lead answered. F16 and point 4 (no mark of the client that wrote an act; `hint` the free field; a web reference's hash): the part marks nothing of the client, as the lead answered (the client as its own kind of specification is Development's part); `hint` stays "never load-bearing"; the web reference's hash is what a reader "can check it has not changed" by. No rule changed for any of the four.

### 7.9 The scenarios draft 12 carried, walked on the part

Draft 12's 21 freeze-scenario bullets (suite v37's numbers), each walked on the part: still applies, with the rule it exercises; or gone, with his line.

*Every act, public and private.*

1. Envelopes, types, specification named (all scenarios): rules 1, 30; §3. Applies.
2. Key delivery to an identity and to a bare application key (2, 6): §4.3, rule 11, the container's step 1. Applies.
3. Delegated key release at scale, stopping on lapse (6, 7): gone with the grant ("Agreed. Grants can be built with safer mechanics elsewhere"); what remains is rule 11's "Anyone holding a key may deliver it", and whatever delegates it is an agreement's (Agreements).
4. A private message between two parties that a relay can route but not read, sender sealed; the two parties share no relay and meet through the inbox (5): §4.3, §4.7; Identity, rule 12. Applies.
5. A private act made public later by making its key public (5): "Going public later", §4.3. Applies.
6. A container with a recipient and its capsule stripped: the remaining recipients open it as before; a recipient cannot be added (a component under "Envelopes"): §4.3, "The sealed container"; rule 12. Applies.
7. A key delivery whose key does not open what it names: valid as an act, its key ignored and shown so: rule 11. Applies.
8. Two copies of one act id differing in their signature, delivered in both orders: §3, "How it fits together", step 3; rule 27. Applies.

*Sequences, chains, acknowledgements and references.*

9. Hash-linked ordering; provable forks; a two-chain act (stake transfer) read correctly (1, 3): rules 14, 15, 16; §3's `objects` sentence. Applies, the stake transfer being now only an example of two chains in one act (stakes are gone from the core: the frame's companion, §1).
10. Running summary from the test vector; kept-ancestry proofs (1, 5, 8): §3, "The running summary"; rule 13; Identity, §4.6. Applies.
11. An everyday act with `prev` absent is invalid, and so is one whose `prev` carries two entries; one whose position or summary does not fit is not invalid act by act and cannot be proven kept: rule 13. Applies.
12. A repost as a reference; tips reach the original (5): rule 20 ("it pays nobody by itself"); what a payment to the original is, is Money's. Applies, "tips" being Money's word now.
13. A stranger holding only a reply follows it, by the signer its reference names, to the post at another home; a wrong signer leaves both acts valid and fails when followed (5): rule 20, "A reference may name the act's signer". Applies.
14. A text act carrying `acks` is invalid; a reaction under a cMIP carrying `acks` is invalid; a witness act keeps a disowned post visible as disputed; a buyer's claim does the same for a bake (2, 5): gone with `acks` and the witness act ("Agreed. It”s the only layer that needs it."). What remains of its first two: an act carrying inside key 7 is not an Envelopes act (rule 1: the key is not in the shape), whatever its type.

*Media and the bake.*

15. Work hash of plaintext; locked bytes fingerprinted per bake; segmentation by the named cMIP (1, 2, 6): §2 "Work", §3 "Bake", §4.8 "Parts, streams and live media". Applies.
16. A bare bake: a tip and its uploader's price tag paid to the uploader's pointer, unsplit, by a Money-only wallet and a full client alike; the same file baked by another, its tips that uploader's (2, 3): rule 23. Applies, with "a payment naming the bake" for the tip and the price tag (the price tag is gone: the frame's companion, §1); what a Money-only wallet does is Money's.
17. A bake whose size is not the unlocked media's, shown as inconsistent (2): rule 22, "shown so". Applies, the word changed.
18. A bake carrying field 7 or field 8, and an act of type 3: invalid: §3, "outside its format", not an Envelopes act. Applies, the word changed.

*Relays and fail closed.*

19. Relays (4, 5): rules 25 to 27, 29. Applies; "Scenario 4's 'every mirror matches the commitment' rests on the voting cMIP's own commitment, not on this MIR" stands as it did (rule 28 not written).
20. Unknown act carried, shown, then adopted by opt-in (2): rules 30, 31; unchecked. Applies, the word changed.
21. An act of a type its specification does not define, or with a payload outside that specification's format, invalid where the specification is implemented and unknown where it is not; an act naming a specification whose content is not in Development's format, unknown to every client (2, 8): rule 30; not an act of that layer where implemented, unchecked where not; unchecked to every verifier. Applies, the words changed.

Counted: 21 bullets; 19 apply (12 whole; 7 with a word changed or a case narrowed by a removal: 9, 12, 16, 17, 18, 20, 21), 2 are gone (3, 14), each with his line; 14's first two cases survive as rule 1's.

### 7.10 The waiting lines

Every line of the frame, Identity's part and Text's part marked "(waits on Envelopes)" as I3 left the document, 32 in all, each confirmed or corrected in place and nothing else of theirs touched. "Confirmed" means the mark alone was replaced by the citation; "corrected" says what changed.

*The frame (14).* §2 "The act": act, inside, signature → confirmed (Envelopes, §3); the fingerprint sentence → confirmed (§3); "How an act is written" → confirmed (§3, rule 1); the type sentence → confirmed (§3); "a private act counts only once opened" → confirmed (rules 7 and 10); the signer's line → confirmed (rule 13); the hint sentence → confirmed (rule 6). §3 client conformance → confirmed (rule 30). §5's last bullet → corrected: "The words Development uses today for the same answers (unknown, pending, void, scoped) are not in this list; its part gives its answers in this list's words (waits on Development). Identity's, Text's and Envelopes' parts give their answers in this list's words." (Envelopes' words and "disputed, of an act another's acknowledgement kept" taken out, the latter gone with reliance). §6 task 5 → confirmed (the mark alone). §7 C5 → confirmed (rule 20); relays' roles → confirmed (rule 26); "trusted unless signed" → confirmed (rule 25). §9 the identifier of a relay → corrected: "Identity's part names a home by its operator's identity (Identity), and Envelopes names every relay so: its operator's identity, and none of its own (Envelopes, rule 26)."

*Identity's part (15, and one line left).* §1 "reads Envelopes" → confirmed (§3). §2 the kept tip's summary → confirmed (§3, "The running summary"). §3 encoding item 6 → confirmed (rule 2); the act id → confirmed (§3); "for an encryption key Envelopes' form" → corrected to "Envelopes' `enc-key` (Envelopes, §3)"; `mwork` → corrected: "a work: the hash of its complete plaintext (Envelopes, §3)" (draft 16 had "a file's bytes"; the work hash is over the plaintext, canonical text for a text work); "The envelope"'s inside list → corrected: `acks` out, `for` in; its third paragraph ("and nor are its `acks`, `refs`, hint and outside `to`") is not marked waiting, though 5.11 handed its `acks` to this pass: left as it is, by the rule that nothing else of theirs is touched, and listed for I4 (the report, "For the header" and "Flaws found"); the objects table's fork line → corrected: "two acts of this part naming one act so are a fork of that chain as Envelopes reads it (Envelopes, rule 15), which this part reads as normal: each such act counts as its own rule says, and nothing of Identity turns on the fork" (draft 16's "it is no fork" contradicts rule 15; the flaw is reported); the private link → corrected: "stored as private acts, their keys delivered in sealed containers (Envelopes, §4.3)". §4's checks on every act, 1 → confirmed (rule 1); rule 12 → confirmed (§4.7); rule 13 → confirmed (§4.12); rule 17 → corrected: "which MAY be private, as Envelopes defines a private act (Envelopes, §4.3)"; the rotation check 7 → confirmed (§3, "The running summary").

*Text's part (3).* §1 → confirmed (§3). §2 "Fork" → confirmed (§4.4). Rule 14 → corrected: "(Envelopes, §3)" for the fields' shapes, and "A Text act carrying `acks` is **invalid**." removed (the field is gone; such bytes are not an Envelopes act, rule 1). Text's §2 "Invalid" bullet, which also names `acks` and is not marked waiting, is left as it is and listed (the report, "For Text's part").

*This companion's own lines* that said "waits on Envelopes" (§2's entries for the act, public and private, the signer's line, hints; §3's reference row; §4's work row; 5.11's `acks` note; 6.3's locking sentences; 6.4's fields; 6.8's F2) are left as written, being a record of the frame's and the earlier parts' passes, and are read with the part now written: each is answered by the citation its MIR line now carries.

### 7.11 Citations to change

- **Draft 26** (at 3d887056): §2's Envelopes line ("Envelopes, draft 12. The act … `prev` … sequences, chains and forks of chains; relays. The bake, the envelope and the envelope's chain, which Terms may name") → Envelopes' part, §3, §4.4, §4.5, §4.10; "(Development, task 11)" for anchoring, four times (lines 103, 150, 226, 248) → "(Envelopes, task 11)", the task being Envelopes' in the frame's table and the part's §5; the keeper "by its identifier as a relay, which Identity and Envelopes give" → "by its operator's identity (Envelopes, rule 26)"; `prev` "the layer below's" (line 86) → "(Envelopes, §3, rule 13)". Draft 26's `for` as "Money's own field until the MICS gives it as a field common to every layer" → the frame's §4 and Envelopes' inside key 11 (to check).
- **Money 15** (at 6fda2ee4): "Envelopes, draft 12" → Envelopes' part; rules 9, 11, 14, 15, 23 → stand, "Envelopes, rule n"; "a tip" and "a price tag" in the bare bake's citation → the part's "a payment naming the bake"; "sealing a receipt (rule 11)" → stands; the inbox route message → stands (Identity, §3); its open parameter on a payment commitment anchored on the rail → the part's §5, "Anchoring", the commitment sentence (to check).
- **The Dubs**: DubLaw I2, V1, V2, V3 and DubPay E1, E2 cite draft 12's rules by number: the numbers stand; "Envelopes draft 12" → Envelopes' part. DubPay Mo5, Mo7 (the bare bake, the price tag): "price tag" → a payment naming the bake (Money). DubPay I1 and DubWeb 4, 5, 11, 12, 13 (the sealed container, key delivery, the bake's fetch hints, `refs`): rest on §3 and §4.3, nothing to change but the name of the text.
- **Development draft 12**: its task table's row 11, "a proof it existed at a point on a named clock" → the part's §5 wording, with no clock; its rule 22 ("a Module's rule reads what the client hands it") is what the anchoring's Module reads, cited in §5 as "(Development)".

## 8. Money's part

*The scribe's session M1, 11 December 2026. A record of work, not a decision: what left draft 15 and where, each rule of draft 15 and where it stands in the part, the words given in the frame's list, the five places where an order "at payment" is read, the commentary against his test, the waiting lines, and the scenarios draft 15's companion carried, walked on the part. Revised by the scribe's session M2, 12 December 2026, placing his two answers of 11 December and the MOR lead's eleven (`docs/lead/notes/2026-12-11-answers-money.md`): 8.4, 8.7, 8.8, 8.9, 8.11 and 8.13 in place; 8.14 to 8.16 added; M1's readings stay in this file's history at 25f9a3ea. No verifier reads this; nothing in it binds.*

The part is `docs/mir/MIR.md`, "Money", after Envelopes' part. Its sources, by short name:

- **draft 15**: `docs/money-redraft/MIR-money-draft-15.md` at 6fda2ee4 on claude/money-draft-15-udhm0j (pull request 509; 298 lines, 5,124 words), the record, read whole and not edited; its companion and report at the same commit; **draft 14** on main, the older record, through draft 15's rule map (its companion, 2.4);
- **the ground for Money**: `docs/lead/notes/2026-12-11-ground-for-money.md` (the MOR lead, 11 December 2026, pull request 585): the six changes, each on his line, what the bare minimum takes out, the one commentary to check, words and answers, tasks, what is open; every line the lead's, to check, but where it quotes him;
- **the answers**: `docs/lead/notes/2026-11-30-answers-mo1.md`, "MO5's six"; `2026-12-10-answers-mics-audit-and-outbox.md`, the audit's answer 3 (the header's lines into the parts); `2026-12-11-answers-identity-and-client-audit.md`, "The audit's thirteen" (the window, at Money's turn), I3's four (item 4) and "I4's nine"; `2026-12-11-answers-text-and-ground-for-envelopes.md`, "E1's fourteen", 5 (the commitment sentence);
- **the ledger**: `docs/decisions.md` on main, entries named by heading and date, each read whole, his words quoted exactly, its "Arrived at (to check)" lines the lead's;
- **header 2**: `docs/header/header-section-draft-2.md` at e60cc942 (pull request 433), its lines M1, M2 and M3, its routes table, "The chain's fields" and "No line"; its companion's section 4, the ten Money rows of "What each layer's rewrite must add";
- **draft 26** at 3d887056 (pull request 292), every line naming Money (its §2, §3.1 **Settlement**, §4.2 `amount`, 5.9.1, 5.9.2, K1's row), read only;
- **the audit**: `docs/reviews/fable-mics-audit.md` (pull request 567), rows M1 to M25 and the rows of other letters naming Money; **the client audit**: `docs/reviews/fable-compromised-client-audit.md` (pull request 575, not merged), its point 3, F9, F13 to F16; **the Control research**: `docs/research/control-replacement-research.md` (pull request 553, not merged), its 8.1, items 6 and 7; each a finding, not a decision;
- **the Dubs' stand-in rows** naming Money: DubLaw N1 to N5; DubPay Mo1 to Mo9 and M1 to M5; DubWeb 1, 9, 14 and 19; `reports/*/stand-ins.md` on Dubsar's main at cb9f4fe, read in a shallow clone.

### 8.1 The rule, and the three moves

His: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" (the ledger, "Ready to truly write", 10 December). Of commentary: "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" (the ledger, "Envelopes' three …", 11 December). The ground reads them for Money (the lead's, to check): draft 15 was redrafted five times this month, so this pass is a fitting and a trim; what Money's rules decide is not changed, and nothing is added save what his lines ask.

The three moves: (1) what his decisions since draft 15 change is changed, each on his line (8.2); (2) the reasoning, examples, history and scenarios leave for this section or the record (8.3); (3) the rest is said once, in the frame's words, the frame's definitions not given again (rail, receipt, settled and not settled, the rail's four words, Text act, `for`, agreement, root, Terms, Module, cMIP, task).

### 8.2 What changed, and what was removed, each with his line

| What | His line | In the part |
| --- | --- | --- |
| **`serves` widened**: "the act it serves: Terms, or an assent (Agreements), by act id" | "Ok, widen it" (the ledger, "The invoice's `serves` is widened; a rail that splits is Module business", 10 December) | "the act of Agreements that makes this invoice due, by act id"; rule 13: "through that invoice it names the act of Agreements that makes the invoice due, and through that act the Terms it was made within (Agreements)"; M1's comparison: "names Terms, or an act made within them" (header 2: "names Terms, or an assent"); no list of kinds |
| **No reliance in Money** | "Invoices simply say: pay this. A receipt states via the module that it has been paid. I struggle to see where the rely would be needed." and "So, the dispute is the agreement and all that follows" (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December) | nothing to remove: draft 15 has no reliance ("relied" once, task 6's "the trusted party relied on", written "it rests on"); "disputed" 0; the confirmation, 8.7 |
| **A rail that splits** | "I don’t see why the core should deal with this in the texts. It’s module business." (the same entry of 10 December) | nothing written; draft 15 had nothing either |
| **`for` and the link to a text**: draft 15's `for` row in each of the four tables, and its open parameter "`for` and `text`: written here as Money's fields until the MICS gives them as fields common to every layer" | the frame's §4, from "Only agreements are acted for; one field, `for`" (1 December) and "Every act links to a text" (27 November): "The link is compulsory, how it is delivered, directly or indirectly may vary" | `for` is the frame's common field, at Envelopes' inside key 11 (§3, "**`for`.**"); draft 15's `for` rows leave the tables; "the same root `payee` names" becomes one sentence: "A payee pointer made for an agreement carries in `for` the root its `payee` names"; `text` stays Money's field, the route being each layer's part (the frame, §4), each row citing the frame |
| **Identity as I4 left it**: draft 15's "Identity, draft 16. … (Identity rules 6 and 7); … (Identity rule 31); a fresh identity hosted by itself (Identity rule 4)" | "Yes, it does match." (the ledger, "The chain signature leaves Identity; the vault stands", 11 December: the vault "changed only with the chain key, by a rotation") | §1 cites Identity's §2, rules 6, 7, 31, 33 and 34; rule 4 (self-hosting) is cited by no rule of draft 15 and leaves the dependencies for 8.3 (anonymity by a fresh identity, the companion's reasoning); no succession, witness act or reliance is cited, draft 15 citing none |
| **The header's three lines** | the audit's answer 3, the lead's: "The frame holds the header's rules and the lines common to every act; each layer's part holds its own lines" | M1, M2, M3 in §3, "The header lines", with the route to a text, line C5's fields, and matching (8.4) |
| **"MICS"** (2: the open parameter on `for` and `text`, "until the MICS gives them") | "MICS" retires (the ledger, "One document, the MIR", 10 December) | gone with the parameter |
| **"under"** (6, in "checked under", "Modules under a cMIP", "plug in under it", "the payment cMIP under which") | not his line: the prompt's check, the old `under` field being gone ("I’d make it agreement only, with the under still needed?", 1 December) | "by which", "beneath", "the payment cMIP it implements"; the word stays in the frame and Envelopes' part ("Modules under the payment cMIP") |
| **K-letters** (K1 twice, K3 twice, K8 once) | the audit's answer 4, the lead's: "The K-letters are draft 26's own labels and leave when Agreements' part is written" | K3 → task 20, K1 → task 18, by the frame's table; "K8 is not reused" out, the frame's table saying which numbers are never reused |

### 8.3 What was taken out, and where

To this section, or left to the record (draft 15 at 6fda2ee4):

- **"Where Money touches Agreements"**, its two bold paragraphs: the warning is the frame's §8, and again at the head of Agreements' part; "Money reads nothing above it. Why anyone should pay an invoice is never Money's" is the frame's direction rule (§3) and rule 8.
- **"How to read this MIR"**: normal text and italic, rule numbering, the companion's name, the *client conformance* and *stated cost* marks: the part's head and the frame (§1, §3) say how it is read.
- **"Dependencies"**: the part's §1, last paragraph. Its Agreements bullet ("read by nothing in this MIR … never valid in that name") is the frame's §3 and rule 4; its Development bullet's rule numbers (6, 8, 9, 15) are cited where a rule uses them, Development's fields 5, 11 and 13 kept; Identity rule 4 (a fresh identity hosted by itself) is the reasoning's, 8.3's last bullet.
- **The closing sentence of the tables** ("An act of Money that has a field these tables do not give, lacks a required field, or holds in a field another kind of value than its own, is not a Money act"): the frame's §2 says it of every format; the part says "Every format of this part is closed (the frame, §2): bytes outside it are **not a Money act**".
- **The italic "Every Money act links to a text …"** and "The vault, the routing declaration and the custody declaration link to no text": the part's "The route to a text".
- **Rule 4's two sentences** the frame now says: "Money reads nothing of the agreement: whether such an act counts in the agreement's name is Agreements' to answer (Agreements, §5.6; task K3). Money judges by its own rules and those below it; of what rests on the agreement it answers shown" (the frame, §3 and §4; the part keeps "Whether such an act counts in the agreement's name is Agreements' (task 20; the frame, §3 and §4)"), and "A client that reads Money and not Agreements shows such an act as shown, naming that agreement" (the frame, §3, client conformance).
- **Rule 11's example**: "(on Lightning the payment hash; on-chain the output the transaction created)".
- **Rule 13's** "by its own rules: that cMIP plugs into Agreements' task K1, the words' task", written "plugged into Agreements' body task (task 18)".
- **Rule 17's third bullet**, "An invoice that cannot be paid stays not settled; its signer may give a rail that carries its unit, or close it, not settled (rule 14)": it repeats rules 14 and 15 (8.6).
- **Rule 17's last paragraph**, italic in draft 15: "A receiver's identity is always public: a payee pointer is public. Who may see its receipts is its choice, from counterparties only, the default, to public; public views SHOULD aggregate. A payer's own receipt, made public, is the payer's own choice of disclosure." (8.6).
- **The tasks' sentences** "Tasks 16 and 17 take the next free numbers in Development's table; numbers are never reused" (the frame's §6 table) and "K8 is not reused" (8.2); draft 26's quotation "Anything more (a split, a price per unit, payouts) is in the words and the cMIPs" (Agreements' part to come).
- **The open parameter's example**: "*A payment commitment, one hash over the payee, the amount, the invoice answered and the entry paid, carried on the rail (for Lightning, as the invoice's description hash, signed by the payee's node), is one such way.*" The part lists the payment commitment as an open parameter, without Lightning's way (8.9).
- **The vault's, routing declaration's and custody declaration's three tables**, each one field: one table of three rows, nothing changed in what they hold.
- **The reasoning** (draft 15's companion, section 1, 31 bullets), **the history** (its sections 0 to 0c and 2, draft 14's rules and where they went), **the stated costs** (its section 4: the open invoice after an ending; a stolen key, a cMIP's under tasks 17 and 11) and **the scenarios** (its section 3, walked again in 8.10): the record. Two bullets of the reasoning come from the Control research's 8.1, items 6 and 7 (who writes an agreement's first pointer is the power's cMIP's; the knot between a receipt and its invoice is the whole of what Money keeps of the old accounting): they stay findings, in the record, no rule resting on them.

### 8.4 Draft 15's rules, by number

Rules keep draft 15's numbers in the part; every rule is written. "As written" means draft 15's words, citations in the frame's form.

| Draft 15 | The part | What changed |
| --- | --- | --- |
| Rule 1 | rule 1 | as written |
| Rule 2 | rule 2 | as written; the included commentary added after it (8.8) |
| Rule 3 | rule 3 | as written |
| Rule 4 | rule 4 | "`for`, the agreement's root" → "`for` (§3)"; two sentences the frame says (8.3); "(Agreements, §5.6; task K3)" → "(task 20; the frame, §3 and §4)" |
| Rule 5 | rule 5 | "counts for nothing" → "is **not valid**, naming this rule: it counts for nothing" (8.5); M2: the first condition **invalid** (the lead's answer 2); "as the chain stood for that payment" answered **not shown** where the acts held do not show the order (8.9); the last paragraph rewritten on his answer, "A receipt to the entry the receiver's chain showed at payment counts." out (8.14) |
| Rule 6 | rule 6 | "under which" → "by which"; "(Development rule 9)" → "(Development)" |
| Rule 7 | rule 7 | as written |
| Rule 8 | rule 8 | "by the agreement layer" → "by Agreements" |
| Rule 9 | rule 9 | as written; M2: a receipt naming no rail Module **not valid**, one whose Module answers pending or unknown **unchecked** (the lead's answer 10) |
| Rule 10 | rule 10 | as written |
| Rule 11 | rule 11 | "(Development rule 9)" → "(the frame, §6)"; the example out (8.3); the first bullet's "the other counts for nothing" → "the other is **not valid**, naming this rule" (8.5); M2: the contrary receipt **not valid** (the lead's answer 10) |
| Rule 12 | rule 12 | as written |
| Rule 13 | rule 13 | `serves` widened (8.2); the second paragraph trimmed (8.3); "is shown" bold, as an answer |
| Rule 14 | rule 14 | as written |
| Rule 15 | rule 15 | as written |
| Rule 16 | rule 16 | as written; M2: a refund's receipt MAY name in `paid` the receipt refunded, and the data table's `paid` row says so (the lead's answer 5) |
| Rule 17 | rule 17 | "Before signing" and "Nowhere to pay" as written, the inbox route's citation made exact; the third bullet and the last paragraph to 8.3 (8.6) |

Beside the rules: §2's "The answers" (new, in the frame's words, each citing the rule that gives it); §3's "Types defined by Money" (the four names header 2's C3 gives, numbers the encoding's); §3's header lines, route, C5, matching and "No line" (header 2's); §5's fourth column (8.9); §6's last two items (8.9).

### 8.5 The words given in the frame's list

| Draft 15 | The part | Where |
| --- | --- | --- |
| "valid" (of a receipt, rule 15; "MUST NOT treat a receipt as valid", rule 9) | **valid** | §2; rules 9, 15 |
| "counts for nothing" (rule 5, a receipt failing its conditions) | **not valid**, naming rule 5, "it counts for nothing" kept | rule 5; draft 15's rule 15 already reads a receipt failing rule 5 as not valid ("is valid (rules 5, 9 and 11)"). Its first condition (the Module named against the entry's) is fixed by the receipt and the act it names, which Identity's part would call invalid: the least is written, the question listed |
| "the other counts for nothing" (rule 11, two receipts, the proof deciding) | **not valid**, naming rule 11 | rule 11 |
| "the payee's contrary receipt stays shown beside it" (rule 11) | kept: "stays shown beside it"; **shown** in §2 | rule 11 |
| "is shown, and counts for nothing" (rule 16, a refund route in the payee's receipt) | kept: of a field, no act's answer | rule 16 |
| "invalid" (rule 7) | **invalid**: who signed, against `payee` and `for`, both in the act | rule 7 |
| "not invalid for its signer" (rule 7) | kept | rule 7 |
| "shown" (rules 4, 5, 7, 13, 14, 15) | **shown** | as draft 15 |
| "as shown" (rule 15) | **as shown**; also of the latest pointer (rule 1, the frame's rule 1) | rules 1, 15 |
| "fork" (rules 1, 14) | **fork** | rules 1, 14 |
| "settled", "not settled" (rule 15) | **settled**, **not settled** | rule 15 |
| "closed", "closes nothing" (rule 14) | kept: a fact about the acts held, no answer (§2, **Closed**) | rule 14 |
| "is not a Money act" (the tables' closing sentence) | **not a Money act** (the frame's one wording) | §3 |
| "valid, invalid, pending or unknown" (rule 9) | the rail's four words, kept apart (the frame, §5) | rule 9 |
| "is no specification" (a request rail Module lacking payee or purpose in field 13), "is no rail Module" (rule 9) | kept: statements about a specification (Development), no answer of a verifier; what a verifier answers of a receipt naming such a Module draft 15 does not say (the report, "Flaws found") | §2, rule 9 |
| "the trusted party relied on" (task 6) | "the trusted party it rests on" | §5 |
| "by default" | written beside tasks 16 and 17's defaults (the frame, §5 and §6) | §5 |

No word was stopped. "Unchecked" is not used by draft 15 and is not written: the frame's reader rules 4 and 5 hold for every layer.

### 8.6 Rule 17's lines, read against his test and "client conformance"

- **"Before signing"**: a rule. A SHOULD on the payee's client that no verifier can check, marked *client conformance* by draft 15's heading, as the frame's §3 asks of such a rule. It is no commentary: it says what a client does, not how to use MOR.
- **"Nowhere to pay"**: a rule, the same way. Its last sentence ("The message is a text act like any other: it is no Money act.") is kept inside it: it says that no act of Money is made, which is the format's, not advice.
- **"An invoice that cannot be paid"**: the companion's. It repeats rule 15 (not settled) and rule 14 (its signer may close it); his: "no need to repeat what yeh specs say" (the ledger, "Envelopes' three …", 11 December).
- **The last paragraph** (who may see receipts): the companion's. Its first sentence repeats §3 ("Payee pointers are public"); "Who may see its receipts is its choice" and "counterparties only, the default" repeat §3's "private by default, visible to whom their signer gives them"; "A payer's own receipt, made public, is the payer's own choice of disclosure" repeats the same. "Public views SHOULD aggregate" is the one line that says something more; draft 15 wrote it in italic, as commentary, so moving it changes no rule; read against his test, it misleads no builder into building elsewhere what the protocol does another way. The audit's M23 reads it "still true": it stays so in the record. Listed for the lead (the report, "What needs a choice").

### 8.7 No reliance in Money

M1 read rule 5's sentence "A receipt to the entry the receiver's chain showed at payment counts." as the reason no rule of Money made a receipt depend on a pointer its owner later disowned, and a stranger read the sentence against Identity's rule 34 as a contradiction (the report of M1, flaw 2). His answer: "Not a contradiction, but an unsettled “dispute”." and "Exactly. MOR stops at what it can compute. This is a clear “cannot compute” case. Humans have to settle it, and contest could follow if not settled right." (the ledger, "MOR stops at what it can compute: a payment to a disowned pointer is an unsettled dispute; conversion is an agreement above Money", 11 December, 22:54–23:01). M2 took the sentence out and wrote rule 5's last paragraph on his answer (8.14). Money still holds no reliance: "relied" and "reliance" are not in the part, and "disputed" stands once, as Agreements' answer, named, in rule 5's last paragraph. Rules 4, 7, 14 and 15 answer **shown** of what rests on an agreement.

### 8.8 The commentary against his test

His test: "It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" (the ledger, "Envelopes' three …", 11 December). The lead's (the answers, M2's item 3): the commentary on the two pots "rewritten on his line: MOR stops at what it can compute; a payment to a flow pointer its owner later disowned is a dispute for people to settle; the vault, which only the chain key changes, is the protocol's way to keep money out of a taken signing key's reach. Read against his test, written only as far as it passes." As written, after rule 2:

> *Included commentary.* MOR stops at what it can compute. A thief holding the signing key can point the flow elsewhere until the owner rotates, as with the inbox route (Identity, rule 13); a payment to a flow pointer its owner later disowned (Identity, rule 34) is a dispute for people to settle, of which Money states the facts (rule 5). The protocol's way to keep money out of a taken signing key's reach is not built beside the flow: it is the vault, which only the chain key changes, and the routing declaration that sends payments there, which only that key changes too (rule 3).

Read against his test, clause by clause:

- **"MOR stops at what it can compute."** His words ("Exactly. MOR stops at what it can compute."). Rule 5's last paragraph read alone could lead a builder to compute, inside Money, who bears a payment to a disowned pointer (a reversal, a void, a share); the protocol's way is people, Agreements' **disputed**, and a contest. Passes.
- **The window.** Rule 2 alone could lead a builder to guard the flow where it is (a second approval of a pointer, a delay, a watcher on new pointers). Identity's rule 13 and Envelopes' §4.12 state the same window for the inbox and the encryption key. Passes, as M1 had it.
- **The disowned pointer.** M1's clause on Identity's rule 34 ("the rotation leaves the thief's pointer not valid") is rewritten by the lead's answer 8, through answer 12: the clause now says the payment to such a pointer is a dispute for people to settle, of which Money states the facts (rule 5). Passes, with the first clause.
- **The vault.** The protocol's other way, which only the chain key changes. Passes.
- **The routing declaration (answer 8: kept if it passes, the scribe judging).** Kept. Rule 2 and the vault's definition say the vault changes only with the chain key; they do not say that a payment reaches it. By rule 3, with no routing declaration, a payment lands in the flow. A commentary naming the vault alone would point a builder at the vault and leave the sending to be built beside the flow (a forward, a sweep from flow to vault), when the protocol already has a way: the routing declaration, which only the chain key changes too. That is the case his test names. It is written as one clause.

Not written: his "The key was not kept safe, the vendor did everything right." (the ledger, "Why two keys; a client is published; what a thief signed and another relied on", 11 December), said of an act another relied on, which is Agreements'; and who bears what was paid into the window, which Money no longer answers (8.14).

### 8.9 "At payment": what shows the order

MOR has no clock: "No such thing as a clock on MOR. There is anchoring." (the ledger, 2 December). An act that names another came after it; between two acts neither of which names the other, no order is shown from the acts alone (the frame, §2). A rail payment is no act: it shows in MOR only through a receipt, which names the entry `paid` and comes after it.

M1 found five places where draft 15 reads an order "at payment" that the acts alone do not show, and draft 15 did not say what a verifier answers then (the report of M1, flaw 1). His answer gives no default for before or after: the order is evidence for whoever settles it (the ledger, the MOR lead's reading in the entry cited in 8.7). The lead's (the answers, 1 and M2's item 2): the words are "kept only where a verifier can apply them from the acts held; where the order of a payment against a rotation or a later pointer is not shown, the answer is **not shown**, and the rail's proof or an anchoring, where there is one, is named as what would show it." Each place, revisited:

| # | M1's words | M2's wording | What shows the order to a verifier |
| --- | --- | --- | --- |
| 1 | rule 3, client conformance: "as their chain stands" | kept as written | no verifier reads it: the payer's client, when paying, reads the pointer, the vault and the routing declaration as the acts it holds show them, as shown (the frame, §5, rule 1); a client's own reading, at its own paying, which it can apply |
| 2 | rule 5, the second condition: "counts by rules 1 and 2 as the chain stood for that payment" | kept, and followed by: ""As the chain stood for that payment" is read from the acts held. Where they do not show the order of the payment against a later payee pointer for that payee, or against a rotation that changed the vault or left the pointer out, the second condition's answer is **not shown**, naming this rule, that order being its reason; the rail's proof, or an anchoring (task 11), where there is one, is what would show it." | a verifier applies it where the acts held show it: the receipt's `paid` names the pointer or the vault declaration (it came first), and no later pointer or rotation is held, as shown; or one is held, and the rail's proof, where the rail anchors, or an anchoring of that act, orders the payment against it. Otherwise **not shown**, with that reason. The lead's answer 1 (an ordinary change of pointer) is placed by the same sentence |
| 3 | rule 5: "A receipt to the entry the receiver's chain showed at payment counts." | out, with the sentence (8.14) | nothing left to show |
| 4 | rule 5: "such as a payment made after the change" | out: the custody sentence reads "Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key, for a vault (task 17) (to check)." | the custody cMIP answers with its ground (the frame, §6); no verifier applies an order here |
| 5 | task 17, accepts: "the payee's chain as it stood at payment and after the change" | "the payee's chain as the acts held show it, before the change and after; the rail's proof or an anchoring that orders the payment against the change, where there is one" | what the custody cMIP is handed, each piece something a verifier holds or names |

Revised: five; kept as written, 1; kept with the not-shown sentence after it, 1; out, 2; reworded, 1. Still unshown, and answered so: where the rail does not anchor and no anchoring orders the payment against a later pointer or a rotation, the order stays **not shown**, and rule 5's second condition answers so; that is an answer, no longer a gap. Task 17's default ("with no cMIP declared, rule 5's sentence alone, by default") rested on the sentence that left; no default is written (to check; the report, "What needs a choice"). No "time" and no "clock" is used in the part.

The payment commitment (§6) does not show this order either: it binds the payee, the amount, the invoice and the entry into the rail payment, so that the rail's proof shows what the payment was for; where the payment happened is the rail's. It is carried by the rail and proven by the rail Module's proof (task 6); it is no anchoring, and Money's part needs nothing of the anchoring task to accept it. So Envelopes' commitment sentence, kept "to check" until this part said whether it needs it (E1's fourteen, 5), is not needed by Money.

"Version" (draft 15: five places, one in his quoted warning, which the part does not carry; four in the pointer's rows and rule 1): the pointer's counter of new acts, as Envelopes' part reads its encryption key ("Its "version" is a counter of new acts: nothing is updated (the frame, §1)") and as Identity's part reads the routes act (1 for the first, then the previous version plus one). Written in the `version` row: "a counter of new acts: 1, then the previous version plus one". His: "Nothing is ever updated, it’s new acts." Draft 15 does not say what version 0 or a skipped version is; Identity's routes act calls version 0 invalid. Nothing added; listed.

### 8.10 The scenarios draft 15's companion carried, walked on the part

Ids are letters in brackets; no hash, key or address. [P] is a payee, [Y] a payer, [S] an act of Agreements that makes an invoice due (an assent, or a Statement), [T] Terms, [F] an agreement. The header lines are now the part's M1, M2, M3 and the frame's C1 to C5; the lines draft 15's companion marked "(header to add)" are given: C4 by the route (§3), C5 by `serves`, `answers`, `closes` and `settled by`, M1 from `paid`. A2 (`for`) and A6 (`amount`) are header 2's lines, not yet in the MIR (the report, "What needs a choice").

1. **A pull-rail invoice, settled** (3.1). [P] signs invoice [I], `serves` [S]; [Y] pays on a request rail; [P] brings in receipt [R], `answers` [I]; [P] signs invoice end [E], `settled by` [R]. Rules 7, 3, 5, 6, 9, 13, 15: settled, as shown. Unchanged; [S] is read as "the act of Agreements that makes the invoice due".
2. **A receipt standing alone** (3.2). [Y] pays a vault entry on a push rail and brings in [R], `text` naming a Text act, no `answers`. Rules 3, 5, 9, 11, 12, 13: **shown**, answering nothing. Unchanged. Had [Y] wished not to be named, [Y] would have read the pointer and paid, bringing nothing in: "The best way to give it without signing: skip MOR, straight to wathever payment rail. Only use MOr to fetch the info for the payment" (the ledger, "A credit shows; an unnamed giving skips MOR", 29 November).
3. **Closed without a transaction** (3.3). [E] `closes` [I], no `settled by`: rules 14, 15: closed, not settled. Unchanged.
4. **Parts, as several invoices** (3.4). Three invoices, three receipts, three ends: each settled or not settled whole (rule 15). Unchanged; his: "It really means multiple debts masquerading as one" (the ledger, "Parts of a debt are several debts", 29 November), read in his labels of 30 November.
5. **A payment below its invoice** (3.5). [R] moved 3,000 against 5,000; [E] names [R]: closed, not settled (rules 14, 15). Unchanged.
6. **A payout for an agreement** (3.6). [F]'s pointer [PF] and invoice [I1] are made for [F] (`for` at inside key 11); Money shows them, naming [F]; whether they count in [F]'s name is Agreements' (task 20, draft 15's K3). Unchanged but for the task's number and where `for` sits.
7. **An invoice for a million addressed to someone who agreed to nothing** (3.7). Rules 7, 8: it binds nobody; M3 shows `serves nothing you signed`. His: "I mean someone could adresss me an invoice for 1M USD, I have no reason to pay it if it sits alone" (the ledger, "Invoices and receipts", 30 November). Unchanged.
8. **An invoice a taker signs for a payee agreement** (3.8). The taker signs [I], `payee` [F]'s root, `for` [F], `serves` [S]: rule 7, not invalid for its signer, shown, naming [F]; M1 shows `agreement` and [F]'s root, and its comparison `the agreement's own pointer`; M3 shows `serves an act you signed` to [Y]. Whether [I] counts in [F]'s name: Agreements', task 20. Unchanged.
9. **A receipt answering it** (3.9). Settled, as shown, as far as Money's rules reach; shown for [F]'s name (rules 5, 9, 11, 13, 14, 15). Unchanged.
10. **A stranger's invoice for an agreement** (3.10). As 8, Money cannot tell the stranger from the taker, and answers neither valid nor invalid in [F]'s name; the variants (`payee` an identity, `for` an agreement; `payee` one root, `for` another) are **invalid** by rule 7, on who signed. Unchanged.
11. **An open invoice after an ending** (3.11). Money's answers do not change when [F] dissolves (rule 4); what [Y] sees before paying is Agreements' and the header's (`dissolved`, header 2). A stated cost of Agreements' making; nothing in the part. Unchanged.
12. **A refund, paid against an invoice** (3.12). [D], a Statement made for [F], makes 5,000 owed back; [Y] signs invoice [IR], `serves` [D]. Draft 15 read [D] "by act id, as a fingerprint"; the part's widened `serves` names it in its own words: "the act of Agreements that makes this invoice due". The refund route (rule 16) as before. This is the case for which the row was widened ("Ok, widen it").

All twelve still apply; one (12) reads better; none needs a rule the part lacks.

### 8.11 What an end does to a payee pointer and a vault

Reported, as the rules already decide it; nothing written (the answers to I3, item 4; I4's report, "For Money's part").

- **The pointer.** It changes with the signing key (rule 2). After the end, every act bound to the end's rotation or a later one is not valid (Identity, §4.7; everyday check 2), so no new pointer counts: the last one stands, and rule 1 still gives it as the latest.
- **The vault, the routing and custody declarations.** They change only by a rotation (rule 2), and no rotation after the end counts (Identity, "Which rotation counts", 6): they stand as last declared.
- **A payment to an ended identity.** Rule 5: the pointer or vault entry counts by rules 1 and 2 as the chain stood for that payment, and the chain no longer changes. A receipt to the last pointer's entry is valid where it passes rules 5, 9 and 11, as the rules decide; nothing of Money reads the end. A payer's client implements Identity (the frame, §3) and holds the end beside the pointer; Money gives no rule telling it.
- **What the ended identity can no longer sign.** No invoice, receipt or invoice end bound after the end counts. So its open invoices stay not settled, unless one made for an agreement is closed for it by another acting for that agreement (rule 14), and receipts of payments to it can be brought in only by their payers (rule 11).

### 8.12 The waiting lines

No line of the frame or the three parts carries the mark "waits on Money": the frame's convention ("a line marked 'waits on' a layer") was used for Envelopes and Development. Read as waiting on Money: every line that cites Money's part or rests on a Money rule, sixteen, each confirmed or corrected in place, or left and listed; nothing else of theirs touched.

*The frame (10).* §2, "a unit" among the specifications → confirmed (Money, §2, **Unit**). §4 `for`, any act but an act of Identity → confirmed (Money, §3 and rule 4). §4 `text`, "Money's acts by `text`, or through the act they serve, answer or close" → confirmed (Money, §3, "The route to a text"). §5, "Of an invoice, **settled** or **not settled**: Money's part says when." → corrected: "(Money, rule 15)" added. §5, the rail's four words, "(Money's part)" twice → corrected: "(Money, §2 and rule 9)" and "(Money, rules 9 and 10)". §5, reader rule 3, "checked as Money's part says" → corrected: "(Money, rules 5, 9 and 11)" added. §6, **Module**, "a rail" → confirmed (Money, §2, **Rail Module**). §6, the table's rows 6, 7, 16 and 17, and "8, 9, 10" → confirmed (Money, §5). §7, "An amount is shown in Money's terms." → corrected: "(Money, §2)" added. §7, "No line", "the payer, or a gift" → confirmed (M1 to M3 carry neither; the M3 row says the invoice's `to` takes no line).

*Identity's part (2).* §2, **Home receipt**, "(The frame's "receipt" is Money's; Identity's is the home receipt, so named here.)" → confirmed. §2, **Declaration**, "The layers' parts and cMIPs' specifications define the kinds" → confirmed: Money defines three, of `MONEY`, their numbers open (Money, §6).

*Text's part (1).* §1, "Every act of Envelopes, Money, Agreements and Development links …" → confirmed (Money, §3).

*Envelopes' part (3).* §5, "Anchoring", "as rails are Modules under the payment cMIP (Money)" → corrected: "(Money, task 6)". §2, **bare bake**, "named by the payment", and rule 23, "(a payment naming the bake, Money)" → **left and listed**: no field of Money's acts names a bake; a receipt can name one only in `refs`, which no part reads beyond "look at this" (Envelopes, rule 20). Rule 23's "paid to the uploader's payee pointer (Money)" → confirmed as rule 2 has it, with DubPay's Mo5 listed (rule 3's routing). §5, task 11's "a commitment an act determines under its specification (to check)" and "Anchoring"'s commitment sentence "(to check: the companion, 7.4)" → **left and listed**: Money's part does not need them (8.9); whether they stay is Envelopes', and dropping them would change what task 11 accepts.

### 8.13 Citations to change

- **Draft 26** (at 3d887056): §2's "Money, draft 15" → Money's part; its "the Terms, or the assent, the invoice serves (Money, rule 13)" → "the act of Agreements that makes the invoice due (Money, rule 13)"; "(Money, rule 4)" and "(Money, rule 11)" (§2, §3.1 **Settlement**, 5.9.1) stand; "Money's value form … (Money, §2)" and "it points to Money's sockets (Money, §2)" (§4.2 `amount`, 5.9.2) → "(Money, §2, **Amount**; §3)" and "(Money, §5)"; K1's row, "where Money settles an obligation by an invoice end" → stands (Money, rules 14 and 15); `for` as Money's own field → the frame's §4 (as E1 listed). The K-letters leave with Agreements' part.
- **Header 2** (at e60cc942): M1, M2, M3 → Money's part, §3; its "(Money rule n)" → "Money, rule n"; M3's "(draft 26, §4.3)" and "as beside A2 (listed)" → "(Agreements)" and gone; A2's "Money's own field until the MICS gives it as a field common to every layer" → the frame's §4; A6's Money rows and A2's Money rows wait (the report).
- **The Dubs**: DubLaw N1 (the keys: still open, the part's §6); N3 (rule 16 stands); N4 (no Control socket: gone, as the ledger has it); DubPay Mo1 (the custody declaration: written, §3), Mo2 (the payer's good faith: rule 5's sentence and task 17), Mo3, Mo4 (the refund route: rule 16 as written), Mo5 (rule 2 against rule 3: listed), Mo6 (where the conversion cMIP is named: task 7 left the core, on his answer; 8.15), Mo7 (`refs` and `prev` on Money acts: every act is in Envelopes' shape, §3), Mo8 (rule 11), Mo9 (a rail's fee: nothing in draft 15 or the part); M1 (the encoding: §6), M2 (`for`: the frame's §4); DubWeb 14 (the declarations are named in Money's part, §3), 19 (rule 11's "which payment" is the rail Module's answer).

### 8.14 The disowned pointer, walked on the part as it now reads

His: "Not a contradiction, but an unsettled “dispute”." and "Exactly. MOR stops at what it can compute. This is a clear “cannot compute” case. Humans have to settle it, and contest could follow if not settled right." (the ledger, "MOR stops at what it can compute: a payment to a disowned pointer is an unsettled dispute; conversion is an agreement above Money", 11 December, 22:54–23:01). Rule 5's last paragraph, before (M1):

> A receipt to the entry the receiver's chain showed at payment counts. Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key (task 17), and only what the sentence before does not reach, such as a payment made after the change; with none declared, that sentence alone.

After (M2), two paragraphs and a third before them (8.9, place 2):

> Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key, for a vault (task 17) (to check).
>
> The receipt states, by its rail Module, that the payment happened (rule 9). Where the pointer or vault entry it paid is one its owner's rotation left out or disowned (Identity, rule 34), Money states both and answers no more: it does not say that the receipt goes toward anything, and it does not say that it is not valid for the disowning. An invoice is settled only by an invoice end (rule 15), which is the payee's to sign (rule 14). Whether an obligation the payment was made for is met, not met or disputed is Agreements' answer, **shown**, naming the agreement (rule 4).

The custody sentence stands as a paragraph of its own, before the last, so that the last paragraph carries no "counts": the lead's item 1 keeps the custody cMIP's "which receipt counts", task 17's one question, and the check asks for no "counts" in the last paragraph; the two meet only in layout (the report).

The walk. Ids are letters in brackets; no hash, key or address. [P] a payee, the owner; [X] a thief holding [P]'s signing key; [Y] a payer; [T] Terms; [S] [Y]'s assent to [T]; [I] an invoice [P] signed, `serves` [S]; [Q] a payee pointer [X] signs in [P]'s name, `previous` [P]'s last pointer; [R] the receipt [Y] brings in, `answers` [I], `paid` [Q]; [K] [P]'s rotation, which leaves [Q] out.

1. **Rule 9.** [R]'s rail Module answers its proof valid: the payment happened, its amount, the entry it reached. The rail's words, kept apart.
2. **Rule 5, the first condition.** The rail Module [R] names is the one [Q]'s rail names, and the entry reached is [Q]'s: met. Had it failed, [R] is **invalid**.
3. **Rule 5, the second condition.** [Q]'s `payee` names [P]. As the chain stood for that payment: the verifier holds [K]. [R] names [Q], so [Q] came first; nothing among the acts orders the payment against [K]. The answer is **not shown**, naming rule 5, that order being its reason; an anchoring of [K], or the rail's proof where the rail anchors, is what would show it. Shown with [K] after the payment: met. Shown with [K] before it: not met, and [R] is **not valid** by this condition (the report, "What needs a choice", 1).
4. **Rule 5, the third condition.** The entry rule 3 gives, from [P]'s routing declaration as the payer saw it.
5. **Rule 5, the last paragraph.** [Q] is one [P]'s rotation left out (Identity, rule 34): [Q] is **not valid**, naming that rule and [K]. Money states both: [R], which states by its rail Module that the payment happened, and the leaving out. It answers no more.
6. **Rule 15.** [I] is settled only by an invoice end, [P]'s to sign. [P] signs none: [I] is **not settled**, as shown. Were [P] to sign one naming [R], rule 15 would apply to it as to any invoice end: that is [P]'s to sign.
7. **Where Money ends.** Here: "cannot compute". What follows is not Money's. It goes to [P]'s invoice end (rule 15), which [P] signs or not; and to Agreements: whether [Y]'s obligation under [T], for which [R]'s payment was made, is met, not met or **disputed** is Agreements' answer, shown by Money, naming the agreement (rule 4). The lead's (the answers, M2's item 5, for Agreements' part): "an obligation whose payment landed on a pointer its payee disowned is **disputed**; a contest (task K7) may follow." The lead's reading in the ledger: "outside an agreement nothing was owed": an [I] serving nothing leaves Money's answers as all there is.

His lines of the day the lead read this by (the ledger, 11 December): "A receipt states via the module that it has been paid"; "The key was not kept safe, the vendor did everything right." The first is rule 5's last paragraph's first sentence; the second is said of an act another relied on, Agreements'.

### 8.15 Task 7 leaves

His: "I think conversion is an agreement built above money." and "Agreed" (the ledger, "MOR stops at what it can compute: a payment to a disowned pointer is an unsettled dispute; conversion is an agreement above Money", 11 December, 22:54–23:01). The lead's (the answers, 13 and M2's item 4): "**Task 7 leaves** the part's table and the frame's §6; its number is not reused; the frame's count of tasks follows."

Draft 15's task 7, quoted once (draft 15, "Tasks handed to cMIPs", at 6fda2ee4):

> | 7 | Conversion | How is a conversion priced and evidenced? | a conversion service's stated rate, and a payment received on one rail or unit | how the service's onward payment on another rail or unit is evidenced, as invoices and receipts of its own |

What left, by line:

- **The part, §1**: "It hands four tasks to cMIPs: payment (task 6), conversion (task 7), routing (task 16) and custody (task 17), §5." → "It hands three tasks to cMIPs: payment (task 6), routing (task 16) and custody (task 17), §5."
- **The part, §5**: "Money's tasks are 6, 7, 16 and 17 of the one numbering" → "Money's tasks are 6, 16 and 17 of the one numbering"; "Where the conversion cMIP is named is open (§6)." out.
- **The part, §5's table**: the row "| 7 | Conversion | … | the conversion service, for its stated rate (to check) |" out.
- **The part, §6**: "**Where the conversion cMIP is named** (task 7): no field of this part names it (to check)." out.
- **The frame, §6**: the row "| 7 | Money | Conversion |" out; after "One numbering for the whole document; a number is never reused." one sentence added: "Number 7, given to a task of Money's in its earlier drafts, which left the core, is not given here, and never reused." The frame gives no count of tasks after its table: nothing else follows.

The frame's other lines are untouched; its row "8, 9, 10 … given by Development draft 12 to tasks of the earlier texts of Agreements and Money" stands. M1's flaw 5 ("Task 7 is named by no field") is resolved by the leaving. A conversion is built above Money as an agreement, its invoices and receipts Money's own acts; nothing of it is written in the core.

### 8.16 M1's flaws, resolved or carried

| # | M1's flaw | Now |
| --- | --- | --- |
| 1 | The order "at payment" | resolved: his "no default", the lead's answers 1 and M2's item 2: **not shown**, with what would show it (8.9) |
| 2 | Rule 5 and Identity's rule 34 | resolved: his, "Not a contradiction, but an unsettled “dispute”." (answer 12): rule 5's last paragraph (8.14) |
| 3 | The bare bake | carried: answer 4, a payment to its uploader, listed for Envelopes' next pass |
| 4 | Rule 23 against rule 3 | carried: Envelopes' next pass (DubPay Mo5) |
| 5 | Task 7 named by no field | resolved: his, task 7 leaves (answer 13; 8.15) |
| 6 | An invoice's `to` and Envelopes' outside `to` | carried: the codemeister's |
| 7 | Rule 5's first condition | resolved: answer 2, **invalid** |
| 8 | "is no rail Module", pending or unknown, the contrary receipt | resolved: answer 10, **not valid**, **unchecked**, **not valid** (rules 9 and 11, §2) |
| 9 | Version 0, or a skipped version | carried: answer 11, the part says nothing |
| 10 | The vault's declaration kind | carried: the encoding's (§6) |
| 11 | A refund receipt | resolved: answer 5, `paid` may name the receipt refunded (rule 16, the data table) |
| 12 | Forks by `closes` and `previous`; rule 1's kept side | carried: answer 11, the part says nothing |
| 13 | Development | carried: Development's part |
| 14 | Rule 3's "the bytes the payer sees" | carried |
| 15 | The tasks' fourth column | carried: answer 9, kept, to check |

Resolved: 6 (1, 2, 5, 7, 8, 11). Carried: 9.

## 9. Agreements' part

*The scribe's session A1, 12 December 2026. A record of work, not a decision: what left draft 26 and where, each rule of draft 26 and where it stands in the part, the K-letters and the frame's numbers, the words given, the new rule's reasoning as the ledger gives it, the collision on `for`, the scenarios draft 26's companion carried, walked on the part, and the sixteen "time" places. No verifier reads this; nothing in it binds.*

The part is `docs/mir/MIR.md`, "Agreements", after Money's part. Its sources, by short name:

- **draft 26**: `docs/agreements-from-scratch/draft-26.md` at 3d887056 on claude/agreements-from-scratch (pull request 292; 311 lines, 14,930 words), the record, read whole and not edited; its companion (section 8, the forty-eight scenarios) and report at the same commit;
- **encoding 3**: `docs/agreements-from-scratch/encoding-3.md` at 6c4d9125 on the same branch, the record of the bytes, read whole and not edited; its E-rules cited by number;
- **the ground**: `docs/lead/notes/2026-12-12-ground-for-agreements.md` (the MOR lead, 12 December 2026, 09:00): the eight changes, each on his line, the formats and the collision, what the bare minimum takes out; every line the lead's, to check, but where it quotes him;
- **the answers**: `docs/lead/notes/2026-11-30-answers-p15.md`, "P20's eight", 2; `2026-11-30-answers-impact-sheet.md`, "The codemeister's six", 2 to 4; `2026-12-11-answers-identity-and-client-audit.md`, I3's items 6 and 7; M2's report (`docs/mir/report.md` at 725019cb), "For Agreements' part"; T1's and E1's lists in this file, 6.11 and 7.11;
- **the ledger**: `docs/decisions.md` on main (ffbeb10), entries named by heading and date, each read whole, his words quoted exactly, its "Arrived at (to check)" lines the lead's;
- **header 2**: `docs/header/header-section-draft-2.md` at e60cc942 (pull request 433), its lines A1 to A8, its routes table, "The chain's fields" and "No line"; its companion's ten Agreements rows of "What each layer's rewrite must add";
- **the audit**: `docs/reviews/fable-mics-audit.md` (pull request 567), rows A1 to A48 and the rows of other letters naming Agreements; the Dubs' stand-in rows DubLaw A1 to A5 and DubPay A1 to A6, read in a shallow clone of Dubsar at cb9f4fe; each a finding, not a decision.

### 9.1 The rule, and what it took out

The rule the part is written by is his: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" (the ledger, "Ready to truly write", 10 December), and "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it" (the ledger, 29 November). Read by the lead's four (acts, sockets, answers, guarantees): the part keeps what an ingredient is, what each socket is given and must answer, the words a verifier may give, and what no cMIP may break; what a cMIP does with an ingredient is not written. Draft 26's 14,930 words become 16,247 words in the part, 311 lines become 383: the part is longer than the draft in words because encoding 3's tables and CDDL, the header's eight lines, and the four owed answers now stand inside it, where draft 26 pointed to encoding 3 and to the header (the report gives the counts by section).

**What the bare minimum took out of draft 26** (where each went): §0 Introduction, all but his two quotations (the frame's §8 carries them too; the rest, "more a language used to decide how to agree", is one sentence of included commentary); §1 Purpose's five verbs ("State, Sign, Deliver, Order, Control": Control is gone from the ledger, "Control gone", and the four others are the MICS's chapter names, which the MIR does not keep) and its worked explanation; §2 Dependencies, rewritten as the part's §1, second and third paragraphs (what the part reads from each layer), with "witness act", "kept because another relied on them (rule 34)", succession and "Development, task 11" for anchoring corrected to the document as it stands (Identity has no reliance and no succession; anchoring is Envelopes' task 11); §3.4 "Order and time" whole (the sixteen places, 9.9); §3.6's explanations of each answer, kept as one paragraph of §2 ("The answers") and "A task's output"; §4.1's prose on each kind of value, replaced by encoding 3's tables and CDDL; §4.4's cases, kept as "One fault, one rule" with each case's reasoning gone; the reasons under each rule ("why this and not that"), every example, every "the old case", every citation of a pass (P6 to P20) or of a lead's reading by its number; the K-letters; §7's explanations of each open parameter. Every scenario is here, 9.8.

### 9.2 Draft 26's rules, by number

Every rule of draft 26, by number: **written** (in the part, under the same number, trimmed), **moved** (its content stands elsewhere in the part or the MIR), or **listed** (not written; where it went).

| Draft 26 | In the part | Note |
| --- | --- | --- |
| 5.1.1 | written | |
| 5.1.2 | written | the codemeister's 3 placed: "x is not shown as having signed, as shown" until every signer's act is held (to check); "One level" kept |
| 5.2.1 | written | |
| 5.2.2 | written | the explanation of "the Text act comes first" cut to one sentence |
| 5.2.3 | written | "left unread" is written as "not read… a verifier names each entry it did not read": not an answer word (9.5) |
| 5.2.4 | written | |
| 5.2.5 | written | "disowned by its signer's key change" → Identity, rule 34; "Terms stand, unchecked as to their words" → "whether they are invalid under 5.2.2 is unchecked"; the disputed case pointed to 5.12.10 |
| 5.2.6 | written | |
| 5.3.1 | written | |
| 5.4.1 | written | "complete" is bold in the part as its one definition; "not shown as complete" is the frame's not shown with a reason |
| 5.4.3 | written | |
| 5.4.5 | written | "shown as cancelled" → "shown with the counter signature that cancels it" (9.5); its "The order" paragraph (a fork of a counter signature against the completion, since P16 a plain cancel) written as the one sentence P16 left |
| 5.5.1 | written | |
| 5.5.2 (a), (c), (d), (e), (g) | written | (c) and the K4 row without "a time": "an act, with who signed it, or what it read from the anchoring the Terms name, as anchored" (9.9) |
| 5.5.3 | written | the disputed obligation added, on his line (9.6): "not dissolved, with the reason 'an open obligation is disputed'" (to check) |
| 5.5.4 | written | |
| 5.5.5 | written | "the clock orders" → "the anchoring the Terms name orders"; "Two anchored at the same point are the anchoring's to order" kept as draft 26 has it |
| 5.6.1 (a), (b), (c) | written | |
| 5.6.3 | written | "hand their voice" → "delegate"; "agent" → "delegate"; the mandate named by the frame's word |
| 5.6.4 | written | the codemeister's 2 placed: an act not anchored to the Terms' anchoring is "not shown as counting through those Terms, as anchored, with the reason that it is not anchored to the anchoring the Terms name" (to check); "place against the time" → "place against it" (9.9) |
| 5.7.1 | written | |
| 5.7.2 | written | |
| 5.8.1 | written | |
| 5.8.2 | written | |
| 5.8.3 | written | P20's 2 placed: an act at none of the keepers named is "not shown at the where, naming the keepers asked"; "not valid" is for some of several |
| 5.8.4 | written | |
| 5.8.5 | **rewritten** | on the lead's three (9.9): one anchoring for every reader; acts count once anchored; no other anchoring; plus "Provisional until anchored", which carries the codemeister's 4 (an obligation under provisional Terms is not shown, "not yet anchored") |
| 5.8.6 | written | "no condition in time" → "no condition on one [an anchoring the Terms do not state]" |
| 5.9.1 | written | "never by the receipt's own time" → "and through nothing the receipt itself carries" |
| 5.9.2 | written | "the cMIP that judges that act" → "the cMIP that checks that act" |
| 5.10.1 | written | |
| 5.10.2 | written | |
| 5.10.3 | written | |
| 5.10.6 | written | |
| 5.10.7 | written | |
| 5.12.1 | written | |
| 5.12.2 | written | |
| 5.12.3 | written | |
| 5.12.4 | written | |
| 5.12.5 | written | |
| 5.12.6 | written | |
| 5.12.7 | written | placed after 5.12.10 in the text, so that the new rule sits beside 5.12.6 as the ground asks; numbers unchanged |
| 5.12.9 | written | client conformance, kept as draft 26 marks it |
| 5.12.10 | **new** | the MOR lead's proposal, to check (9.6) |
| 5.13.1 | written | |
| 5.13.2 | written | |
| 5.13.3 | written | "places an act in time, not after another act" → "places an act against what its Module reads, not after another act" (9.9); its head "Shown after" is now "Act B after act A", the term being defined in §2 |
| 5.13.4 | written | "not shown after" written as the frame's not shown with its reason |
| 5.14.1 | written | |
| §3.1 to §3.3, §3.6 | moved | the part's §2, definitions only |
| §3.4 | listed | gone whole (9.9) |
| §4.1 to §4.4 | moved | the part's §3, encoding 3's tables and CDDL; "One fault, one rule" |
| §6 K1 to K9 | moved | the part's §5, tasks 18 to 24 (9.3) |
| §7 | moved | the part's §6, with the collision and the keeper's identifier added as open |

The numbers draft 26 does not give (§3.5; 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.5.6, 5.6.2, 5.10.4, 5.10.5, §5.11, 5.12.8; case 4; K6, K8) are not given in the part either, and its head says so.

### 9.3 The K-letters and the frame's numbers

Draft 26 named its tasks by letters; the frame numbers every task of the core in one numbering (the frame, §6). The part uses the numbers alone; this table keeps the letters for the texts that still carry them (draft 26, encoding 3, the vectors on claude/verifier-3, the Dubs' stand-in rows, the freeze test suite v38).

| Draft 26 | Task | The frame's number | The socket |
| --- | --- | --- | --- |
| K1 | Body | 18 | Terms, `body`, the socket beside the words |
| K2 | Completion | 19 | Terms, `completion` |
| K3 | Power | 20 | Terms, each entry of `powers` |
| K4 | Ending condition | 21 | Terms, `condition` |
| K5 | Spot | 22 | Terms, the socket of each role in `parties` |
| K6 | (not given since the clean pass: the legs' task) | none | none: the legs left with Control |
| K7 | Kind | 23 | Statement, `kind`, where it is a socket |
| K8 | (not given since the clean pass) | none | none |
| K9 | Keepers | 24 | Terms, the keepers' socket (key 20) beside `keeper` |

The frame's reader rules sent here: G8.2 (a time inside an act is its signer's claim) leaves altogether: the part reads nothing inside an act as a time, and what a cMIP reads from an anchoring is that cMIP's (task 21's row; 5.8.5), so there is no rule for it to be. G8.4 (fillings and legs reported with whoever confirmed them) stands for fillings in task 22's trust column ("whoever the cMIP names as confirming") and in 5.10.7 ("A verifier MUST name, with each filling, the Terms its proof names"); its legs half left with K6.

### 9.4 What was removed, each with his line

| What | His line | Where it stands now |
| --- | --- | --- |
| "time", sixteen places, with their explaining | "But why in Mor documents? It explains cMIPs stuff"; "Yes, the core documents should only state the bare minimum." (the ledger, "Time is the cMIPs' business", 10 December) | 9.9; the three guarantees in 5.8.5 |
| "clock" (one stood in draft 26, in its Numbering note on a retired field; the scenarios' "clock" read as 9.8 says) | "No such thing as a clock on MOR. There is anchoring." (2 December) | 5.8.5 |
| "hand their voice", "agent" (5.6.3), "judges" (5.9.2) | "please, use my language" (the ledger, "The core's words") | "delegate", "delegating", "checks" |
| the K-letters | the frame's one numbering (the ground, line 3) | 9.3 |
| §0's introduction beyond his two quotations; §1's five verbs; the reasons, examples and pass citations under each rule | "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"; "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" | this companion; draft 26 stays the record |
| "witness act", "kept because another relied on them (rule 34)", succession, "Development, task 11" for anchoring (§2) | the document as it now stands (Identity's part; Envelopes' part) | the part's §1 |
| `acks`, `objects` on an Agreements act | encoding 3, E3 | §3, "The act around the payload" |
| "It is not Identity's 'disputed'" (§3.6) | "Disowning stays in Identity; relying moves to Agreements" (11 December): disputed is Agreements' alone | the frame's §5; 5.12.10 |

### 9.5 The words given

Each of draft 26's own answer words or phrases, and what the part says in the frame's closed list (the frame, §5):

| Draft 26 | The part | How |
| --- | --- | --- |
| "left unread" (5.2.3, §4.1) | "not read… a verifier names each entry it did not read" | not an answer about an act but a note on an entry; no answer word is needed (to check) |
| "unchecked as to its words" (5.2.5) | "whether the Terms are invalid under 5.2.2 is **unchecked**, with a note of what is lacking" | the frame's unchecked, with its object named |
| "not shown at the where" (5.8.3) | "**not shown** at the where, naming the keepers asked" | the frame's not shown with its reason |
| "not shown after" (5.13.4) | "**not shown** as after them where…" | the same |
| "shown as cancelled" (5.4.5) | "**shown** with the counter signature that cancels it" | the frame's shown, with what is shown beside it |
| "complete", "not shown as complete" (5.4.1) | **complete** is defined once in 5.4.1 as a state of Terms (the check under the completion socket answers valid), and "not shown as complete" is the frame's not shown with its reason | a defined word, not an answer word |
| "provisional" (5.8.5) | kept: Terms "are provisional until their own anchoring to it is shown" | Identity's part bolds **provisional** (its §2, under **Final**), so the part uses the word without a second definition; the sense is the same: counted from the later of two anchorings |
| "stopped", "both tips stop" (5.12.3) | kept as a head, "Both tips stop", and read as "neither tip counts, and nothing built on either tip counts" | not an answer word |
| "disputed" | the frame's **Disputed**, given its when in 5.12.10 | the one answer word the part alone gives |
| encoding 3's "rejected", "pass", "unknown", "cannot open", "not this encoding" | "not an Agreements act" (E-rule named), "shown", "unchecked", "held and cannot be opened" (Envelopes, rule 10), "no act of this part" | the checker's words are not the verifier's answers; the part uses the frame's |

The part's own bold terms, each defined once: Statement, kind, assent, counter signature, contest, resolve, the words, settlement, signature of an agreement, party, role, author, known party, unknown party, spot, filling (filled, proof), counts in a signer's name, power, sort, pair, line, ending condition (condition), attempt to dissolve, obligation, closing pointer, tip, shared act, branch, set aside, built on a tip, shown after, keeper, stated where, not an Agreements act, complete, and the labels of §3 and §4. Human words used as core terms, for the standing check: "party", "author", "spot", "filling", "power", "line", "tip", "branch", "keeper", "obligation", "contest", "resolve", "disputed", each his from the ledger (27 November to 11 December) or draft 26's, none new in this session but "disputed", which is his ("it makes sense to consider it disputed").

### 9.6 The new rule, 5.12.10, and its reasoning as the ledger gives it

The rule is the MOR lead's proposal (the ground, line 4; I3's item 7), written as the lead proposes it, to check, and nothing added. It is quoted whole in the report. His words it rests on, in order (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December, 11:26–12:43, and "MOR stops at what it can compute", 11 December, 22:54–23:01):

- "Let’s unwrap it a second… The idea was to give a way to refute acts made under a stolen signing key. Since acts can be disowned the rely is used to ensure that nobody can simply rotate and cancel something someone relied on. What happens when an act is disowned by the maker and relied on by another? It creates a situation needing to be solved by humans instead of code. So far so good?"
- "I’m still simply following yeh thread, not defining anything… But, if relied on it makes sense to consider it disputed. It exists, one person sees it as valid the other wish it was not. Who can rely?"
- "If I wish to store an act, I can simply repost it. That simply ensures the act is still visible to me, via my relays. The Who and the what combined might be the best approach. Who: only a person that interacted with the act in a “meaningful way. Let,s be honest, this is truly a problem with agreements because they are the only acts that create obligations."
- "Agreed. It”s the only layer that needs it."
- "Let”s stay with it a lil bit longer… I pay because I have agreed to take the unknown party obligation from an agreement. The signature is linked to the agreement. The invoice and the receipts are both linked to the agreement. Correct?" Then: "So, the dispute is the agreement and all that follows"
- "Not a contradiction, but an unsettled “dispute”." Then: "Exactly. MOR stops at what it can compute. This is a clear “cannot compute” case. Humans have to settle it, and contest could follow if not settled right."

How each point of the rule rests on them (the lead's reading, to check): *who* ("another party's act rests on it", read as 5.12.6 reads "rests on") is his "only a person that interacted with the act in a “meaningful way", given in the core's one computable form of interaction, a naming; *what* ("an act made within an agreement, or a payee pointer a party's receipt paid for it") is his "the dispute is the agreement and all that follows" and his "unsettled “dispute”" of the paid pointer; *the answer* (disputed, naming the disowned act, the rotation, the act that rests on it and its signer) is his "It exists, one person sees it as valid the other wish it was not"; *what follows is disputed with it* is "and all that follows"; *neither met nor not met* is his "cannot compute"; *where no one relied, Identity's answer alone* is the lead's reading of "Who can rely?" with Identity's rule 34, which keeps no reliance; *the core settles nothing, a contest may follow* is "Humans have to settle it, and contest could follow if not settled right."

The three places beside it: **5.12.6** ("What others relied on stands") is not changed: it protects an act built on a set-aside tip; 5.12.10 borrows its reading of "rests on" and nothing else, and a disowned act is no tip of a fork. **5.2.5** (words whose Text act is disowned): written: the Terms stand, whether they are invalid under 5.2.2 is unchecked with that reason, and whether they are disputed is 5.12.10's. It needed no decision: 5.2.5 already said the Terms stand. **5.5.3** (not dissolved while an open obligation is not met): written, as "an obligation that is disputed (5.12.10) is neither met nor not met: while one is open, the agreement is not dissolved, with the reason 'an open obligation is disputed'", marked to check: the lead's "neither met nor not met" leaves open whether a disputed obligation blocks dissolution, and the part writes the least that keeps 5.5.3's own rule ("If open obligations are not met, the agreement cannot be dissolved") from being read as letting a disputed one through. It is the one place where the rule's words alone did not say what 5.5.3 must answer; it is listed as a question, not stopped, because the alternative (a disputed obligation lets the agreement dissolve) would decide more.

The one sentence of included commentary under his warning ("An act disowned by its maker and relied on by another party is disputed (5.12.10): the core settles nothing of it; humans settle it, through the cMIP the Terms plugged in, and a contest (task 23) may follow.") is judged to pass his test: without it, a reader of Identity's rule 34 and the frame's "Disputed" could build a settlement into the core, where the protocol has the contest and the cMIP.

### 9.7 The collision on `for`

The frame (§4) gives `for` as a field common to every act but an act of Identity, and Envelopes' part writes it at the inside's key 11 (its inside CDDL: `? 11 => hash ; for: the root of the agreement the act is made for (the frame, §4)`, marked "its key is the scribe's number, to check (§6)"; its §6: "The keys of `for` and of the bake's `text`… inside key 11 and the bake's field 9 are the scribe's numbers, to check"); Money's part writes `for`… "at inside key 11 (Envelopes, §3)"; the frame's §9 lists "The keys of `for` and `text`… the encoding's". Encoding 3 gives a Statement its own `for` at payload key 4, as `who = [2, root: hash]` (E11), gives Terms no `for` at all, and its vectors on claude/verifier-3 are built on that. The ground: "The formats come from encoding 3 and the bytes do not move: the known collision on `for` (the frame's common field at inside key 11 against encoding 3's own) is set out and not resolved."

The part is written with encoding 3's bytes: Statement key 4, Terms none. The places that say otherwise, each listed and not touched: the frame, §4 (`for` on any act but Identity's: a Terms act would then carry it, which encoding 3 does not write) and §9 (the key); Envelopes, §3 (inside key 11) and §6; Money, §3 (`for` "at inside key 11"), whose own acts' `for` the vectors do not yet carry. What a resolution would decide, for the codemeister and the MOR lead: whether a Statement's `for` is the common field, written once (at the inside's key 11 for every layer, the payload key 4 retiring), or a field of its own beside the common one; and whether Terms may carry the common `for` (an agreement made for another agreement), which draft 26 never allowed. Until then a verifier reading a Statement's `for` reads payload key 4; whether it also reads inside key 11 is open (the part, §6; the report, "The formats").

### 9.8 The scenarios draft 26's companion carried, walked on the part

Ids and abbreviations as draft 26's companion gives them (T1, T2 Terms acts; A(x, T) an assent; CS a counter signature; CP(T1) a closing pointer naming T1; R a resolve; CT a contest); "clock C" read as "the anchoring C the Terms name" and "per clock" as "as anchored", as P20 read them; K-letters read by 9.3. Each scenario is given as the part answers it; "unchanged" means every answer of the companion's last reading (P20, or P19 where P20 did not touch it) is the part's.

1. **8.1 A withdrawal against the completing assent.** Unchanged (5.4.5, 5.4.1): the CS is not shown after the completing assents, so it cancels, and T1 is not shown as complete until a new assent; no fork.
2. **8.2 Ana's month.** Unchanged (5.5.2(e), 5.5.3, 5.10.2, 5.10.6, 5.10.7, 5.8.5): whether her month's obligation is met is task 18's, as anchored to C, never to the anchoring T2 names. "three weeks have passed" is nothing the part says: task 18's cMIP reads it from the anchoring.
3. **8.3 Two closing pointers.** Unchanged (5.5.5, 5.5.3, 5.5.4).
4. **8.4 Two keepers that disagree.** Unchanged (5.5.5, 5.8.1, 5.12.4); "had T1 named an anchoring, each pointer would count only once anchored to it, and the anchoring would order them: no fork" is 5.5.5's second paragraph.
5. **8.5 The silent signer.** Changed before the part (P11: the pin is gone): T1 is complete by default once every assent is held (5.4.1); Carla's silence is nothing. The part gives the same.
6. **8.6 The stall.** Unchanged (5.5.4, 5.4.1, 5.13.3, 5.6.4, 5.7.1).
7. **8.7 The double assent.** Unchanged (5.7.1, 5.5.5, 5.12.4).
8. **8.8 Lateness, three vectors.** Unchanged (5.5.5, 5.13.1, 5.13.3).
9. **8.9 A resolve with nothing to resolve.** Unchanged (5.12.7: not shown, nothing to resolve).
10. **8.10 A buyer's assent after the ending condition is met.** Unchanged (5.4.3, 5.10.2, 5.5.3, 5.9.2); the price's answer is the part's §3, A6, and 5.9.2.
11. **8.11 Protect the unknown parties.** Unchanged (5.5.2(e), 5.5.3, 5.5.4, 5.6.1(c), 5.10.6).
12. **8.12 G10.6(b) goes.** Unchanged (5.5.4, 5.5.2, 5.10.6, 5.10.7).
13. **8.13 Her own assent to a new agreement.** Unchanged for her own assent (5.10.7, 5.6.1(a)); "made for her by an agent under a power she gave" has no form since P18 (`for` names an agreement, never a person): the mandate.
14. **8.14 The set of acts, five vectors.** The set's value and label are encoding 3's (E18, "sets sorted bytewise") and the part's §3, "Lists"; the knots as 5.13.1. Unchanged.
15. **8.15 An ending's one answer, three vectors.** Unchanged (5.5.4, 5.5.2(c), (d), (g), 5.5.3).
16. **8.16 The words of Terms.** Unchanged (5.2.2, 5.2.5).
17. **8.17 One keeper, a buyer, two pointers.** Unchanged (5.5.2(e), 5.5.5, 5.5.4, 5.10.6, 5.5.3, 5.8.1).
18. **8.18 Two keepers, a power, a month in the words.** As P20: the act at one keeper of two is not valid, by default, the keeper that does not hold it named (5.8.3); the month: the Terms name no anchoring, so no cMIP they plug in may lean on one (5.8.6), and a cMIP that declares it needs one makes them invalid (5.8.4, case 7). "P gave A a power" is the mandate. Unchanged.
19. **8.19 Ana's month, her agreement's ending condition met.** Unchanged (5.5.3, 5.10.6, 5.10.2), as anchored to T1's anchoring.
20. **8.20 Two closing pointers and a resolve through a power.** Unchanged (5.5.5, 5.12.5, 5.12.4, 5.5.4, 5.10.6, 5.5.3).
21. **8.21 A Terms act the checker reads: a cMIP declaring it needs an anchoring, none named.** Invalid under 5.8.4 (case 7), as P20 has it; 5.8.6's case 8 is for a condition that leans on an anchoring the Terms do not state. Unchanged.
22. **8.22 Two keepers, one not yet showing.** As P20: not valid, by default, K2 named (5.8.3); the acts are no acts of the agreement (5.8.2); T1 not shown as complete; where K2 cannot be reached, unchecked. Unchanged.
23. **8.23 Dana, a party of a new agreement.** Unchanged (5.5.2(e), 5.5.3, 5.5.4).
24. **8.24 The wall of terms.** Unchanged (5.5.2(e), 5.5.3, 5.10.6, 5.10.7); "the month ends on C" is task 18's answer, met, as anchored to C.
25. **8.25 Terms that leave out their signer.** Unchanged (5.3.1, 5.4.1); "pinned" is gone with the pin.
26. **8.26 Ben signs for Ana.** As P18: a mandate P as a party; Ben's assent for P counts in Ana's name through her assent to P (5.1.2, 5.6.1(b)), never in Ben's (5.6.3). Unchanged.
27. **8.27 The seller's power over Ana.** As P18: no act can be made for Ana; a filling gives no power (5.10.7). Unchanged.
28. **8.28 A dead keeper, then a new agreement.** Unchanged (5.5.4, 5.10.6, 5.8.3, 5.5.3).
29. **8.29 A known party fills its own spot.** Unchanged (§2, **Unknown party**; 5.5.2(e)).
30. **8.30 Which signers an ending needs, under a named condition.** Unchanged (5.5.2(d), 5.6.1(c), 5.5.4, 5.8.2).
31. **8.31 A first agreement every party signs, keepers named.** Unchanged in the default (5.8.3: not valid, by default, K2 named, as P20 reads 8.22; the companion's "not shown" there is as P8 left it); with a cMIP in task 24 asking one of two, valid.
32. **8.32 Two pointers by knots, with a keeper named.** Unchanged (5.5.5, 5.5.3, 5.8.1, 5.5.4).
33. **8.33 The author's Terms act is her assent.** Unchanged (§3, "An author's first act"; 5.4.1).
34. **8.34 A holder's Statement giving a power.** As P19: the holder-given power went with the person branch; act (4) has no form; Ana's Statement of kind G is read by G's cMIP (task 23) and gives no power the rules read (5.10.7). Whether an agreement may hold a filling stays a question for the MOR lead (the report).
35. **8.35 A Terms act signed by one who is no party.** Unchanged (5.3.1, case 5).
36. **8.36 A known party's filling and a new agreement.** Unchanged (5.5.2(d), 5.5.3, 5.6.1(c), 5.10.7, 5.5.4).
37. **8.37 Two of two keepers, one cheats.** As P20: not valid, by default, K2 named; no fork (5.8.3, 5.8.2); had T1 named K1 alone and S1 not been there, not shown at the where, naming the one keeper asked. Unchanged.
38. **8.38 Two of three keepers by a named cMIP; one dies.** Unchanged (5.8.3, task 24; 5.5.3's answers of absence).
39. **8.39 One keeper dies, none named beside it; the buyer's filling.** Unchanged (5.5.2(e), 5.5.3, 5.10.6, 5.8.3).
40. **8.40 A contest in an agreement with no offer.** Unchanged (5.14.1, 5.6.1(a), 5.6.3, 5.7.1, 5.5.3): Carla's contest is not shown as an act of the agreement, naming 5.14.1.
41. **8.41 A taker signs an invoice for an open offer's agreement, with and without the power's cMIP.** Unchanged (5.1.2, 5.6.1(b), 5.6.3, 5.8.2, 5.9.2, 5.10.7; Money, rules 4, 7 and 13 as the MIR now has them: the invoice `serves` the assent, "the act of Agreements that makes it due").
42. **8.42 A manager's Statement made for a band's agreement.** Unchanged (5.1.2, 5.6.1(b), 5.6.3, 5.4.1): no `under` since P18; `for` B's root.
43. **8.43 The same Statement naming a member in `for`.** Unchanged: not an Agreements act (E11: `for` is `[2, root]` only; the part's §3, "Presence, in a Statement"). Encoding 3's E11 retired `[0, signer]` (its section 2), as the companion's "for the codemeister" asked.
44. **8.44 Two payee pointers made for one agreement.** Unchanged, as P19 wrote it into `powers`' row: which counts is the power's cMIP's answer; where both count, both are shown, and no rule chooses; whether they fork as Money's pointers is Money's (Money, rule 4, now citing 5.6.1(b) and §3, `powers`).
45. **8.45 A dissolved offer's payer.** Unchanged (5.5.3, 5.10.2, 5.14.1); the stated cost (the header's dissolved shown before paying) stands as a cost, in A3's row ("a client MAY show beside the line").
46. **8.46 An invoice for an agreement whose Terms give no power for an invoice.** Unchanged (5.6.1(b): not valid, naming T1's Terms, with the reason "these Terms give no power for an act of this type"; 5.1.2; Money, rule 4). The header's word beside A2 is written in the part's A2 row.
47. **8.47 A payment out placed as a payment in.** Unchanged (5.9.1, 5.8.5, 5.13.3, 5.6.1(b); task 18's ground the anchored Statement naming the receipt), "day 20" being what task 18's cMIP reads from the anchoring, as anchored.
48. **8.48 An obligation met by a valid receipt with no invoice end.** Unchanged (task 18's row: met may be answered from a valid receipt that meets the amount, with no invoice end, and a cMIP that waits for the invoice end states that cost; Money, rule 15: the invoice not settled).

All forty-eight still apply; none needs a rule the part lacks; one (8.34) still carries a question for the MOR lead; one new case, which no scenario of draft 26's companion carried, is the report's walk of 5.12.10 (a party's act whose signer later rotated and disowned it, another party's act resting on it), written there for the stranger's third question.

### 9.9 The sixteen "time" places, and what each became

| # | Draft 26 | Line | The part |
| --- | --- | --- | --- |
| 1 | §3.4's heading, "Order and time" | 97 | gone: §2's "Dissolving, and forks" and 5.13 carry what §3.4 defined (shown after, a knot) |
| 2 | §3.6, "or what time it was, carry a qualifier: as shown" | 110 | gone: §2, "The answers" lists the qualifiers; the frame's §5 gives them |
| 3 | case 8, "a condition in time that names no anchoring the Terms state" | 186 | "a condition that leans on an anchoring the Terms do not state, or on another anchoring than theirs" |
| 4 | 5.5.2(c), "an act, with who signed it, or a time, as anchored to the anchoring the Terms name" | 220 | "an act, with who signed it, or what it read from the anchoring the Terms name, as anchored" |
| 5 | 5.5.2(c), "A time has no other ground" | 220 | "It has no other ground: no reader's anchoring answers for the Terms" |
| 6 | 5.6.4, "the act's place against the time is shown only by its own anchoring" | 235 | "the act's place against it is shown only by its own anchoring to that anchoring" |
| 7 | 5.8.5, "that agreement's answers in time" | 248 | "that agreement's answers that turn on an anchoring" |
| 8 | 5.8.5, "for every answer that turns on a time, the ground of an ending condition…" | 248 | gone: the list of answers that turn on a time is the explaining; 5.8.5 says "every reader uses [the anchoring the Terms name] for that agreement's answers that turn on an anchoring" |
| 9 | 5.8.5, "An act's place against a time is shown only by its own anchoring to it" | 248 | "an act's place against the anchoring is shown only by its own anchoring to it" |
| 10 | 5.8.5, "an act not anchored is not shown as before or after a time" | 248 | "an act not anchored to it is not shown as placed against it" |
| 11 | 5.8.6's heading, "No stated anchoring, no condition in time" | 249 | "No stated anchoring, no condition on one" |
| 12 | 5.8.6, "A condition in time that names no anchoring the Terms state" | 249 | "A condition that leans on an anchoring the Terms do not state" |
| 13 | 5.9.1, "never by the receipt's own time" | 253 | "and through nothing the receipt itself carries" |
| 14 | 5.13.3, "An anchoring places an act in time, not after another act" | 279 | "An anchoring places an act against what its Module reads, not after another act" |
| 15 | 5.13.3, "an act's place against a time is shown only by its own anchoring" | 279 | "an act's place against the anchoring the Terms name is shown only by its own anchoring to it" |
| 16 | K4's row, "an act, or a time as anchored to the anchoring the Terms name" | 295 | task 21's row: "an act, or what it read from the anchoring the Terms name, as anchored" |

With them went the explaining: 5.8.5's three paragraphs on what a reader may add "per anchoring" (kept in one sentence: a reader's own anchoring "gives an answer only as that reader's, named so, and never the Terms' own"), §3.4 whole, and every "a moment", "before or after", "falls due" in the rules' reasons. The three guarantees the lead names stand as 5.8.5's three heads; "Provisional until anchored" is the fourth paragraph, draft 26's own, kept because the codemeister's 4 (an obligation under provisional Terms) and his "So an agreement that states a clock is provisional until anchored" (28 November) rest on it.

### 9.10 The waiting lines

Seventeen lines of the frame and the four parts cited Agreements' part without a rule to point to, or carried a mark "to check" that the part now answers. Each is confirmed in place by the rule it now points to, and nothing else of theirs is touched; the three places of the collision on `for` are left and listed (9.7).

*The frame (4).* §4 `for`, "an act with no `for` is made in its signer's own name only, and MUST NOT later be counted as made for anyone (to check: the MOR lead's reading)" → confirmed: draft 26's 5.6.3 says it; "(Agreements, rule 5.6.3)". §5, dissolved, not dissolved, met, not met: "Agreements' part says when" → "(Agreements, rule 5.5.3)". §5, Disputed → "(Agreements, rule 5.12.10 (to check))". §5, the qualifiers: keepers → "Agreements, rule 5.8.1"; as anchored and per anchoring → "rule 5.8.5"; relied on, set aside → "rule 5.12.6". *Left and listed*: §9, "The keys of `for` and `text`" (9.7); §8's "the part carries this warning again at its head" is true of the part and needs no change.

*Text's part (1).* Rule 6, "for Terms and the acts made within an agreement (Agreements; to check)" → confirmed: "for Terms and the acts made within an agreement, the Statements (Agreements, §2)".

*Envelopes' part (4).* §2, "a keeper is a relay in a role Agreements' part gives" → "(…; Agreements, rule 5.8.1)". Rule 26, "(Identity; Agreements)" → "(Identity; Agreements, rule 5.8.1)". The included commentary after rule 28 on the thief's window, "a matter for the layer whose act it served (Agreements)" → "(Agreements, rule 5.12.10, to check)". §5, task 11's "(Agreements' Terms by `anchoring`)" → "(…: Agreements, rule 5.8.5)". *Left and listed*: §3's inside key 11 and §6's "The keys of `for`" (9.7). Rules 21, 23 and the paragraph on live media cite Agreements for what a cMIP reads and need no rule number.

*Money's part (8).* M3's "(the lead's, to check)" on the reader's assents and their `terms` → confirmed: an assent's `terms` names the Terms, and the Terms act is its signer's assent: "(Agreements, §3)". Rule 4, "Agreements' (task 20; …)" → "(rule 5.6.1(b); task 20; …)"; its second paragraph, who writes an agreement's first pointer and a fork of its pointers → "(rule 5.6.1(b); §3, `powers`)". Rule 5's last sentence, "met, not met or disputed is Agreements' answer" → "(Agreements, rules 5.5.3 and 5.12.10)". Rule 7 and rule 14, "is Agreements'" → "(rule 5.6.1(b))". Rule 8, "by Agreements" → "by Agreements (task 18)". Rule 13, "(Agreements)" → "(Agreements, rule 5.13.2)". Rule 5's "disputed" was written by M2 and stands: the one place outside the frame's §5 and Agreements' part where the word is used, listed in the check.

### 9.11 Citations to change

- **Draft 26** (at 3d887056) and **encoding 3** (at 6c4d9125): both stay the record; the part's head cites them by commit. Encoding 3's `SPEC_DRAFT_26` and its vectors' notes on claude/verifier-3 cite draft 26's rules by number, which the part keeps, and the K-letters, which 9.3 maps; its E25 `TEXT` table of Text draft hashes → Text's part; its "Development, task 11" for anchoring → Envelopes, task 11; its keeper identifier labelled a stand-in → the part's §6, open.
- **Header 2** (at e60cc942): A1 to A8 → the part's §3, "The header lines"; its routes table and "The chain's fields" rows for Agreements → the part's "The route to a text" and "Line C5"; A2's "Money's own field until the MICS gives it…" → the frame's §4 and 9.7; the companion's ten "must add" rows for Agreements are each written (amount, key 22; the keepers' socket, key 20; `for` alone; the pair; the stated where for another layer's act, 5.8.2; not valid naming the Terms, 5.6.1(b); `closing_pointer`, key 21; the receiver leaves Terms; the routes; `role`, key 12). A2 is written in the part and listed for the frame's common lines, as M2 asked.
- **The Dubs**: DubLaw A1 to A5 and DubPay A1 to A6 cite draft 26's K-letters and §-numbers: the rules keep their numbers; the K-letters map by 9.3; "clock" in their rows reads "the anchoring the Terms name".
- **The freeze test suite v38**'s stand-ins named in the scenarios (`words of sale`, `open obligation check`, `ending by two of three signatures`, `fork resolver`, `two of three keepers`, `ordered keeper record`) are cMIPs' names, not the core's: each is for the Dubsar Suite, by the task number 9.3 gives its socket.
