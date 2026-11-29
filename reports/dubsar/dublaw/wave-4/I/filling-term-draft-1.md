# What a filling gave, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session I, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Read at draft 26 commit `6b058a9a` (pull request 292; the file's sha256 `58ad8a2f…`, checked), header draft 1 at `96bd525e` (pull request 433), the freeze test suite v38 at `c894ab4c` (pull request 373). It builds on wave one's E (`claude/dublaw-w4-e-buyer-spot`, `9e3a4f8b`, #457) and rewrites none of it. Marks: TRACED, COUNTED (by the checker, rerunnable), INFERRED (DubLaw's). The report's line 9: "What a filling gave, and how long (30, 57, 5.10.8): K1's parameters, the clock, the anchoring of the purchase."*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (`docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This part is a draft, built on a draft. Do not sell anything of value under it.

## 1. The task it plugs into

- **Task**: K1, Body (§6). **Socket**: Terms, `body`, the cMIP beside the words (§4.2). TRACED.
- **Its one question** (§6, quoted): "What do these words say?"
- **The part of K1's output it is** (§6, K1's "Produces", quoted): "a reading for people, and any parts for machines that other cMIPs and these grammar rules read: among them whether what a filling gave still applies, with its ground, on the clock its Terms name (5.10.6, 5.5.3)".
- **The main cMIP is the K1 cMIP** that carries it, as wave one's E found for the open-obligation part (`E/open-obligation-part-draft-1.md`, section 1): one socket, one cMIP; this is a part that every K1 cMIP of the launch set quotes whole. TRACED to E; the reading INFERRED.
- **Beside E's part, not over it.** E's part answers "is something still owed to the holder" (it bars the dissolution, 5.5.3). This part answers "what did the filling give, from when, until when", entry by entry. It reads the same `gives` list, unchanged, and adds what line 9 asks and E left open: which act's anchoring starts the term (E's O5), and the conditions a spot sets up for its holder (his answer 3).

**In plain words.** A buyer bought a month. This part says when her month started (the anchoring of her purchase, on the Terms' clock), when it ends, and whether it still runs now. A licence she holds has no end. A withdrawal the Terms offered her, made in time by her own act, ends what she was given. Nothing later reaches any of it.

## 2. Parameters

In the K1 cMIP's `params` (only that cMIP reads them, §4). INFERRED, each a proposal.

| Parameter | Type (§4.1's kinds) | Meaning |
|---|---|---|
| `gives` | E's list, unchanged (`E/open-obligation-part-draft-1.md`, section 2): `delivery`, `period` with `length`, `until` with `point`, `owed_back`, `held` | what a filling gives ("what those Terms give, as K1 reads it": the companion's item 30) |
| `from` | one of the words `assent`, `settlement`; optional | which act's anchoring is "the anchoring of the purchase" (the companion's 5.10.8). Absent: `assent`, as v38 7.9 has it ("her month is counted from her assent's own anchoring") and E's lean O5 |
| `conditions` | a list; each `{what: withdrawal, kind, within}`: the word, a K7 fingerprint, a length on the Terms' clock | a way out the spot sets up for its holder: a Statement of `kind`, in her own name, anchored within `within` of the start, ends what was given |

## 3. Accepts and produces

**Accepts** (§6's K1 row, TRACED): "the Text act `body` names, by its act id (5.2.2)", with its parameters, the acts held and the clock's answers. **Needs more, named**: the filling as the spot's K5 cMIP gives it (signer, proof, Terms, class), as E's O2; the anchoring of the act `from` names.

**Produces**, for one filling and one entry of `gives`: **valid** (it applies now), **not valid** (it does not: run out, withdrawn, or no filling), or **unchecked**; with its ground: the start and end points, per clock, or the act that ended it.

## 4. What it declares it needs

In plain words; the form is Development's and not written: `stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development". **A clock**, where `gives` holds `period` or `until`, or `conditions` is set. **No keeper.** Beyond §6's row: the K5 answer for the filling.

## 5. The rules a verifier applies under it

Beneath (the grammar's, first): a condition in time with no clock in the Terms is **invalid** (5.8.6); Terms that state a clock and are not anchored are **not shown** as anchored, nothing counting under them (5.8.5); a keeper that cannot be reached leaves the filling **unchecked** (5.10.6); a K1 cMIP held without this part: **unchecked**. Each answer below names the K1 cMIP "with what a filling gave, draft 1".

- **FT-1** (MUST) Asked only of a filling its K5 cMIP answers **valid**, of class `unknown party`. K5 **unchecked**: **unchecked**. No filling: **not valid**. A known party's filling: **not valid**, with the ground "a known party's filling: the known parties' rules apply (§3.2)" (friction F4).
- **FT-2** (MUST) Read the Terms the proof names, and nothing a later agreement made (5.10.2, 5.10.6): no closing pointer, no later Terms, no ending condition's answer (§6, K4: "never asked about a filling").
- **FT-3** (MUST) The start is the anchoring, on the Terms' clock, of the act `from` names: the proof's assent, or the settlement its `settlement` names. `from: settlement` where the proof holds none: **not valid**, "parameters out of form" (on the lean of question 11).
- **FT-4** (MUST) `period`: **valid** while the clock's latest answer is before start plus `length`; **not valid** from that point on; **per clock**, with both points. The start not anchored: **valid**, per clock, "start not anchored: its end is not shown" (as E's OO-4: never a no from a missing anchoring).
- **FT-5** (MUST) `until`: **valid** while the clock's latest answer is before `point`; then **not valid**; **per clock**.
- **FT-6** (MUST) `delivery`, `held`, `owed_back`: no term in time; **valid**, "no term in time". Whether a delivery is made, or a refund paid, is E's part (OO-3, OO-6).
- **FT-7** (MUST) A withdrawal (`conditions`): a Statement of the condition's `kind`, within the Terms, signed by the holder in her own name (no `for`, no `under`), anchored at or before start plus `within`, per clock, ends every entry but `owed_back` from its anchoring: **not valid**, per clock, naming it. Signed by anyone else, made for her under a power, anchored after the window, not anchored, or with no `conditions` set: it changes nothing. The kind's K7 cMIP not held: **unchecked**.
- **FT-8** (MUST) The clock's answers not held: **unchecked** (5.8.5).
- **FT-9** (SHOULD) Give each entry with its start and end points and the act the start rests on (5.10.7: "A verifier MUST name, with each filling, the Terms its proof names").

## 6. What it never does

- **Who signed**: only the holder's own act ends what she was given (FT-7; 5.10.7); no one's signature lengthens or shortens it.
- **What names what**: it reads the Terms by the assent's `terms`, the start by the act it names, and never a later agreement (FT-2).
- **A fork**: a forked assent or withdrawal is answered **fork** by the verifier first, before this part.
- **The stated where**: an act not at the where is not among those it reads (5.8.2).
- **An anchoring**: every point is the act's own anchoring to the Terms' clock (5.8.5); no reader's anchoring.
- **The unknown party's protection**: no ending reaches what a filling gave (5.10.6); a missing anchoring keeps it running, never ends it.

## 7. The header lines a client shows

On the Terms: **C4** (`text`), the K1 cMIP's **D1/D3/D4** (D3 `Agreements K1`), **A4** (`clock`), **A1** (the spot). On the assent: **C2**, **C3**, **C4**, **C5** (`terms`, `settlement`). On a withdrawal: **C3** (`under` and the kind's cMIP), **C5**.

Lacking (INFERRED): a line for each `gives` entry and its length, for `from`, and for the withdrawal window: the parameters take no line (as E's O3, and question 23 of the batch, already sent, for the parameters).

## 8. Stand-ins

- `stand-ins/declaration-form.md`, waits for Development (§7, third line; 5.8.6).
- `stand-ins/clock-and-anchoring.md`, waits for §7's first two lines; it points to wave one's C, whose file governs.
- `stand-ins/kinds.md`, the withdrawal kind (`kind:test-withdrawal`), waits for a K7 cMIP.
- The settlement, for `from: settlement`: DubPay's **S4** (`stand-in: settlement as a receipt or claim`) and **S5** (`stand-in: payment naming the Terms`) (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`; waits for: not named; and the purchase version goes). No file of mine.

## 9. Vectors

`vectors/filling-term.json`: 35 cases; `node tools/dublaw/launch-set/filling-term/check.mjs`: 35 of 35 match (COUNTED). No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 15, 14, 21).

## 10. Suite steps

v38 names no stand-in for this part; the nearest is `stand-in: open obligation check`, which E fills. Walked where it meets line 9 (INFERRED; vectors named):

- **7.9** (a subscription that states a clock): **passes**: "her month is counted from her assent's own anchoring" is FT-3's default (ft-from-assent-default); "one month" with no clock "refused in every client" is 5.8.6's invalid (ft-no-clock); provisional Terms, not shown (ft-provisional).
- **7.10** (a listener's month): **passes** for the term (ft-period-running, ft-period-run-out, ft-ending-not-read); the dissolution is E's part's.
- **6.3** (each buyer's key delivered; the licence a portable act): **passes** on this part (ft-held: the licence applies with no end); with E's part it shows O1 (below).
- **3.9f** (a service undelivered): **does not fit** a term: `delivery` has none (ft-delivery); the bar is E's.
- **1.8** (a missed deadline, `stand-in: milestone terms`): **does not meet** line 9: no filling; a deadline between known parties is wave one's C.

## 11. Friction and breaking

INFERRED, each with its rule and lean.

- **F1 (5.10.8 gone; 5.8.6) — two readers differ.** The companion's 5.10.8 said that where the Terms name no clock "no term in time can be read from them, and a verifier shows nothing about that term"; draft 26's 5.8.6 makes the same Terms **invalid** where the cMIP declares a clock. This part follows 5.8.6 and v38 7.9. *Lean*: as 5.8.6; the companion's line is no rule.
- **F2 (5.10.7; his answer 3) — two readers differ.** "Nothing changes what a filling has except an assent its holder signs … to Terms of a new agreement": read literally, a withdrawal the spot set up cannot end anything. His answer ("Whatever the unknown party spot sets up as conditions are accepted when signing for it") reads it as a condition she accepted, which "with every condition they put on it" (5.10.7) holds. *Lean*: using a condition the Terms set is reading them, not changing what she has; one clause in 5.10.7.
- **F3 (§6 K1; E's O1) — two parts, two answers.** For a licence held, this part answers **valid** (it applies, no end) and E's part answers "nothing owed" (OO-9). Both are honest readings of "still applies" (5.5.3). This is E's O1, made concrete (ft-held); question 3 of the batch, already sent. *Lean*: as question 3's: the dissolution reads "owed", the reading for people reads "applies".
- **F4 (§3.6).** For a known party's filling the honest answer is "this part is not asked", and §3.6 has no such word; **not valid** reads to a person as "she has nothing". *Lean*: a client shows the ground beside the word.
- **F5 (the anchoring of the purchase).** The assent, the settlement, or the later of the two: three readers, three starts (ft-from-settlement against ft-from-assent-default). *Lean*: a parameter, the assent by default.
