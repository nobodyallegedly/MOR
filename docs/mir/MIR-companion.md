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

*The scribe's sessions I1 and I2, 10 and 11 December 2026. A record of work, not a decision: what left draft 16 and where, why each rule of the part stands, the words given in the frame's list, and the scenarios draft 16 carried, walked on the part. No verifier reads this; nothing in it binds.*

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

Bold terms new in the part, each with whose it is: genesis, owner, signing key, chain key, identity chain, position, rotation, sequence, everyday act, binding, kept tip, kept ancestry, disowned, home, address hint, operator, self-hosted home, self-hosted identity, home rule, authoritative, threshold, log summary, auditor, audit, cosigned, counts, route, outbox, inbox, name, link, link claim, link confirmation, link termination, witness act, succession, successor, declaration, declarations slot, homeless rotation, gone, objection, absence statement, closure, escape endorsement, final, provisional, proven dishonest, abandoned, conflict, inclusion proof, consistency proof: all draft 16's, in its words, save **home receipt** (draft 16's "receipt", qualified because the frame defines **receipt** as Money's; to check) and **valid by reliance** (draft 16's "disputed", 5.6; to check). No word the frame defines is defined again: the part uses the frame's act, signer, identity, act id, fingerprint, scheme, specification, type, public act, private act, knot, fork, client, client conformance, relay, Module, cMIP, task, canonical text, and the answers.

**Human words used as core terms**, for the standing check ("please, use my language, it was precise for a reason, to avoid falling in traps..."): home, owner, operator, auditor, witness, succession, escape, abandoned, gone, dishonest, conflict, disowned, homeless, closure, objection, absence (draft 16's, every one; "home" and "witness" are in the ledger in his words); "reliance" (the ledger, 26 November: "whoever needs another's act to keep standing relies on it"); "receipt" (his, of homes, 28 November: "the question shrinks to a receipt", the lead's words in his exchange); "the ground" (his, the frame's). "Thief", "accomplice", "censor", "journalist" are not written in the part.

**Words that are not his**, for him to read (brought current at I2): **home receipt**, draft 16's "receipt" qualified because the frame's **receipt** is Money's, a qualified name and not a new word (the answers to I1, 4); **valid by reliance**, the scribe's wording of the frame's "valid" naming rule 34, for draft 16's "disputed" (the answers to I1, 1); **version**, draft 16's word for the routes counter (type 3, field 0), kept as a counter of new acts though "version" left Agreements (the answers to I1, 8); **taken**, of a client, in the frame's §3 and §7 sentences, the client audit's word in the lead's sentences (F4, F15, to check). "Kept separately, for safety", "single use" and "storing it in a client makes no sense", in the part's two-keys sentence, are his (the ledger, 11 December).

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

