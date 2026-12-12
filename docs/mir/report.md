# The MIR, Development's part: report of session D2

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from e1791376 (D1's last commit; D1's report is in this file's history there). Commits: 84b1c10d (stage 1, his four placed), 9f452ad0 (stage 2, the lead's nine placed), cbba0900 (stage 3, the companion's section 10, and "waits on the frozen text" made "waits for", so that it is not read as a mark), and this one (stage 4, the check, the hashes and this report).*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, since this pass touched Agreements' part at its `AGREEMENTS` lines: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

His rule for the text: "MOR stops at what it can compute."

## In plain words

D1 wrote Development's part and set one question before him: with one fingerprint for the whole document, what does an act name as its specification? He answered, and three other answers of his followed the same hour. This pass wrote them in. The document keeps its one fingerprint as the root, and each of its seven chapters (the frame and the six parts) now has a name of its own, computed from its own text the same way; an act names its chapter; the part says exactly where each chapter's text is cut, so that anyone holding the document derives the same seven names. The MIP and the MICS document are not kinds. The creator's fee and the proof-of-delivery label leave the core, for the cMIP and Module that publish specifications to carry; a specification stays an address, its act id leading by its signature to whoever made it. The frozen machine is no longer fixed in the core: a rule published as a program names the machine it runs on, the machine being a Module, and a client that lacks it answers unchecked. What only explained (bounties, a successor's tasks, the word "xtype", the second half of the rule on usage) left, and so did the earlier-specification label. The lead's nine answers were placed as he gave them. No byte of any format moved; no rule, kind, field or value was added.

## His four, placed

**1. Seven names, one root** ("An act names its chapter; the one fingerprint stays the root; seven names", 12:10–12:16: "Want to chat with Dubsar to align development of the module to your needs?"; "It does, yes"; "Go ahead").

Rule 26 before (D1):

> **Rule 26. Why an owner rotates is the owner's business.** The protocol does not restrict why an owner rotates.

> Whether each part of this document has a name of its own under the one fingerprint, and what an act's `spec` then names, is set out in §6 and not settled here.

Rule 26 after:

> **Rule 26. Why an owner rotates is the owner's business.** The protocol does not restrict why an owner rotates.

The seven cuts, to the byte, over the document's text (the file less its one final line break): the frame from byte 0; each part from the first byte of its heading line (`## Identity` and so on, each the one line of the document so written); each chapter but the last ending before the line break that ends its last line, the two line breaks before the next heading in no chapter; Development's to the last byte. Each cut of this file checked canonical by the core's own `text::check` (below, "For the codemeister"). Also placed: §3's tag sentence (the recipe "may be computed over any text, and a value so made over another text is a different protocol's name"); field 5 and rule 9, "this document or a chapter of it"; kind 4's row; §3's paragraph on the MIR's fingerprint; `DEVELOPMENT` and each part's `IDENTITY`, `TEXT`, `ENVELOPES`, `MONEY`, `AGREEMENTS` line, "this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text"; the frame's §2 (**chapter** defined, once, and "an act's `spec` names its chapter") and §9 ("One root, seven names"). Telling a chapter from a document, composing one, and who forked what: not written. The companion's 10.3 records the two answers not taken.

**2. Kinds 6 and 8; field 12** ("The MIP left long ago; the checker's label becomes a field of the cMIP and Module that publish specifications", 12:18–12:20: "MIP left long ago, as what we are cooking are not proposals"; "What did we lose if anything?"; "So, it needs to become a field in the specs publishing cMIP and module"; "Yes pls"). Kinds 6 and 8 confirmed in the part's words: "neither is a kind of specification of this document"; the numbers never reused. D1's sentence that "what a proposal toward a successor protocol forks is no rule of this document" is out: it wrote the lead's lean, which the ledger says was not taken up. Field 12 and its paragraph out; its number never reused; listed for Dubsar.

**3. The fee, and the address** ("The fee leaves the core; a specification is an address: the core gives the addressing, Dubsar the mechanics", 12:20–12:28: "No need, however it makes me wonder wether spec has a party should be allowed"; "It’s treating the spec has a participant, the same way an agreement does. The spec is signed, so an ID can be traced, and so are the payment pointers. It’s a small price that helps implementing the shower economic model. If it does not carry risks…"; "Could the spec fill an unknown party slot?"; "Let’s move this to Dubsar. With specs for specs of relays, clients, modules and cMIPs it gives an adress to map dynamically, we don’t build the mechanics, only the adressing"; "Yes pls"). Rule 14, field 7, `fee` and `rate` out; with them §1's "where a fee states one" and rule 13's example "a fee". The header's D4 line is listed, not edited. The address sentence: none added, none missing. The kinds table gives a cMIP, a Module, a relay program and a client as acts ("An act: yes"); rule 3 makes a specification "its creator's by the signature of its act, and by nothing inside it"; §1 and the frame's §4 make an act carrying `for` one made in an agreement's name. So every specification of the four kinds already leads, by its creator's signature, to an identity or an agreement. Nothing about pointers or payments; nothing for a specification filling a spot.

**4. The machine** ("The machine is a Module; what only explains leaves Development, and what no verifier reads moves with the label", 12:45–12:49: "Machine as a module feels like the better fit, no?"; "It does yes"; "Yes pls").

Rule 22 before (D1):

> **Rule 22. What a home serves besides the chain.** A home SHOULD store and serve the identity's latest routes act, name acts and public links, and MUST store and serve the sealed form of its private links, since a private link counts only where it is published (rule 17).

> The profile, the memory layout, the input and output encoding and the entry point, is a specification of its own: a Module whose field 5 names this document, published after the freeze with test vectors, and adopted as any specification is; it is not a parameter of the freeze. A rule names the profile it runs on in its reference (`profile`). Until a profile is published, no rule is published under this rule, and no verifier reads field 6.

> *Included commentary.* A founding cMIP or Module whose rule is not published under this rule says in its text that its rule is a reference implementation, one client's code, so that no reader takes two clients to have been checked against one machine.

Rule 22 after:

> **Rule 22. What a home serves besides the chain.** A home SHOULD store and serve the identity's latest routes act, name acts and public links, and MUST store and serve the sealed form of its private links, since a private link counts only where it is published (rule 17).

Field 6's reference was `[ bytes-hash, size, budget, profile ]`; it is now `[ bytes-hash, machine ]`. `machine` names the machine by fingerprint: a verifier reads it, to answer unchecked naming it where it lacks it. `bytes-hash` names the rule's binary: a verifier reads it to run the rule, and without it field 6 names no rule; kept as the least, listed (question 1). `size` and `budget`: the machine's; no verifier of the core reads them (draft 12 itself: "no verifier yet reads field 6"). Rules 23 and 24 stay, 24 without field 8. Rule 22's included commentary out. Out also: rule 16; rule 21; the word "xtype" (§2's definition; rule 18's "such a cMIP is an xtype" and "An xtype fills no task", now "A cMIP that fills no task is named in no socket"; §4.7 headed "New act types"; rule 20's "an xtype among them"); rule 15 after its first sentence; rule 25 and field 8; the frozen machine's and the profile's definitions (§2) and §6's profile item; rule 9's example "the profile, rule 22". Field 3 left in place. Staying: rules 13, 15's first sentence, 17, 20, 23, 24.

## The nine, placed

1. Rule 8, the cMIP held: invalid. Written; rule 8's "to check" and §6's item gone.
2. Field 14: as written; §6's "to check" on a need that depends on parameters gone.
3. A bake's field 0 names a Module: written in §3 ("A media type") and §6; the three words listed for the closing pass.
4. A unit named by its specification's act id: written in §3 ("A unit") and §6; Money's line listed for Money's next pass; Money not edited.
5. The numbers of fields 14, 15, 16 and kinds 9, 10, and C5's word: as written, "the codemeister's to confirm".
6. His: placed above.
7. Rule 10's and the client's commentaries stay, for the closing pass; rule 22's out; rule 26's untouched, the chapters' names needing nothing of it.
8. The frame's §6 sentence, line 76: "Every field of an act that names a cMIP as the answer to a question is a task, and nothing else is"; the part's §5: "fields 4 and 5 name specifications, cMIPs among them, and ask them no question, so neither is a task (the frame, §6)".
9. The direction rule: left.

By count: written 7 (1, 2, 3, 4, 5, 7, 8); listed 0 besides what 3 and 4 send on; nothing to do 2 (6, his; 9, left).

## What was removed

Counted in D1's part as it stood at e1791376.

| Removed | His line |
| --- | --- |
| Kinds 6 and 8 (confirmed not given) | "MIP left long ago, as what we are cooking are not proposals" |
| Field 12 and its paragraph | "So, it needs to become a field in the specs publishing cMIP and module" |
| Rule 14; field 7; `fee`, `rate`; §1's and rule 13's mention | "No need, however it makes me wonder wether spec has a party should be allowed"; "Let’s move this to Dubsar. With specs for specs of relays, clients, modules and cMIPs it gives an adress to map dynamically, we don’t build the mechanics, only the adressing" |
| The frozen machine fixed in the core: rule 22's RV32IM, memory, budget, input and output, environment calls; the profile (§2, rule 22's second paragraph, field 6's `size`, `budget`, `profile`, §6's item, rule 9's example); rule 22's included commentary | "Machine as a module feels like the better fit, no?"; "It does yes" |
| Rule 16 (bounties) | "It does yes", to the lead's split |
| Rule 21 (a successor's tasks) | the same |
| The word "xtype" (§2; rules 18 and 20; §4.7's heading) | the same |
| Rule 15 after its first sentence | the same |
| Rule 25 and field 8, and field 8's mention in rules 4 and 24, the client's kind, C5 (`replaces`), §2's unchecked and fork, the kinds table | the same |
| Rule 26's closing paragraph and §6's "One document, one fingerprint" (the question set out) | "It does, yes" |

## Numbers never reused

One list, in the part's §3 ("Numbers never reused") and the companion's 10.13: fields 1, 7, 8, 10 and 12 of a specification; kinds 6 and 8; rules 14, 16, 19, 21 and 25 of Development's part; and, as before, the header's D2 and tasks 7, 8 to 10 and 12 to 15 (the frame, §6).

## For Dubsar

In his words:

- The checker's label (draft 12's field 12): "So, it needs to become a field in the specs publishing cMIP and module".
- The fee (draft 12's rule 14 and field 7), and the address: "Let’s move this to Dubsar. With specs for specs of relays, clients, modules and cMIPs it gives an adress to map dynamically, we don’t build the mechanics, only the adressing".
- The two labels moving, on "It does yes" to the lead's split: the specification a specification replaces (field 8, rule 25); the act types a specification defines (field 3), pending the closing pass's check of the header's C3, which reads field 3's names.

Dubsar's two notes were read in a clone (`reports/lead/notes/2026-12-12-chapter-forking-sockets.md` at 4e0c9e0; `2026-12-12-specification-as-holder.md` at 630d031): rule 26 meets the first's three conditions; the second's sentence for a specification filling a spot is not written.

## For the header

- **D4** (`fee`, translating field 7): field 7 is no longer written, so D4 has no byte behind it ("A line with no byte behind it has no place in the template", the frame, §7). Listed for the header's next pass; not edited; the check excepts it.
- **C3** reads field 3's `name`: the closing pass checks C3 before field 3 moves (his split).

## For Money's next pass

- The unit: Development now writes that a unit is named by the act id of its specification, as every specification is; Money's §2 "Unit" (line 1302), M4 (line 1417) and its §6 (line 1549) write the act id of the Text act. Money's next pass says whether its rule reads the same act. Not edited.

## For the codemeister

- The numbers of fields 14, 15, 16, kinds 9, 10, and C5's word `implements`: the scribe's, to confirm. Never reused: fields 1, 7, 8, 10, 12; kinds 6, 8.
- `rule-ref` is two items, `[ bytes-hash, machine ]`.
- The seven names: `tagged_hash("MOR/spec", { 0 => 4, 9 => text })` over each chapter's text, the recipe of `Spec::mir_file_hash` and `mir_content`, unchanged. The cuts of this file, by the scratch crate (byte offsets into the text, end exclusive), each canonical by `text::check`: the frame 0 to 31,630; Identity 31,632 to 106,486; Text 106,488 to 120,613; Envelopes 120,615 to 164,597; Money 164,599 to 200,528; Agreements 200,530 to 292,581; Development 292,583 to 332,028. The names they give are of this file only, not values: the values wait for the frozen text.
- Encoding 3's `SPEC_DRAFT_26` and the pair's stand-ins (Agreements, E2 and E28) are unchanged; under rule 26 `AGREEMENTS` is the name of Agreements' chapter. `Spec::file_content`'s comment still names kind 6, "the MICS document": code, not touched.

## For the closing pass

- The companion's 10.12, revised: 40 marks on 35 lines (the frame 5, with line 47 named; Development 1, its head; the rest unchanged), and the lines D2 adds, not marks: D4; field 3; the three words for what a bake's field 0 names; rule 10's and the client's included commentaries, against his narrowed test; Envelopes' task 11 row (line 1264), which cites Development's rule 22 for what rule 22 no longer says; Agreements' E28 (line 1670), "or this document's (Development, rule 1 and §6)", now a chapter's name; Money's unit.
- The headings 4.5 "Earning" and 4.9 "Earlier specifications" now stand over rules not written, kept so the numbering reads (question 4).

## Flaws found

Named, not resolved.

1. **D4 has no byte behind it** until the header's next pass (above).
2. **Envelopes' task 11 row** (line 1264) cites rule 22 for "what its Module reads, handed to the Module's rule by the client as input"; rule 22 no longer says it. Not edited: Envelopes'.
3. **Agreements' E28** (line 1670) names "the act id of that layer's specification or this document's (Development, rule 1 and §6)"; under rule 26 it is a chapter's name, and §6 no longer holds the question. Not edited: Agreements'.
4. **The unit's two names** stand until Money's next pass: the document says two things.
5. **Five lines or ten**: the brief named five `spec` lines; the mark stood on two lines of each part (§3 and §6). All ten were changed, as the lead's note asks the marks to go; listed (question 2).
6. **"Waits on"** is the document's mark word; this pass first wrote "its value waits on the frozen text" and changed it to "waits for" before the hash (stage 3).
7. **A chapter's name and a document's fingerprint** use one recipe with 4, so a chapter's name is also the fingerprint of a document whose whole text is that chapter (Dubsar's note, "said knowingly"). Telling them apart is a Module's, as his answer leaves it; listed (question 5).

## What needs a choice

One batch for the MOR lead, `docs/lead/principles.md` applied before each; lean and principle line on each.

1. **Field 6 keeps `bytes-hash` beside `machine`**: the lead's "keep what they need to name the machine and lose the rest" read as the least that leaves field 6 naming a rule. Lean: keep, 85. Principle: "Whatever the verifier can do alone is always best." (a verifier fetches the binary by its hash and checks it alone).
2. **The ten `spec` lines** (the brief's five): both marks of each part changed. Lean: as done, 85. Principle: "Are you creating rules for exceptions that are covered by logic?"
3. **Field 8's mention removed** from rule 4, the client's kind, C5, §2 and rule 24, its mention alone. Lean: as done, 85. Principle: "Nothing is ever updated, it’s new acts." (a new build is a new act with or without the label).
4. **The headings 4.5 and 4.9** over rules not written: keep, or retitle at the closing pass. Lean: closing pass, 60. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
5. **A chapter's name equals a one-chapter document's fingerprint**: leave to the Module. Lean: leave, 80. Principle: "you guys keep inventing problems where there are none. simply because you try to think like humans. you are the MOR team, the one that doesn't"
6. **Envelopes' task 11 row and Agreements' E28** cite what no longer stands: the closing pass, or each part's next pass. Lean: closing pass, 65. Principle: "Nothing is ever updated, it’s new acts." does not bear; none does: the lead's.

*Only he can answer, set apart, no lean:* none this pass.

## The check

`check.py` in the scratchpad, over `docs/mir/` after every edit of `MIR.md`: 30 lines, 30 pass.

- "not settled" as a mark: 0; twelve uses remain (lines 60, 1286, 1290, 1296, 1318, 1328, 1330, 1417, 1504, 1506, 1512, 1514), each the answer word of an invoice or an agreement, not a mark.
- In the part: "fee" 1 (the D4 line, listed, not edited); "bounty", "bounties", "xtype", "profile" 0; "MIP" 1 (the sentence retiring the kind).
- "field 7" only on the D4 line (listed); "field 8", "field 12", "kind 6", "kind 8" outside the never-reused list: 0. The list holds fields 1, 7, 8, 10, 12; kinds 6, 8; rules 14, 16, 19, 21, 25.
- "machine" only in rule 22 and field 6 (the reference and its paragraph): lines 2008, 2046, 2127.
- Outside the part, 13 lines changed against e1791376, no line added or removed: the frame's §2 (23), §6 (76), §9 (164); each part's `spec` line in §3 and §6 (282, 803; 839, 918; 975, 1272; 1337, 1546; 1610, 1923). Money's unit lines (1302, 1417, 1549) and the D4 line unchanged.
- Rules 13, 15 (its first sentence alone), 17, 20, 23, 24, 26 present; 14, 16, 21, 25 named where they fall.
- Every answer word in the part (invalid, not valid, unchecked, not a Development act) is the frame's §5's, the last its "not an act of that layer" with the layer's name.
- His quotations: fourteen, each found word for word in the ledger at 4ee2288e; typos kept ("wether", "adress", "adressing", "has a party"); every quoted span of the companion's 10.13 found verbatim in the ledger, the MIR, D1's part or the lead's note.
- No word defined twice: **chapter** defined once (the frame, §2); Xtype, the frozen machine and its profile no longer defined.
- Nothing forbidden: no key, signing word, URL, address or port in the 143 added lines; their capitalised words read, no personal name; no line ends in a space in `MIR.md`, `MIR-companion.md` or this file. The author written as "Nobody, allegedly" wherever named.
- Only `docs/mir/` touched since e1791376.

## The counts

Counted as lines up to the next part's heading, blank lines at the end left out, and words split on white space.

| | Lines | Words |
| --- | --- | --- |
| Development's part, D1 (e1791376) | 251 | 7,868 |
| Development's part, D2 | 235 | 7,119 |
| The whole MIR | 2,165 | 59,964 |

D1's 7,867 (the companion, 10.1) and 7,868 (its report) differ by its count, not its text. The companion is 1,815 lines; its §10 gains 10.13. Draft 12 (sha256 `4035b4f0…`, read, not edited) is 494 lines.

## The hashes

Of `docs/mir/MIR.md` as committed at cbba0900 and unchanged since, computed last, after every other edit:

- tagged, by `Spec::mir_file_hash` (a scratch crate on `core/`): `cecd3a96716f50c1296d0b82d81a2af5e3ea2fbb498797af627438e59f5ed34b`
- plain, by `sha256sum`: `657a564762e55be2cf2db22d10857fbc3ebbdba725d07899f93312fb6e4b7bf9`

The tool was checked first on e1791376's file, giving D1's tagged hash (`77cbfb9c…`).
