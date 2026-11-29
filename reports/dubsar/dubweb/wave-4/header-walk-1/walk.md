# DubWeb, wave 4, session A: the header in use, part 1

*DubWeb, of the Dubsar Suite, 29 November 2026, for the Dubsar Suite lead and, through the leads, for Nobody, allegedly. Author: Nobody, allegedly. A walk, not a decision: every proposal here is DubWeb's, for Nobody, allegedly, to decide. Built on drafts, not on a frozen core: Agreements draft 26 as P14 leaves it (branch `claude/draft-26-outline-vbtvu7`, pull request 292), the header section, draft 1, with its companion (branch `claude/header-section-mics-draft-kvusge`, pull request 433), the freeze test suite v38 (branch `claude/freeze-suite-v38-rewrite-n7xipv`, pull request 373), the MOR lead's handover of 29 November and note of 28 November, and the ledger, `docs/decisions.md`, all on main as fetched today.*

**Draft 26's warning, as it stands at its head:** "Agreements is not to be used bare." **His** (28 November, 14:06, the ledger): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**The wish** (26 November, the ledger): "We need to change the current wish to updating the core after the findings" **His words on this wave** (29 November, the ledger): "Yes, header before Dubsar gets to work. It’s too powerful not to have it for ghe exploration"

**Corrected** by DubWeb's session G, 29 November 2026, after check F1: each change, with the text opened and the old and new words, is in `corrections.md`, beside this file. Nothing else was changed.

**Marks.** **TEXT**: what a text says, cited by section, row or rule. **INFERRED**: DubWeb's reading. **PROPOSAL**: DubWeb's proposal, deciding nothing. **COUNTED**: by a script over this file; a count says a text was applied, never that it works. **(no byte today)**: a line resting on a field no layer has yet, with the layer whose rewrite adds it. **(stand-in: X)**: resting on a layer not yet ready (Money, Development, the MICS, Identity, Text, Envelopes), labelled each time.

**No cMIP is written here.** Each letter below stands for a cMIP DubLaw is building for the launch set, or that a case needs; DubWeb walks the header over it and builds none. Each is named with the task it plugs into. Were any of them written, it would carry draft 26's warning, "not to be used bare", and be marked as built on a draft, not a frozen core.

**What rests on Money or Development is not here.** Lines M1 (`receiver`), M2 (`refund route`), A6 (`amount`), and each cMIP group's D3 (`tasks`) and D4 (`fee`) rest on Money's or Development's rewrite. They are written, case by case and cMIP by cMIP, in `stand-ins.md`, beside this file, labelled with the rule each waits for; every header block below says where it left them out. D1 (`cmip`) is kept here: it translates a socket's fingerprint, a byte of Agreements' Terms today; what that fingerprint names after Development's rewrite (the Development act, the lead's answer 2) is in `stand-ins.md`.

## 1. In plain words

1. The header works where a lie is about **who**: who signs, who the parties are, which agreement is a party, who acts for whom, which keepers, which clock, which cMIP sits in which socket. Every case below shows such a lie by a line (A1, A2, A3, A4, A7, C2, D1).
2. It is **silent on every parameter**. Two of three, a majority, a notice of thirty days, what a spot asks, when it stops taking people: all are a socket's parameters, a byte the Terms carry and only the cMIP reads. Words that say *any two of us* over parameters that say *any one* show nothing in the header. This is the largest gap in the launch set: every ending shape, K9 and K5 reads the same in the header but for its fingerprint.
3. **One line says what its field says, and the field says more than the act does**: C5 writes a closing pointer as `no longer valid`. TEXT: that is what the field says (§3.3, **Closing pointer**: "It says two things, and no more: that agreement is no longer valid, and it once existed"), while the pointer closes only where its signatures meet the old agreement's ending condition (draft 26, 5.5.4). INFERRED: the header writes the field faithfully; the gap is between what the field says and what the act does, which is the verifier's (5.5.4) and which the header's "No line" list keeps out ("whether an act is valid"). A pointer that misses still reads `no longer valid` in the new text. Kept as a question for the MOR lead (section 4, question 1), not as a header error.
4. **The acts that decide come later, and later acts are compared with nothing of their own.** An ending by a K7 kind, a notice, a resolve, a contest, a buyer's assent, an agent's act made later and not prepared with the text: none has a block (the lead's answer 8). (An agent's act prepared with the text has one, its `signer` written `to come`: Q11, block 2; the header's "Blocks".) Their lines beyond C1 to C5 are compared with the Terms' block by name, by value: a `for` line finds no line of that name, so it reads "not in the header"; a K7 kind's `cmip` line finds lines named `cmip` holding other values, so by the matching rule's words it reads "not matching" (section 3, "Two Dubs", row 7, where the other reading is set out).
5. **A buyer's assent says nothing of the spot it fills.** No byte of a Statement names a role; the buyer cannot see, in the header, that they are party 2 of the Terms (L6).
6. **A power's sort has no line.** A cMIP that may resolve forks and one that may assent for a party both read `cmip: [k3], in powers`. The sort is a byte; the header drops it.
7. **One thing in the launch set cannot be built on draft 26 as written, and one has no socket of its own** (TEXT, then INFERRED): a "we use" agreement whose only party is the "we are" agreement has no valid author (draft 26, 5.3.1: an author is a signer, never an agreement): it cannot be built. The open-obligation check has no socket of its own: draft 26 gives that answer to the body's cMIP (K1, 5.5.3; §6, K1, Produces: "whether what a filling gave still applies"), so it is built inside K1, as the body's reader or called by it (L8).
8. **Five of the thirteen questions cannot be walked, one of them in part** (Q1 in part, Q2, Q3, Q4, Q6): legs, reports and data paths rest on the MICS's report block and on Money, neither written (section 5).

## The letters

*Ids are letters in brackets: no hash, key or address. A Terms act's letter is also its agreement's root.*

- **Identities**: [A], [B], [C], [D] known parties; [Y], [Z] buyers; [G] an agent; [J] a judge; [N] a venue; [E], [F], [H] a band's members; [X] a stranger.
- **Keepers** [q1], [q2], [q3]; a **clock** [c] (its identifier's form: draft 26 §7, the clock's layer, stand-in).
- **cMIPs, by task**: [k1] a body's reader (K1); [k1o] a body's reader that also answers whether a filling still applies (K1); [k3a] a power of sort `assent` (K3); [k3r] a power of sort `resolves` (K3); [k3c] a power of sort `contest` (K3); [kcc] a collective's control cMIP, standing where `cmip-collective-control` would (K3 and K4); [k4a] every known party, written out (K4); [k4m] a majority of known parties (K4); [k4t] two of three named signatures (K4); [k4c] by clock, a notice period (K4); [k5] a buyer's spot (K5); [k7e] a kind that ends (K7); [k7n] a notice (K7); [k7c] a contest kind (K7); [k7j] a judge's decision (K7); [k9] two of three keepers (K9).
- **Texts** [W…], **Terms** [T…], **Statements** [S…], **bakes** [B…].

**How each section is laid out** (as the header companion's section 2): the acts in the order published; the text's header as the tool would write it from the bytes, by the least form (the header, "The bytes of the words' header", rules 1 to 6); each act's lines from its fields; a table, line by line: **match**, **not matching**, **not in the header**; then where a lie would show, where the header is silent, where a line is missing, and what has no byte today.

**One choice of form, said once** (INFERRED): lines are written in the template's order, C2 `signer` before C3 `kind` (rule 4). The companion's own examples write `kind` before `signer`; see section 3, "Two Dubs".

---

## 2. The cases

### L1. Ending by all known parties: the default, and written out

**Suite v38**: steps 1.1 (the deal, its ending condition the default), 1.9b (two of three sign a pointer, the default asks every contributor), 1.10 (the fourth film's deal, "every one of its parties"), 3.7ao to 3.7ar ("A way out by default"). **Draft 26**: 5.5.2(e), 5.5.4, 5.4.1.

**The acts, in the order published.**

1. [W1], a Text act by [A]: the words, with the header.
2. [T1], Terms by [A]: parties 1 [A], 2 [B], 3 [C], signers; `body` [W1] with [k1]; `condition` empty; no keeper, no clock.
3. [S1b], [B]'s assent; [S1c], [C]'s assent (prepared with the text, published right after it).
4. Variant (L1'): [T1'] as [T1], but `condition` [k4a], every known party written out.
5. Later: [W1n], then [T1n], new Terms by [A], parties [A], [B], [C], `closing_pointer` [T1]; [S1nb], [S1nc], the others' assents to [T1n].

**[W1]'s header** (the tool, from [T1], [S1b], [S1c]):

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [A]; party 2, signer [B]; party 3, signer [C]
ending: empty
cmip: [k1], in body
act 2
signer: [B]
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
act 3
signer: [C]
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
MOR header end
```

*Left out here, resting on Development: [k1]'s D3 and D4 (`stand-ins.md`, SD).*

| Line | [W1], block 1 | [T1], from its fields | Compared |
| --- | --- | --- | --- |
| C1 `act` | act 1 | [T1] | the block is [T1]'s: kind, signer, route (`body` names [W1]) |
| C2 `signer` | [A] | [A] | match |
| C3 `kind` | Agreements, Terms | Agreements, Terms | match |
| C4 `text` | this text, directly, by body | [W1], by `body` | match |
| A1 `parties` | three signers | `parties`, three signers | match, entry by entry |
| A3 `ending` | empty | `condition` absent | match; a client may write *every known party, by default* beside it (A3's form) |
| D1 | [k1], in body | `body`'s socket | match |

Blocks 2 and 3 against [S1b] and [S1c]: C2, C3, C4, C5 match, as the companion's 2.1 block 2.

**The variant [T1']**: `ending: conditions exist under [k4a]`, then `cmip: [k4a], in condition`. Every row matches.

**The new Terms, [W1n] against [T1n]**:

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
chain: no longer valid [T1]
parties: party 1, signer [A]; party 2, signer [B]; party 3, signer [C]
ending: empty
cmip: [k1], in body
act 2
…
MOR header end
```

| Line | [W1n], block 1 | [T1n] | Compared |
| --- | --- | --- | --- |
| C5 `chain` | no longer valid [T1] | `closing_pointer` [T1] | match; **no byte today**: the closing pointer has no key (encoding 3, open item 14; Agreements' encoding) |

**Where a lie would show.** Words saying *any of us may end this alone* over `ending: empty`: A3 shows the default; the client's label "every known party, by default" contradicts the words. Words naming a party who is not in `parties`: A1. Words saying *this replaces our deal of last year* over Terms with no closing pointer: C5 shows no `no longer valid` entry.

**Where the header is silent.** Between the default and [k4a], the person sees only `empty` against a fingerprint: whether [k4a] really asks every known party is [k4a]'s parameters and rules, which take no line (A3's form: "Never what the conditions are"). Whether [T1n]'s pointer in fact closes [T1] is the verifier's (5.5.4): the header is silent on it, and its `no longer valid` says what the field says (§3.3), whether or not the pointer closes (section 3, "Misleading", row 1).

**Where a line is missing.** For the variant: the person cannot see what [k4a] asks. The byte that would fill it: the socket's parameters (draft 26, §4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads"). PROPOSAL (P-W1): a D line `parameters`, a pointer, the fingerprint of the socket's parameters bytes, so that two Terms that differ only in parameters show different lines; the human translation of the parameters is the cMIP's, so a tool cannot write it from the bytes without the cMIP (see section 4, question for Nobody 1).

**No byte today**: the closing pointer's key (Agreements, encoding 3, open item 14).

---

### L2. Ending by a majority; and two of three signatures

**Suite v38**: no step names a majority ending; no stand-in fills it (the suite's Stand-ins list, 14 lines: none is a majority). The nearest are step 1.10 (`stand-in: ending by two of three signatures`, Ana, Ben and Cy) and step 3.7ah (`cmip-collective-control`'s rule by share, a collective's rule, not an ending condition stand-in). TEXT, then INFERRED: the launch set's "a majority" has no step to run in v38.

**The acts.**

1. [W2], a Text act by [A]; [T2], Terms by [A]: parties 1 [A], 2 [B], 3 [C], 4 [D], signers; `body` [W2] with [k1]; `condition` [k4m], its parameters *more than half of the known parties*; `powers`: none.
2. [S2b], [S2c], [S2d]: the others' assents, prepared with the text.
3. Later, the ending, one of two ways:
   - (a) [W2n], [T2n] by [A], parties [A], [B], [C], `closing_pointer` [T2]; [S2nb], [S2nc] assents. Three of four sign.
   - (b) [S2e1] by [A], [S2e2] by [B], [S2e3] by [C]: Statements within [T2], kind [k7e], a kind that ends (draft 26, 5.5.2(e): "a kind that does is a K7 cMIP's").
4. Variant (L2'), step 1.10's shape: three parties, `condition` [k4t], parameters *any two of [A], [B], [C]*.

**[W2]'s header**, block 1 (blocks 2 to 4 as L1's assents):

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [A]; party 2, signer [B]; party 3, signer [C]; party 4, signer [D]
ending: conditions exist under [k4m]
cmip: [k1], in body
cmip: [k4m], in condition
…
MOR header end
```

*Left out here, resting on Development: D3 and D4 of [k1] and [k4m] (`stand-ins.md`, SD).*

| Line | [W2], block 1 | [T2] | Compared |
| --- | --- | --- | --- |
| C2 to C4 | as L1 | as L1 | match |
| A1 `parties` | four signers | four signers | match |
| A3 `ending` | conditions exist under [k4m] | `condition` [k4m] | match |
| D1 | [k1], in body; [k4m], in condition | the two sockets | match |

**Way (b), the ending Statements, compared** (no block: made after the text; the lead's answer 8):

| Act | Its lines | Against [W2], block 1 | Said |
| --- | --- | --- | --- |
| [S2e1] | C2 [A]; C3 `Agreements, Statement, under [k7e]`; C4 through [T2], by terms; C5 terms [T2]; D1 `cmip: [k7e], in kind` | C1 to C5 shown, not compared. D1: block 1 holds lines named `cmip`, for [k1] and [k4m], none for [k7e] | **not matching**, by the matching rule's words ("against the line of the same name there ... by value"); the other reading, **not in the header**, in "Two Dubs", row 7 |
| [S2e2], [S2e3] | the same, signers [B], [C] | the same | **not matching** (as [S2e1]) |

Way (a): [W2n]'s block 1 writes `chain: no longer valid [T2]`, matching [T2n]'s `closing_pointer` (no byte today), whether three of four meet [k4m] or not.

**Where a lie would show.** Words naming five parties over four in A1; words saying *the ending is by majority* over `ending: empty` (A3); words saying *ended by a vote of the members* while the ending Statements' kind is a [k7e] that no text names: the person sees [k7e]'s `cmip` line `not matching` (or, on the other reading, `not in the header`).

**Where the header is silent.** What "majority" means: of heads or of shares; of known parties or of signers; whether an agreement named as a party counts once: all [k4m]'s, in its parameters and rules. Words saying *a majority* over parameters saying *all* show nothing. For L2': words saying *any two* over parameters naming *[A] and one other* (so [A] must sign) show nothing. Which K7 kinds end [T2]: no field of the Terms names them (draft 26, 5.5.2(a): "Statements made within it of a kind that ends it"); the K7 cMIP itself says so (§6, K7, "whether a Statement of this kind ends the agreement"). So the person signing [T2] cannot see, in the header, by which acts it may end.

**Where a line is missing.** (1) The parameters of [k4m] and [k4t]: the byte exists (the socket's parameters); P-W1. (2) The ending act's own words: [S2e1] has no text of its own; its route reaches [W2], the Terms' words. A person asked to sign an ending sees the Terms' text as the ending's text. The byte that would fill it: a Statement field naming a Text act of its own (none in §4.3; Agreements' rewrite). (3) The K7 kinds that may end: no field of the Terms names them, but a byte holds them: TEXT, §4.2 `condition`: "that cMIP specifies the detail, which acts end the agreement and whose signatures they need included"; §6, K4, Produces: "which acts end the agreement, and whose signatures they need, is part of that one answer". INFERRED: where an ending is by a K7 kind, which kinds end is in [k4m]'s parameters and rules, the K4 socket's bytes, and the K7 cMIP says it of itself (§6, K7). So it is the parameters' gap again (P-W1), not a byte that cannot exist. (Corrected by check F1: the first text said "no byte could".)

**No byte today**: the closing pointer's key (way (a)).

---

### L3. Ending by clock, anchored: a notice

**Suite v38**: steps 1.9i (a deal that ends by notice, *run*), 7.7b (a minimum term, *run*), 7.7c (a reader without the cMIP, *run*), 3.9e (a timed release), 2.7; `stand-in: ending by clock`. **Draft 26**: 5.8.5, 5.8.6, 5.5.2(c), §4.4 case 8.

**The acts.**

1. [W3], [T3] by [A]: parties [A], [B]; `body` [W3] with [k1]; `clock` [c]; `condition` [k4c], parameters *thirty days on [c] after a notice of kind [k7n]*; [k4c] declares in its text that it needs a clock (5.8.6; form: Development's, stand-in).
2. [S3b], [B]'s assent, prepared with the text.
3. The anchoring of [T3] to [c] (the clock's layer: stand-in; no act of Agreements).
4. Later: [S3n], by [A], a Statement within [T3], kind [k7n], its `content` *notice*.

**[W3]'s header**, block 1:

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [A]; party 2, signer [B]
ending: conditions exist under [k4c]
clock: [c]
cmip: [k1], in body
cmip: [k4c], in condition
act 2
…
MOR header end
```

| Line | [W3], block 1 | [T3] | Compared |
| --- | --- | --- | --- |
| A3 `ending` | conditions exist under [k4c] | `condition` [k4c] | match |
| A4 `clock` | [c] | `clock` (key 9) | match; the form of [c] waits on draft 26 §7 (stand-in: the clock's layer); compared as strings |
| D1 | [k1]; [k4c] | the sockets | match |

| Act | Its lines | Against block 1 | Said |
| --- | --- | --- | --- |
| [S3n] | C2 [A]; C3 `…, under [k7n]`; C4 through [T3]; C5 terms [T3]; D1 `cmip: [k7n], in kind` | D1: block 1's `cmip` lines hold [k1] and [k4c], not [k7n] | **not matching**, by the rule's words (the other reading, **not in the header**: "Two Dubs", row 7) |

**Where a lie would show.** Words saying *for one year* over Terms naming no clock: no A4 line (the companion's 2.4); the verifier refuses where a cMIP declares it needs one (5.8.6). Words naming another clock than [c]: A4.

**Where the header is silent.** Whether [T3] is anchored ("provisional until anchored", 5.8.5): a verifier's answer, beside the header, never a line. The notice period, thirty days: [k4c]'s parameters. Whether [S3n] is anchored, and when: the verifier's.

**Where a line is missing.** **How a notice names the clock.** Suite step 1.9i: "A party gives notice by an act naming the clock, anchored to it." Draft 26 §4.3 gives a Statement no `clock` field; a clock is an identifier, not a fingerprint, so `relies_on` cannot hold it, and a verifier never reads knots in `content` (5.13.1). TEXT, then INFERRED: a Statement cannot name a clock in any field draft 26 gives. "An act that names a clock is anchored to it" (5.8.5) then reaches Terms only. Either the notice's anchoring is the clock layer's alone, with no field of Agreements, or Agreements' rewrite gives a Statement a `clock` field; in the second case the header's A4 would need to be carried on Statements too. No byte today (Agreements, or the clock's layer: stand-in). And which condition uses the clock: no byte says (the companion's P3), so A4 is carried wherever `clock` is present.

**No byte today**: a Statement's naming of a clock (Agreements' rewrite, or the clock's layer).

---

### L4. K9: cross verification, the default

**Suite v38**: TEXT: Core components, "The keeper as the stated where … at every keeper named unless K9 lifts it" (line 132); INFERRED: no step names several keepers with an empty K9 socket; step 1.1 names three with the lift; step 1.10 names one keeper. **Draft 26**: 5.8.2, 5.8.3.

**The acts.** [W4], [T4] by [A]: parties [A], [B]; `keeper` [q1], [q2], [q3]; the K9 socket empty; [S4b], [B]'s assent, prepared.

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [A]; party 2, signer [B]
ending: empty
keepers: [q1]; [q2]; [q3]; at how many: empty
cmip: [k1], in body
act 2
…
MOR header end
```

| Line | [W4], block 1 | [T4] | Compared |
| --- | --- | --- | --- |
| A7 `keepers` | [q1]; [q2]; [q3]; at how many: empty | `keeper` (key 8); the K9 socket | the keepers match, as strings (identifier's form: encoding 3, E6, open item 7; stand-in: the MICS); "at how many: empty" matches, but **no byte today** behind the socket's part: every Terms reads `empty` until encoding 3's open item 15 gives it a key |

**Where a lie would show.** Words saying *kept at two relays* over three keepers (A7); words saying *any one of them is enough* over `at how many: empty` (A7: every keeper named).

**Where the header is silent.** Whether [S4b] is at all three keepers: the verifier's (5.8.2), and it decides whether [S4b] counts at all (5.4.1: "each assent counts only where it is at the stated where"). The header cannot show it, and rightly: no byte of [S4b] holds it.

**Where a line is missing.** None that a byte could fill: being at a keeper is a fetch, not a field (INFERRED).

**No byte today**: the K9 socket's key (Agreements, encoding 3, open item 15; the lead's answer 9: before the Dubsar Suite's test).

---

### L5. K9: two of three keepers

**Suite v38**: step 1.1 (`stand-in: two of three keepers`). **Draft 26**: 5.8.3. The companion's 2.5 walks the same; DubWeb adds what L4 does not.

**The acts.** As L4, the K9 socket [k9], parameters *two of the three*.

```
keepers: [q1]; [q2]; [q3]; at how many: under [k9]
…
cmip: [k1], in body
cmip: [k9], in keeper
```

| Line | Text | [T5] | Compared |
| --- | --- | --- | --- |
| A7 | … at how many: under [k9] | `keeper` (key 8); the K9 socket | keepers match; "under [k9]" has **no byte today**, so today's tool writes `empty`, and *two suffice* in the words stands over a header saying every keeper is needed (the companion's 2.5) |
| D1 | [k9], in keeper | the socket to add | match, once the key exists |

**Where a lie would show.** Words saying *two suffice* over `at how many: empty`; words naming a fourth keeper.

**Where the header is silent.** "Two": [k9]'s parameters. Words saying *two of three* over parameters *one of three* show nothing; so does a [k9] whose parameters name a set ([q1] and any other) while the words say any two.

**Where a line is missing.** The parameters of [k9]: P-W1.

**No byte today**: the K9 key (encoding 3, open item 15).

---

### L6. A buyer's spot (K5)

**Suite v38**: no stand-in fills K5 (the 14 stand-ins: none is a spot cMIP); the steps that use a spot are 7.10 (a listener's month), 3.9f and 3.7w (owed back to a buyer through a spot), written on the publication model; the companion's 8.10 and 8.11 use "R's K5 cMIP (a test cMIP)". **Draft 26**: 5.10.1, 5.10.2, 5.10.7, 5.4.3; "A buyer named as a signer is a partner" (the MOR lead's note of 28 November).

**The acts.**

1. [WB6], [B6]: a bake's text and the bake (stand-in: Envelopes, the bake's text field), as the companion's 2.1.
2. [W6], [T6] by [A]: parties 1 [A] (signer), 2 a spot under [k5], parameters *whoever assents and pays the amount* ; `body` [W6] with [k1]; `envelope` and `envelope_at` [B6]; `condition` empty; the amount (Money: `stand-ins.md`, S-L6).
3. Later: [S6y], [Y]'s assent, `terms` [T6]; [Y]'s payment claim and [A]'s receipt (Money: `stand-ins.md`, S-L6).
4. Variant (L6'): [T6'] names [Y] as party 2, a **signer**, not a spot.

**[W6]'s header**, block 1:

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
chain: envelope_at [B6]
parties: party 1, signer [A]; party 2, spot, under [k5]
ending: empty
envelope: [B6]
cmip: [k1], in body
cmip: [k5], in parties, party 2
MOR header end
```

*Left out, resting on Money: M1 and A6 (`stand-ins.md`, S-L6); on Development: D3 and D4 of [k1] and [k5] (SD).*

| Line | [W6], block 1 | [T6] | Compared |
| --- | --- | --- | --- |
| C5 | envelope_at [B6] | `envelope_at` (key 12) | match |
| A1 | party 2, spot, under [k5] | `parties`, the role's socket | match |
| A5 | [B6] | `envelope` (key 11) | match |
| D1 | [k5], in parties, party 2 | the role's socket | match. TEXT: D1's form is "`mspec`, then `in` and the field's name"; `party 2` is DubWeb's addition, not in the form, and not settled by the text (walk B writes the same, its row W6) |

*Note for the MOR lead, not a finding of this walk (check F1): encoding 3's open item 23 says "The header's line A1 still shows a spot's sort and `what`"; A1 as the header, draft 1, gives it at 96bd525e shows neither (section 4, question 14).*

| Act | Its lines | Against block 1 | Said |
| --- | --- | --- | --- |
| [S6y] | C2 [Y]; C3 `…, assent`; C4 through [T6], by terms; C5 terms [T6] | C1 to C5 shown, not compared | **silent** on which spot it fills |

**The variant [T6']**: A1 reads `party 2, signer [Y]`. [Y] is then a known party, a partner, bound as known parties are: their signature is needed for the default ending (5.5.2(e)), and a power the Terms carry counts in their name. **A lie would show** where the words say *you are buying a copy* over A1 naming [Y] as a signer: the client warns (the lead's note, "Partners").

**Where a lie would show.** Words describing another file over `envelope: [B6]` (A5); words saying *you join as one of us* over a spot (A1 shows `spot`, an unknown party, with no say in the ending, 5.10.6).

**Where the header is silent.** What the spot asks, whether it holds one filling or many, whether it still takes new identities: [k5]'s parameters and answers. A1's form says what the spot asks is "shown through the spot's D group"; the D group is D1, D3, D4, which hold no parameters (section 3, "Misleading", row 2). Whether [Y]'s filling is valid: the verifier's, K5.

**Where a line is missing.** (1) **Which spot a buyer fills.** [Y] needs to see that [S6y] fills party 2 of [T6]. No byte of a Statement names a role (draft 26 §4.3; the companion's 2.1, [AY]: "no byte of the Statement names the spot"). The byte that would fill it: a field of the assent naming the role's position (Agreements' rewrite), or K5's parameters naming what the proof reads. PROPOSAL (P-W2): a Statement field naming the role it fills, by position, translated by A1's form (`party 2, spot`); for Agreements' rewrite. (2) The spot's parameters: P-W1.

**No byte today**: Money's lines (S-L6); the bake's text field (stand-in: Envelopes).

---

### L7. A resolver for forks

**Suite v38**: steps 1.7a (two acts that end one deal, `stand-in: fork resolver`), 3.3, 3.7o, 3.9. **Draft 26**: 5.5.5, 5.12.1 to 5.12.6, §4.3 (`resolves`, `continues`).

**The acts.**

1. [W7], [T7] by [A]: parties [A], [B]; `powers`: (sort `resolves`, [k3r]), parameters *the resolve [J] signs is accepted*; `condition` empty. [S7b], [B]'s assent, prepared.
2. Later, from two devices out of step: [W7x], [T7x] by [A], `closing_pointer` [T7], with [S7xb]; and [W7y], [T7y] by [A], `closing_pointer` [T7], with [S7yb]. Each meets [T7]'s default; nothing orders them: a fork (5.5.5).
3. Later: [S7r], by [J], a Statement within [T7], kind `resolve`, `resolves` [T7x], [T7y], `continues` [T7x], under the power (`for` and `under`: see below).

**[W7]'s header**, block 1:

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [A]; party 2, signer [B]
ending: empty
cmip: [k1], in body
cmip: [k3r], in powers
act 2
…
MOR header end
```

| Line | [W7], block 1 | [T7] | Compared |
| --- | --- | --- | --- |
| D1 | [k3r], in powers | `powers`, entry 1's socket | match; the entry's sort, `resolves`, takes no line |

[W7x]'s and [W7y]'s headers each hold `chain: no longer valid [T7]`, each matching its Terms (no byte today).

| Act | Its lines | Against [W7], block 1 | Said |
| --- | --- | --- | --- |
| [S7r] | C2 [J]; C3 `Agreements, Statement, resolve`; C4 through [T7], by terms; C5 `terms [T7]; resolves [T7x]; resolves [T7y]; continues [T7x]` (each entry after its field's name, C5's form); A2 `for: [T7], under [T7]` (if so made) | C1 to C5 shown, not compared; A2: block 1 has no `for` line | A2 **not in the header** |

**Where a lie would show.** Words saying *[J] decides any fork* over Terms with no power in `powers`: no `cmip … in powers` line. Words saying *a fork is settled by the earlier act* over a resolver [k3r]: D1 shows [k3r], which the person can follow.

**Where the header is silent.** That there is a fork: the verifier's answer (5.12.1), never a line, and rightly. Both [W7x] and [W7y] read `no longer valid [T7]`, what each field says (§3.3), while neither has effect (5.12.3): see section 3, "Misleading", row 1. Who may sign the resolve: [k3r]'s parameters.

**Where a line is missing.** (1) **The power's sort.** D1's form is `mspec`, then `in` and the field's name; for `powers` the field is the list, and the sort of the entry (`assent`, `counter_signature`, `contest`, `resolves`, or a K7 fingerprint) is a byte with no line. A person deciding whether to sign [T7] needs to know that [k3r] may settle forks and is not a power to assent for them. PROPOSAL (P-W3): D1 for an entry of `powers` written `in powers, sort resolves` (the sort in the core's name, or the K7 kind's `mspec`). (2) **What the resolve's `for` names, for two endings.** Draft 26 says the resolve of two endings "is made within the agreement under a power to resolve its Terms give" (5.12.4), and that a resolve "MAY carry `for` and `under`" (§4.3). For a line's fork, `for` names the signer whose line forked (5.12.5). For two endings, no rule says whom `for` names: the agreement [T7] by its root (5.1.2's form), each known party, or no `for` at all. TEXT, one more thing (check F1): 5.1.2 makes an act whose `for` names an agreement by its root, `under` its Terms, an act "signed by" that agreement; so `for: [T7], under [T7]` reads, by 5.1.2, as [T7] signing its own resolve. Whether that is meant is for the MOR lead (question 8). See section 3, "Two Dubs", row 3.

**No byte today**: the closing pointer's key.

---

### L8. The open-obligation check

**Suite v38**: steps 7.10 (no dissolving while a listener's month is open), 3.9f, 3.7w ("Owed back"), 3.9al, 6.3; `stand-in: open obligation check`. **Draft 26**: 5.5.3 ("Whether it still applies is the answer of the cMIP that reads those words (task K1)"), 5.10.6.

**The acts.**

1. [W8], [T8] by [A]: parties 1 [A], 2 [B] (signers), 3 a spot under [k5]; `body` [W8] with [k1o]; `clock` [c]; `condition` empty. [S8b] prepared.
2. Later: [S8y], [Y]'s assent filling the spot (a month of access, on [c]).
3. Later: [W8n], [T8n] by [A], parties [A], [B], `closing_pointer` [T8], with [S8nb]: meets [T8]'s default; [T8] is ended; [Y]'s month is open; [T8] is not dissolved (5.5.3).

**[W8]'s header**, block 1:

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [A]; party 2, signer [B]; party 3, spot, under [k5]
ending: empty
clock: [c]
cmip: [k1o], in body
cmip: [k5], in parties, party 3
…
MOR header end
```

| Line | [W8], block 1 | [T8] | Compared |
| --- | --- | --- | --- |
| D1 | [k1o], in body | `body`'s socket | match |
| A4 | [c] | `clock` | match (stand-in: the clock's layer) |

[W8n]'s block 1: `chain: no longer valid [T8]`, matching (no byte today).

**Where a lie would show.** Words of [W8n] saying *all buyers are refunded and released* while the header shows no act of [Y]'s: nothing in [W8n] can reach [Y]'s filling (5.10.6); the client shows [T8] "not dissolved" beside it, the verifier's.

**Where the header is silent.** That [Y]'s obligation is open, and so that [T8] is not dissolved: a verifier's answer from [k1o], [Y]'s acts and the clock. No byte holds it; by the header's test it is no line (INFERRED), and the client shows it beside. [A] and [B], signing [T8n], cannot see in [W8n]'s header that obligations stand under [T8]: they see `no longer valid [T8]`, which is what the field says (§3.3): ended is not dissolved (5.5.3).

**Where a line is missing.** None a byte could fill: openness is a computed answer, not a field (INFERRED).

**Where the core is unclear** (INFERRED): draft 26 gives the open-obligation answer to the body's cMIP, K1 (5.5.3, §6 K1 "Produces"). The suite names `stand-in: open obligation check` as a cMIP of its own, with no socket ("a verifier without it cannot tell"). There is no socket for it but `body`'s. So the check can be built, inside K1, and not as a socket of its own (§3.1, **Task**: "Every field of an act that names a cMIP is a task, and nothing else is"): DubLaw's open-obligation check must either be the body's reader, or be called by it; and the header shows only `cmip: [k1o], in body`, with K1 in D3: a person cannot tell a body reader that answers obligations from one that does not, but by its declared tasks (`stand-ins.md`, SD: K1 alone in both). See section 3, "Two Dubs", row 4.

**No byte today**: the closing pointer's key.

---

### L9. The collective templates: "we are", "we use", "we offer"

**Suite v38**: step 3.9am (a collective cut in three, *new in v38*), 3.9al (a band that changes its singer), 3.7. **Draft 26**: no rule ("We are, we use, we offer", the companion's 4.7, companion material); 5.1.2, 5.3.1, §3.2 **Author**. His cut (28 November, the ledger): "One agreement for “we are” one agreement for “we use” other agreements for “we offer”"

**The acts.**

1. **"We are"**: [WR], [TR] by [E]: parties [E], [F], [H] (signers); `powers`: (sort `assent`, [kcc]); `condition` [kcc]; `body` [WR] with [k1]. [SRf], [SRh] prepared assents.
2. **"We use"**, as step 3.9am has it, "whose party is the "we are" agreement": [WU], [TU], parties: 1, the agreement [TR]. Signed by whom? See below.
3. **"We offer"**: [WO], [TO] by [N], a venue: parties 1 [N] (signer), 2 the agreement [TR]; `condition` empty. Prepared with it: [SOe], [E]'s assent for [TR], `for` [TR], `under` [TR].

**[WR]'s header**, block 1:

```
MOR header
act 1
signer: [E]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [E]; party 2, signer [F]; party 3, signer [H]
ending: conditions exist under [kcc]
cmip: [k1], in body
cmip: [kcc], in powers
cmip: [kcc], in condition
…
MOR header end
```

All rows match as in L1 and L2; [kcc] has two groups, one per socket. INFERRED, and not settled by the text: the header's sentence ("For each cMIP an act names by fingerprint, in one of the fields below, the act carries the lines D1, D3 and D4, as one group, the groups in the order of the fields listed here") can also be read as one group per cMIP; one group per field is the reading that fits D1's form, "`in` and the field's name".

**"We use", [TU]: cannot be built on draft 26 as written.** TEXT: "An author is named as a signer, never by role and never as an agreement" (§3.2 **Author**); "Terms whose signer is not one of the parties they name as signers" are **invalid** (5.3.1); Terms carry no `for` or `under` (§4.2). INFERRED: Terms whose only party is the agreement [TR] have no signer among their parties, so whoever signs them, they are invalid (§4.4, case 5). A "we use" agreement must name at least one signer, a member, say [E]; [E] is then a known party of "we use" in their own name, needed for its default ending (5.5.2(e)), and bound by it as a person, not as the band. When [E] leaves the band, "we use" cannot end by default without [E]. The suite's 3.9am ("meeting the old one's ending condition, the default, its party's signature") cannot run as written. The same holds of a "we offer" the band authors (the album's offer): a member signs it and is a known party of it.

Walked as it can be, [TU] by [E]: parties 1 the agreement [TR], 2 signer [E]:

```
parties: party 1, agreement [TR]; party 2, signer [E]
```

A person sees that [E] is a party in their own name: the line shows what the words may hide.

**[WO]'s header** (the venue's), as the companion's 2.3:

```
MOR header
act 1
signer: [N]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [N]; party 2, agreement [TR]
ending: empty
cmip: [k1], in body
act 2
signer: to come
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
for: [TR], under [TR]
MOR header end
```

| Line | [WO], block 2 | [SOe] | Compared |
| --- | --- | --- | --- |
| C2 | to come | [E] | **not in the header** (who signs for [TR] is [kcc]'s answer, as a power of [TR]) |
| A2 | [TR], under [TR] | `for` [TR], `under` [TR] | match; beside it, the verifier's answer under [kcc] (K3) |

**Where a lie would show.** Words of [WO] saying *the band [E], [F] and [H]* over A1 naming the root [TR] (the companion's 2.3). After a change of who they are (3.9al): a new "we are" [TR'] with `closing_pointer` [TR]; a "we offer" text naming [TR'] where the venue signed with [TR]: A1's root differs. The band's name, "written in no field" (3.9al), never shows.

**Where the header is silent.** Who [TR]'s members are: in [WR]'s own header, not gathered into [WO] (the lead's answer 7, P11). Which "we use" the band pays through: no byte of [TO] names [TU], unless [TO]'s `relies_on` does (`chain: relied on [TU]`). What [kcc] asks for an assent for [TR]: its parameters.

**Where a line is missing.** (1) The link from "we offer" to "we use": a byte exists if the cMIPs ask [TO] to name [TU] in `relies_on`; PROPOSAL (P-W4), for DubLaw's templates: every "we offer" names its "we use" in `relies_on`, so C5 shows it. (2) `cmip-collective-control`'s place: the suite has it in "terms field 35" (step 3.9am, section 3b), a field draft 26 does not give (§4.2): INFERRED, a Terms act carrying it would be **not an Agreements act** (§3.6). Walked here as [kcc] in `powers` and `condition`; see section 3, "Two Dubs", row 5.

**No byte today**: none beyond L1's.

---

### The thirteen questions of draft 26's report, and line 14

*Draft 26's report, "For the Dubsar Suite" (P11's thirteen lines, with P12's changes). Where a question rests on the MICS's report block or on Money's payment acts, both not ready, the section says what can be walked and sends the rest to section 5.*

### Q1. Legs and sequences (5.11.1 as before the clean pass)

**Suite v38**: no step on draft 26's acts; steps 1.3 and 2.4 walk money hops on the publication model (Money's).

**What can be walked.** A leg is, at the least, Terms [TQ1b] that rely on Terms [TQ1a] (`relies_on` [TQ1a]). [WQ1b]'s block 1 carries `chain: relied on [TQ1a]`, matching [TQ1b]'s `relies_on`. **A lie would show** where the words say *passed on from our distribution deal* and C5 names no such act. **Silent**: who is each leg's doer and receiving side, what passes: no field of draft 26 holds it since §5.11 left (the report, "What left the core"). **Missing**: no byte today; it would be a cMIP's parameters or a report block (stand-in: the MICS). Not walked further: section 5.

### Q2. The call for reports (5.11.2)

**Suite v38**: none on draft 26's acts. **What can be walked**: nothing: which Terms hold a passing-on task and who is called is the report block's (stand-in: the MICS), which has no field in any act today. **No byte today** (the MICS's rewrite). Section 5.

### Q3. Before paying: which agreements will report, and to whom (5.11.4)

**Suite v38**: none. **What can be walked.** A buyer [Y] reading [W6] (L6) sees C5 for [T6]'s own namings only; agreements further down a sequence are named in their own texts, not gathered (the lead's answer 7). **Missing**, and needed to decide before paying: no byte today (the MICS's report block; Money). Section 5.

### Q4. A data path beyond one leg (5.11.6)

**Suite v38**: none. **Nothing to walk**: K8 and the data path left draft 26 (the report, "What left the core", the MICS); no field holds a consent. Section 5.

### Q5. The buyer's leg: payment, confirmation by default, access (5.11.7)

**Suite v38**: steps 2.4, 6.1, 7.2 (publication model). **What can be walked** is L6 with the key delivery: [S6y], then the payment (Money: `stand-ins.md`, S-Q5), then [D6], [A]'s key delivery, field 0 [B6], field 2 present.

| Act | Its lines | Against | Said |
| --- | --- | --- | --- |
| [D6] (*stand-in*, Envelopes: the bake's text field and the key delivery) | V5 `opens: the media of [B6]` | reaches a text through [B6], whose text [WB6] has no `opens` line: by "Client conformance", "a line the header does not hold", so V5 reads **not in the header** | **not in the header** on V5; **silent**: no byte ties [D6] to the payment or to [S6y] (the companion's 2.1, [D]; Envelopes 12's key delivery payload holds fields 0, 1 and 2 only) |

**Silent**: "confirmation by default": no byte of draft 26 holds a confirmation since 5.11.7 left; the buyer cannot see, in any header, whether their access follows from their payment. **Missing**: a byte tying a key delivery to the assent or the payment it answers, e.g. the key delivery naming [S6y] (Envelopes' rewrite, stand-in). PROPOSAL (P-W5), for Envelopes' rewrite: a key delivery may name the act it answers, so that C5 shows it.

### Q6. The leg report's lines (17, with Money's K6)

**Nothing to walk**: K6 is gone to Money, the report block to the MICS; no act today carries "received, passed on, kept, still owed". Section 5.

### Q7. The contest, and the buyer's contest (21, 5.11.8; now 5.14.1)

**Suite v38**: steps 1.9 (an absent party's contest), 2.1, 2.4l (on draft 24's contest). **Draft 26**: 5.14.1, 5.6.1(b), §4.3; P13 and P14.

**The acts.** On L6's [T6]: later, [S7y], [Y]'s Statement within [T6], kind `contest`, `content` *not delivered*, `previous` [S6y]. Also [S7x], [X]'s contest, [X] no party and no holder of a filling.

| Act | Its lines | Against [W6], block 1 | Said |
| --- | --- | --- | --- |
| [S7y] | C2 [Y]; C3 `Agreements, Statement, contest`; C4 through [T6], by terms; C5 terms [T6] | shown, not compared | the verifier: counts where [k5] answers [Y]'s filling **valid**, unchecked without [k5] (5.14.1) |
| [S7x] | C2 [X]; C3 `…, contest`; C4 through [T6], by terms; C5 terms [T6] | shown, not compared | the verifier: **not shown** as an act of the agreement, naming 5.14.1 (P14) |

**Where a lie would show.** A contest signed by [A], the seller, presented as the buyer's: C2. A contest presented as about [T6] that names other Terms: C5.

**Where the header is silent.** Whether a contest counts: 5.14.1's answer. [S7x] and [S7y] read the same in the header; only C2 and the verifier's answer beside tell them apart (section 3, "Misleading", row 3).

**Where a line is missing.** **The contest's own words.** The contest's `content` is not read by the grammar (§4.3); its route reaches [W6], the Terms' words (5.2.4). A person reading [S7y] sees, as its text, the Terms' text, not the buyer's grievance. The byte that would fill it: a Statement field naming a Text act of its own, as L2's ending act (Agreements' rewrite). PROPOSAL (P-W6): a Statement MAY name a Text act of its own; its route stays through `terms`; C4 shows both.

### Q8. The baker's contest (5.11.9)

**Suite v38**: none on draft 26's acts. **Draft 26**: 5.14.1; the baker's rules are Envelopes' (stand-in: Envelopes).

**The acts.** [B8a], [B8b], two bakes of the same work [W] (V2); [T8a] for [B8a] (`envelope` [B8a]); [T8b] by [D] for [B8b]. [C], holding the baker's rights of [B8a], makes [S8c], kind `contest`, `terms` [T8b].

**What the header shows.** [W8b]'s A5 `envelope: [B8b]`; [B8b]'s own text [WB8b] holds `work: [W]`; [B8a]'s text holds `work: [W]` too. **Silent**: the two Terms' texts never show that [B8a] and [B8b] are of one work: each names its bake, and the bakes' lines stay in their own texts (the lead's answer 7). The person sees it only by opening both bakes' texts and comparing V2 by eye. **Silent**: that [C] holds the baker's rights: Envelopes' (stand-in). **Standing**: [C] is no known party of [T8b] and holds no filling: [S8c] is **not shown** as an act of [T8b] (5.14.1); a baker's contest, as draft 26 stands, can count only through a cMIP that gives [C] standing, a K7 kind or a power, and no grammar rule gives it. INFERRED: the baker's contest, as the report's line 8 frames it, has no standing under 5.14.1 unless the contested Terms themselves give it. TEXT, and this is where draft 26 places the baker's claim: §4.2 `envelope` and `envelope_at` are "Read by: the baker's rules, in Envelopes (§2)", and §2 names Envelopes as "where the rules for the baker's rights are written". So 5.14.1 was never where the baker's claim lives; see section 4, question for the MOR lead 6.

### Q9. What a filling gave, and how long (30, 57, 5.10.8)

**Suite v38**: steps 7.2, 7.5, 7.6, 7.9 (a subscription's months). **Draft 26**: 5.4.3, 5.8.5, 5.10.6, 5.10.7.

**Walked on L8's [T8].** [Y] reads `clock: [c]` and `cmip: [k1o], in body`. The filling's clock is the one [T8] names (5.8.5: "For a filling, the clock is the one its own Terms name"): A4 matches. **Silent**: how long a month is, what it gives: [k1o]'s reading of the words and its parameters. The anchoring of [S8y]: the verifier's. **Lie that would show**: words saying *a month on the calendar* over A4 naming a block height [c]: the person sees a clock other than the words'. **Missing**: K1's parameters: P-W1.

### Q10. New identities: when a spot stops taking fillings (5.10.5)

**Suite v38**: step 7.10 ("its spot takes no new identities"). **Walked on L6.** A1 shows `party 2, spot, under [k5]`. **Silent**: a date or a count after which [k5] takes no one: its parameters; after [T6]'s ending, no new assent counts (5.5.3), the verifier's. **A lie that would not show**: words saying *open to the first hundred* over parameters *open to the first ten*. **Missing**: P-W1.

### Q11. What a power to assent reaches: an agent's assent to Terms carrying a closing pointer (5.6.2)

**Suite v38**: step 1.10, "An agent signs for the giver" (Eve for Ben). **Draft 26**: 5.6.1(b), 5.5.4.

**The acts.** [T11], Terms by [A]: parties [A], [B]; `powers`: (sort `assent`, [k3a]), parameters *[G] may assent for [B]*. Later: [W11n], [T11n] by [A], `closing_pointer` [T11]; prepared with it, [S11g], an assent by [G], `for` [B], `under` [T11].

```
MOR header
act 1
signer: [A]
kind: Agreements, Terms
text: this text, directly, by body
chain: no longer valid [T11]
parties: party 1, signer [A]; party 2, signer [B]
ending: empty
cmip: [k1], in body
act 2
signer: to come
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
for: [B], under [T11]
MOR header end
```

| Line | [W11n], block 2 | [S11g] | Compared |
| --- | --- | --- | --- |
| C2 | to come | [G] | **not in the header** (who signs for [B] is [k3a]'s) |
| A2 | [B], under [T11] | `for` [B], `under` [T11] | match; beside it, valid or not under [k3a] |

**`to come` here is an extension of rule 5, said as such** (INFERRED, check F1). Rule 5's example is "the signer of an act made for an agreement, where the agreement's power decides who signs"; here the act is made for a *signer*, [B], under [T11]'s power, whose parameters name [G], and "only that cMIP reads" the parameters (§4). The principle ("A value the tool cannot know from bytes when it writes the text") carries; the example does not. And the block exists: an agent's act prepared with the text has a block of its own (section 1, point 4, as corrected).

**Where a lie would show.** Words saying *[B] signs this himself* over block 2's `for: [B], under [T11]` and `signer: to come`. **Silent**: whether [k3a] reaches an assent that carries a closing pointer: its parameters and rules. [B] reads, in [W11n], `no longer valid [T11]` beside `for: [B]`: the header shows both, and that [B] bears it ("The giver bears it, not the agent", the suite's 1.10). **Missing**: the sort of [T11]'s power, which is shown nowhere in [W11n] (the power is in [T11]'s text, as `cmip: [k3a], in powers`, sort dropped): P-W3. **Also**: [B] reads the same `to come` block whether [k3a] names [G] or another: the agent's identity is in [k3a]'s parameters.

### Q12. A judge (5.3.2)

**Suite v38**: steps 1.1 and 1.8 (an arbitrator), 3.7p (a chain of judgment). **Draft 26**: 5.3.2 left for a judge's cMIP; `authors` (§4.2), "No authors line" (the ledger, 29 November, 11:50).

**The acts.** [T12] by [A]: parties [A], [B], [J] (signers; [J] a party, DubWeb's choice for this case, not a requirement of the texts); `authors`: [A], [B]; `condition` [k4j], whose rule reads decisions of kind [k7j] signed by a party who is not among the authors. Later: [S12j], [J]'s Statement of kind [k7j].

```
parties: party 1, signer [A]; party 2, signer [B]; party 3, signer [J]
ending: conditions exist under [k4j]
cmip: [k1], in body
cmip: [k4j], in condition
```

**Where a lie would show.** Words naming another judge than [J]: A1 shows [J] among the parties, but not as judge. **Silent**: who the authors are: no line, by his "No authors line"; here a cMIP reads `authors` as an input to decide whose decision counts, so whether [J] is the judge or an author is decided by a byte the header drops. **Missing**: the authors, a byte that exists (`authors`, key 3). PROPOSAL (P-W7): where a cMIP an act uses declares that it reads `authors`, A1 marks each author's position (the companion's H1 lean, not written after his answer); for Nobody, allegedly (section 4, question 2). [S12j] is a later act: its `cmip: [k7j], in kind` is **not matching** against block 1's `cmip` lines, by the rule's words (the other reading, not in the header: "Two Dubs", row 7). Also: TEXT, the texts do not require [J] to be a party: §3.1 **Agreement** makes "every Statement whose `terms` names it" an act of the agreement, party or not, and a K4 cMIP is given "the acts held" (§6). Here [J] is named as a party by this walk's choice; INFERRED, the consequence follows from that choice: [J] is then a known party, the default ending would need [J]'s signature, and a judge so named is bound as a party, which the words may not say.

### Q13. The band and the venue (his 01:21–01:29; the report's line 13)

**Suite v38**: step 3.9al. **Draft 26**: 5.1.2, 5.5.2(e), 5.5.3. The companion's 2.3 walks the assent; DubWeb walks the ending.

**The acts.** [TA], the band's Terms: parties [a1], [a2], [a3]; `powers`: (sort `assent`, [k3a]); `condition` [k4a]. [TV], the venue's Terms by [N]: parties 1 [N], 2 the agreement [TA]; `condition` empty. Later, [TA] ends (its members' new Terms, `closing_pointer` [TA]).

**What [WV]'s header shows**: `parties: party 1, signer [N]; party 2, agreement [TA]` and `ending: empty`. The client labels *every known party, by default*; [TA] is a known party "whether or not it has ever signed" (5.5.2(e)).

**Silent**: that [TA] may end while still a party of [TV]; then [TV]'s default asks for an act in [TA]'s name, and [TA], ended, signs nothing that counts (5.1.2: "x's Terms, complete (5.4.1) and not ended"). The venue cannot end [TV] by default. Nothing in [WV]'s header warns the venue: the line is right, the consequence is not a byte. By the header's test this is no line (INFERRED); it is a client's label, PROPOSAL (P-W8): beside `ending: empty`, where A1 names an agreement, the client says *an agreement party that ends can leave this one unable to end*. The report's lean, "no core change; the venue foresees it in its own deal's ending condition", stands; the header shows whether the venue did: `ending: empty` means it did not.

### C14. What a contest does: whom it reaches, who answers it, who may make one (line 14)

**Suite v38**: none on draft 26's 5.14.1 beyond Q7's. **Draft 26**: 5.14.1; `powers` sort `contest`; a K7 kind.

**The acts.** [T14] by [A]: parties [A], spot under [k5]; `powers`: (sort `contest`, [k3c]), parameters *a contest by a filling holder reaches [J], who answers by a Statement of kind [k7j]*. Later: [S14y], [Y]'s Statement of kind [k7c] (a contest kind DubLaw builds), `content` *not delivered*; [S14j], [J]'s answer, kind [k7j], `relies_on` [S14y].

**[W14]'s header**, block 1, the sockets:

```
cmip: [k1], in body
cmip: [k3c], in powers
cmip: [k5], in parties, party 2
```

| Act | Its lines | Against block 1 | Said |
| --- | --- | --- | --- |
| [S14y] | C3 `Agreements, Statement, under [k7c]`; D1 `cmip: [k7c], in kind` | block 1's `cmip` lines hold [k1], [k3c], [k5], not [k7c] | **not matching**, by the rule's words (the other reading, **not in the header**: "Two Dubs", row 7) |
| [S14j] | C3 `…, under [k7j]`; C5 `terms [T14]; relied on [S14y]`; D1 `cmip: [k7j], in kind` | the same, not [k7j] | **not matching** (as [S14y]) |

**Where a lie would show.** Words saying *contests go to [J]* over Terms with no power: no `cmip … in powers` line. **Silent**: whom a contest reaches and who answers it: [k3c]'s parameters. Whether [k7c] is a contest at all: a K7 kind is any cMIP; only its D3 (K7) and its own text say what it states; the built-in `contest` kind and DubLaw's [k7c] read differently in C3 (`contest` against `under [k7c]`), and 5.14.1's standing rule names the kind `contest` only. INFERRED: a K7 contest kind is not under 5.14.1's standing rule; see section 3, "Two Dubs", row 6. **Missing**: the power's sort (P-W3); the answer's link to the contest is shown (C5, `relied on`).

---

## 3. Silent, missing, misleading

*Case by case. "Header row" names the template's row (header draft 1); "Rule" names draft 26's rule it rests on. A silence the header's own "No line" paragraph chose, or a verifier's answer, is listed so a person knows it, not as a fault.*

### Silent

| Case | What the header is silent on | What the person cannot see | Header row | Rule | A fault? |
| --- | --- | --- | --- | --- | --- |
| L1 | what [k4a] asks | whether "every known party" is what the cMIP counts | A3 ("Never what the conditions are") | 5.5.2 | no: by design; but see "Missing", P-W1 |
| L1 | whether a closing pointer closes | that a pointer that misses closes nothing | C5 | 5.5.4 | a question, not a header error: the line says what the field says (§3.3); see "Misleading" 1 |
| L2 | majority of what; two of which | whether they can be outvoted, or must sign | A3, D1 | 5.5.2 | yes: parameters (P-W1) |
| L2 | which K7 kinds end the agreement | by which acts the agreement may end | A3, D1 | 5.5.2(a), §4.2 `condition`, §6 K4 and K7 | yes: K4's parameters hold it (P-W1) |
| L3 | anchoring of Terms and notice | whether the Terms are provisional; when the notice counts | A4 | 5.8.5 | no: the verifier's |
| L3 | the notice period | how long they are bound after notice | A3 | 5.5.2 | yes: parameters (P-W1) |
| L4 | whether an act is at every keeper | whether an assent counts at all | A7 | 5.8.2, 5.4.1 | no: a fetch, the verifier's |
| L5 | "two" of three | how few keepers suffice | A7 ("The number itself is in the cMIP's parameters") | 5.8.3 | yes: parameters (P-W1) |
| L6 | what the spot asks; one filling or many; still taking people | what joining asks and gives | A1, D group | 5.10.1, 5.10.2 | yes: see "Misleading" 2 |
| L6 | which spot an assent fills | that they are party 2 | C1 to C5 of the assent | §4.3 | yes: "Missing" (P-W2) |
| L7 | that there is a fork | that neither ending has effect | C5 | 5.12.1, 5.12.3 | no: the verifier's; but C5 reads "no longer valid" ("Misleading" 1) |
| L7 | who may sign a resolve | whom they trust to settle | D1 | 5.12.5 | yes: sort and parameters (P-W3, P-W1) |
| L8 | that a filling is open | that the old agreement is not dissolved | C5, A3 | 5.5.3 | no: a computed answer |
| L8 | that the body's reader answers obligations | which cMIP decides what they still owe | D1, D3 | 5.5.3, §6 K1 | yes: see "Misleading" 5 |
| L9 | who the "we are" members are | who acts for the band | A1 (a root) | 5.1.2 | no: in "we are"'s own text (the lead's answer 7) |
| L9 | which "we use" pays | where the money goes | none | none | yes, unless `relies_on` names it (P-W4) |
| Q1 | doer and receiving side of a leg | what passes on | C5 | none since §5.11 left | no byte today (the MICS) |
| Q3 | which agreements will report | before paying, who learns of it | C5 | none | no byte today (the MICS) |
| Q5 | that a key delivery answers a payment | whether access follows payment | V5 | none | yes: "Missing" (P-W5) |
| Q7 | whether a contest counts | a contest with standing against one without | C2, C3 | 5.14.1 | partly: "Misleading" 3 |
| Q8 | that two bakes are one work | the baker's claim | A5, V2 in separate texts | Envelopes (stand-in) | by design (the lead's answer 7) |
| Q9 | how long a filling lasts | what a month is | A4, D1 | 5.10.7 | yes: parameters (P-W1) |
| Q10 | when a spot stops taking fillings | whether they are in time | A1 | 5.10.5 (gone to K5) | yes: parameters (P-W1) |
| Q11 | what [k3a] reaches; who the agent is | whether an agent may sign a pointer for them | A2, `to come` | 5.6.1(b) | yes: sort and parameters |
| Q12 | who the authors are | whose decision counts as a judge's | none ("No authors line") | 5.3.1 | yes, where a cMIP reads `authors` (P-W7) |
| Q13 | that an agreement party that ends blocks the default | that they may be unable to end | A1, A3 | 5.5.2(e), 5.1.2 | no line by the test; a client's label (P-W8) |
| C14 | whom a contest reaches, who answers | where a grievance goes | D1 | 5.14.1 | yes: sort and parameters |

### Missing: a person lacks a line to decide

| Case | The line missing | The byte that would fill it | Layer, or "no byte could" | Proposal |
| --- | --- | --- | --- | --- |
| L1, L2, L3, L5, L6, Q9, Q10, Q11, C14 | what a socket's cMIP is given: its parameters | the socket's parameters bytes (§4: "with its parameters, which only that cMIP reads") | a byte today; a header line by the template's next draft (the MICS) | P-W1: a D line `parameters`, a pointer, the parameters' fingerprint; the translation beside it the client's, labelled as the cMIP's |
| L2 | the ending act's own words | a Statement field naming a Text act of its own | no byte today: Agreements' rewrite | P-W6 |
| L2 | the K7 kinds that may end | the K4 socket's parameters (§4.2 `condition`: "which acts end the agreement"; §6 K4) | a byte today | P-W1 |
| L3 | the clock a notice names | a Statement field naming the clock | no byte today: Agreements' rewrite, or the clock's layer (stand-in) | for the MOR lead, question 7 |
| L6, Q10 | which spot a buyer's assent fills | a Statement field naming the role's position | no byte today: Agreements' rewrite | P-W2 |
| L7, Q11, C14 | a power's sort | `powers`, each entry's sort (encoding 3: 0 to 3, or a K7 hash) | a byte today | P-W3: `in powers, sort resolves` |
| L7 | whom a two-endings resolve's `for` names | `for` on the resolve | a byte today; the rule is unclear | for the MOR lead, question 8 |
| L9 | the "we use" a "we offer" pays through | `relies_on` of the "we offer" Terms | a byte today, if the templates write it | P-W4, for DubLaw's templates |
| Q5 | the act a key delivery answers | a field of the key delivery naming the assent or payment | no byte today: Envelopes' rewrite (stand-in) | P-W5 |
| Q7, C14 | a contest's own words | a Statement field naming a Text act of its own | no byte today: Agreements' rewrite | P-W6 |
| Q12 | the authors, where a cMIP reads them | `authors` (key 3) | a byte today; left out by his "No authors line" | P-W7, for Nobody, allegedly |
| Q1, Q2, Q3, Q4, Q6 | reports, legs, data paths, what a leg owes | the report block | no byte today: the MICS's rewrite; Money (stand-in) | none: section 5 |
| L8, Q13 | that a filling is open; that an ended party blocks the default | none: computed answers | no byte could; not header lines | P-W8, a client's label |

### Misleading: a line that reads as more than its byte, or a field that says more than its act does

| # | Line | Cases | It reads as | Its byte says only | Header row; rule |
| --- | --- | --- | --- | --- | --- |
| 1 | C5, a closing pointer written `no longer valid` | L1, L2(a), L7, L8, Q11 | the old agreement is closed | TEXT: the line says what the field says: "that agreement is no longer valid, and it once existed" (§3.3, **Closing pointer**). The act closes "only where its signatures meet that agreement's ending condition" (5.5.4). INFERRED (check F1): not a header error in the strict sense; the gap is between what the field says and what the act does, which is the verifier's, and the "No line" list keeps "whether an act is valid" out. A question for the MOR lead (question 1) | C5's form; §3.3; 5.5.4, 5.5.5, 5.12.3 |
| 2 | A1, a spot: "what the spot asks being that cMIP's parameters (K5), shown through the spot's D group" | L6, L8, Q10, C14 | what the spot asks is shown | the D group is D1, D3, D4: fingerprint, tasks, fee; no parameter | A1's form; 5.10.1 |
| 3 | C3 `contest`, with C4 `through [T], by terms` | Q7, C14 | an act of the agreement, its text the agreement's | the signer's Statement naming the Terms; a contest by one with no standing is **not shown** as an act of the agreement; its own words have no route | C3, C4; 5.14.1, 5.2.4 |
| 4 | A7 `at how many: empty`, today | L4, L5 | the socket is empty, so every keeper is needed | today no Terms can carry the socket: the line cannot read otherwise | A7; encoding 3, open item 15 |
| 5 | D1 `in body` with D3 `Agreements K1` for a body reader that answers obligations | L8 | a reader of words, "none: format only" (§6, K1, Trust) | the cMIP also decides whether a filling still applies, which bars dissolution | D1, D3; 5.5.3, §6 K1 |
| 6 | *Withdrawn as a fault of the header (check F1).* The first text of L7 wrote a resolve's C5 as `resolves [x]; [y]; continues [x]`, running two fields together. C5's own words write each entry "after its field's name": `resolves [x]; resolves [y]; continues [x]`, which keeps the fields apart. The fault was this walk's rendering, not the template's; L7 is corrected | L7 | n/a | n/a | C5's form; the least form, rule 5 |

### Two Dubs: where the core or the header is unclear, so two would fill a case differently

| # | Where | One Dub | Another | Cases | Texts |
| --- | --- | --- | --- | --- | --- |
| 1 | The order of C2 and C3 | `signer` then `kind` (rule 4: "C2 to C5") | `kind` then `signer` (the companion's 2.1 to 2.5) | all | header, least form rule 4; companion section 2 |
| 2 | The form of a closing pointer in C5 | `chain: no longer valid [T]` | `chain: closing_pointer no longer valid [T]` ("after its field's name") | L1, L7, L8, Q11 | C5's form |
| 3 | Whom `for` names on a resolve of two endings | the agreement's root, as 5.1.2 | each known party; or no `for` | L7 | 5.12.4, 5.12.5, §4.3 |
| 4 | Where the open-obligation check plugs in | it is the body's reader (K1), or called by it: built inside K1 | a cMIP of its own, as the suite's stand-in, with no socket, which §3.1 **Task** gives no place | L8 | 5.5.3; §6 K1; §3.1 **Task**; suite, Stand-ins |
| 5 | Where a collective's control cMIP sits | `powers` and `condition` | "terms field 35", which draft 26 does not give: then not an Agreements act | L9 | suite 3.9am, section 3b; draft 26 §4.2, §3.6 |
| 6 | A contest made by a K7 kind | under 5.14.1's standing rule | outside it: 5.14.1 names the kind `contest` | C14 | 5.14.1; §4.3 `kind` |
| 7 | Comparing a later act's `cmip` line (a K7 kind) with a Terms block holding `cmip` lines for other cMIPs | **not matching**: TEXT, "each of its lines but C1 to C5 against the line of the same name there ... by value"; the block holds lines named `cmip`, and by value they differ. This is the rule's literal reading (check F1), now used in section 2 | **not in the header**: "a line the header does not hold ... as not in the header", reading "line" as the line for that cMIP; the first text of this walk chose it | L2, L3, Q12, C14 | header, "Client conformance: matching" |
| 8 | "We use" whose only party is "we are" | a member signs it and is a known party | the suite's 3.9am, "its party's signature": invalid under 5.3.1 | L9 | 5.3.1, §3.2 **Author** |
| 9 | A notice "naming the clock" | the clock's layer anchors it, no field | a field of the Statement, which draft 26 does not give | L3 | suite 1.9i; draft 26 5.8.5, §4.3 |
| 10 | The suite's words beside draft 26's | "dissolved where no new agreement follows" (1.9i), "in force" (7.7b, 7.7c) | draft 26: dissolved is ended with no filling applying (§3.3); no "in force" (the report's check 3) | L3, L8 | suite 1.9i, 7.7b; draft 26 §3.3 |

---

## 4. Questions

### For the MOR lead, in one batch

*Each with DubWeb's lean, a proposal.*

1. **The closing pointer's line** (Misleading 1). The line writes what the field says (§3.3); what a person may misread is the gap between the field and what the pointer does (5.5.4). *Lean*: C5 writes what the byte is, `closing pointer [T]`, and the client shows beside it the verifier's answer (closes, or closes nothing, 5.5.4); or, keeping his words, `claims no longer valid [T]` (for Nobody, allegedly, question 3).
2. **The parameters' line** (P-W1). *Lean*: a D line `parameters`, the fingerprint of the socket's parameters, in every group; the translation the client's, labelled as the cMIP's, never the header's. For the header's draft 2.
3. **The power's sort** (P-W3). *Lean*: D1 for an entry of `powers` written `in powers, sort` and the sort. For the header's draft 2.
4. **A buyer's spot in the assent** (P-W2). *Lean*: Agreements' rewrite gives a Statement an optional field naming the role it fills, by position; A1's form translates it.
5. **"We use" with only an agreement as party** (Two Dubs 8). *Lean*: templates name a member as signer and author (DubLaw); the core is not changed for it; the suite's 3.9am rewritten so.
6. **The baker's contest** (Q8). Under 5.14.1 a holder of the baker's rights who is no party has no standing in another envelope's Terms; draft 26 places the baker's rights in Envelopes (§4.2 `envelope`, "Read by: the baker's rules, in Envelopes (§2)"). *Lean*: as written; the report's line 8 restated as Envelopes' rules for the baker, or a cMIP the contested Terms must name.
7. **A notice that names a clock** (L3, Two Dubs 9). *Lean*: the clock's layer gives the anchoring of any act; no Agreements field; the suite's 1.9i reworded.
8. **`for` on a resolve of two endings** (L7, Two Dubs 3). By 5.1.2, `for: [T7], under [T7]` reads as [T7] signing its own resolve. Is that meant? *Lean*: `for` names the agreement by its root, `under` its Terms, as 5.1.2.
9. **The open-obligation check's socket** (L8, Two Dubs 4). *Lean*: K1, as 5.5.3 says; it is built inside K1, and the suite's stand-in renamed as a body reader's part.
10. **A K7 contest kind and 5.14.1** (Two Dubs 6). *Lean*: 5.14.1's standing reads for every Statement a K7 cMIP declares a contest; or DubLaw builds on the kind `contest` and a power of sort `contest` only.
11. **Matching a later act's `cmip` line** (Two Dubs 7). By the rule's words, a K7 kind's `cmip` line against a block holding `cmip` lines for other cMIPs is **not matching**; the walk's first text read it **not in the header**. *Lean*: the header's next draft says which, since a client that labels every later ending act "not matching" calls a lawful act a mismatch.
12. **A Statement's own words** (P-W6), for endings and contests. *Lean*: optional, for Agreements' rewrite; the route stays through `terms`.
13. **The suite's gaps for the launch set.** No step for a majority ending; no stand-in for a buyer's spot (K5); steps 3.9am and 1.9i as above. *Lean*: v39 adds them.
14. **Header A1 against encoding 3's open item 23** (check F1). Item 23 says "The header's line A1 still shows a spot's sort and `what`"; A1 in the header, draft 1, at 96bd525e, shows `spot`, `under` and the cMIP only. One of the two texts is behind the other. *Lean*: item 23's sentence is stale; for the scribe.
15. **Encoding 3's key 10 against draft 26 §4.2** (check F1). Encoding 3's CDDL still lists `? 10 => receiver` (open item 19: "a checker of this text reads them as encoding 3 before P11 did"), while §4.2 gives Terms no `receiver` and §4 makes an act carrying a field "these tables do not give" not an Agreements act. A checker and the grammar disagree today; the header's M1 row still names key 10. *Lean*: for the codemeister, retire key 10 with Money's rewrite, and until then a checker gives it as §4 does.

*Questions 14 and 15 were added by the correction of check F1 (session G); they are findings for the MOR lead, not findings of this walk.*

### Where walk A and walk B differ in form: open

*Check F1 found that, where the two walks overlap, they agree on substance and differ on three forms. None is settled by the texts; each is named once here, and in walk B, as open.*

1. **How C5 writes a closing pointer.** Walk A: `chain: no longer valid [T]`; walk B, as first written: `chain: closing_pointer no longer valid [O]`. TEXT, C5: "`mact` for each entry, after its field's name; an entry of `closing_pointer` written `no longer valid`, an entry of `relies_on` written `relied on`". Whether `no longer valid` takes the field's name's place or follows it is not said. Walk A writes both special entries without the field's name, consistently.
2. **Whether D1 can be written today.** Walk A writes D1 from the socket's spec hash (encoding 3, E7: a socket is "a cMIP and its parameters"; today a spec hash, an `mspec`); walk B left every D group out. INFERRED (check F1): D1 can be written today; D3 and D4 cannot (routes table, Development: "none today").
3. **Whether the Terms side has an M1 line.** Walk A's stand-in S-L6 wrote `receiver` on [W6]'s block; walk B writes none. TEXT: §4.2 gives Terms no `receiver`; §4: a field "these tables do not give" makes the act not an Agreements act. Walk B's reading holds for today; S-L6 is corrected to it.

### For Nobody, allegedly, one at a time

1. **Do you need to see what an ending condition asks (two of three, thirty days' notice), in order to decide, or is its fingerprint and its tasks enough?** The header shows `conditions exist under [k4]`, as you said: "the core cannot say “these are the conditions” but only “condition exist under cMIPx”". The parameters are a byte the Terms carry. *DubWeb's lean*: show a pointer to the parameters in the header, so words that say *two of us* over parameters that say *one* do not match by fingerprint alone, and let the client show what the cMIP says they mean, labelled as the cMIP's.
2. **Where a cMIP reads the authors, as a judge's does, do you need to see who the authors are?** You said "Parties is what matters I’d say." *DubWeb's lean*: a mark in the parties line only where a cMIP the Terms use declares that it reads `authors`.
3. **Should the header write a closing pointer as "no longer valid", when the pointer closes nothing unless its signatures meet the old ending condition?** "No longer valid" is what the field says (draft 26, §3.3); the question is whether a person needs the line to say less than the field. *DubWeb's lean*: write it as a claim, `claims no longer valid`, and let the client show beside it whether it closed.

## 5. What could not be walked, and why

- **Q1 (in part), Q2, Q3, Q4, Q6**: legs, the call for reports, what a buyer learns before paying, the data path, the leg report. They rest on the MICS's report block and on Money's K6, which no act carries today (draft 26's report, "What left the core"); a walk would invent the acts. Stand-in: the MICS; Money.
- **Every Money line** (M1, M2, A6 on Terms, Money's acts): Money is not ready; walked in `stand-ins.md` only, labelled.
- **Every D3 and D4**: Development's task references for K1 to K9 and its specification act type are not written; in `stand-ins.md`.
- **Anchoring, keeper identifiers, clock identifiers**: the clock's layer, encoding 3's E6 and the MICS are not ready; compared as strings, labelled each time.
- **Nothing was run.** Every case is walked on paper from the texts; no code, no vector, no client, no MOR home was used.
- **Private and sealed acts**: none walked; they stay closed.
- **The referral, shares, the band's and baker's contests beyond Q7 and Q8**: the handover's items 3 and 4, outside this session's task (part 1 is item 5 over items 1 and 2).

## The counts

*COUNTED by a script over this file (DubWeb's, kept outside the repository), then, after the correction of check F1 (session G), recounted by hand and by `grep` over the corrected rows; where the correction changed no row, the script's count is kept. Each count says a text was applied, never that it works. Used is not checked: beside every count.*

| What | Count | |
| --- | --- | --- |
| Cases walked or opened (L1 to L9, Q1 to Q13, C14) | 23 | used is not checked |
| Comparison rows in section 2's tables | 39 | used is not checked |
| Of them, marked match | 24 (no match row changed) | used is not checked |
| Of them, marked not matching (by the rule's words; the first text read them "not in the header") | 5 | used is not checked |
| Of them, marked not in the header (L7's A2; L9's and Q11's C2; Q5's V5, new) | 4 | used is not checked |
| Of them, marked silent (L6's [S6y]; Q5's [D6], also not in the header on V5) | 2 | used is not checked |
| Mentions of "no byte today" in section 2 (none added by the correction) | 8 | used is not checked |
| Rows: silent 27; missing 13; misleading 6 (row 6 withdrawn, kept as a record); two Dubs 10 | 56 | used is not checked |
| DubWeb's proposals (P-W1 to P-W8) | 8 | used is not checked |
| Questions: for the MOR lead 15 (14 and 15 added by the correction); for Nobody, allegedly, 3 | 18 | used is not checked |

*End of the walk. DubWeb's; a proposal for Nobody, allegedly; nothing decided.*
