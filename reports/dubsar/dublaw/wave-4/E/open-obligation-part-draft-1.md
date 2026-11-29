# The open-obligation part, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session E, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Same ground and marks as `buyer-spot-draft-1.md`: TRACED, COUNTED, INFERRED.*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This part fills v38's `stand-in: open obligation check`. It is a draft, built on a draft. Do not rest a dissolution of anything of value on it.

## 1. The task it plugs into

- **Task**: K1, Body (draft 26, §6). TRACED.
- **Socket**: Terms, `body`: the cMIP beside the words (§4.2, `body`; 5.2.2).
- **Its one question** (§6, quoted): "What do these words say?"
- **The part of K1's output it is** (§6, K1's "Produces", quoted): "among them whether what a filling gave still applies, with its ground, on the clock its Terms name (5.10.6, 5.5.3)".

**The finding: it cannot be its own cMIP** (TRACED to §6 and §3.1, **Task**; the reading INFERRED). Draft 26 has one socket that asks "whether what a filling gave still applies": `body`, task K1. §6: "never two cMIPs in one socket", and the K1 socket already holds the cMIP that reads the words. No other field names a cMIP for this question, and "Every field of an act that names a cMIP is a task, and nothing else is" (§3.1). So this check is **a part of a K1 cMIP's output**, and the K1 cMIP is the main one. Written as its own text so that every K1 cMIP of the launch set (DubPay's `stand-in: words of sale` first) carries the same part, word for word.

**How a Terms act names it.** It does not, directly. Terms name a K1 cMIP in `body`'s socket, `[that cMIP's fingerprint, params]`, and that cMIP's published text says it carries this part (by quoting it whole, or by naming it by fingerprint as a piece it uses); this part's parameters are in the K1 cMIP's `params`, under `gives`. How a cMIP names a piece it uses is Development's (`stand-ins/declaration-form.md`). A client sees only the K1 cMIP's D group (D1 `in body`, D3 `Agreements K1`); no line names this part (friction O3).

**In plain words.** For each buyer who filled a spot, it answers: is something still owed to her under the Terms she bought? While anything is, the agreement is not dissolved, however it ends. It reads her Terms only, on their clock, never an ending.

## 2. Parameters

In the K1 cMIP's `params`, under `gives`: a list, one entry for each thing a filling gives (proposal, INFERRED). Each entry is one of:

| Entry | Type | Meaning: what is owed toward the holder, and until when |
|---|---|---|
| `{what: delivery}` | a word | a delivery is owed until an act delivering it is shown (`stand-ins/delivery.md`, waits for Envelopes' rewrite) |
| `{what: period, length}` | a word, a length on the Terms' clock (§7, open) | owed from the anchoring of the filling's assent, for `length`, per clock (the companion's 5.10.8, which left the core: "from the anchoring of the purchase") |
| `{what: until, point}` | a word, a point on the Terms' clock | owed until `point`, per clock |
| `{what: owed_back}` | a word | a payment owed back to the holder, while `stand-in: words of sale` says it is owed and it is not shown repaid (`stand-ins/owed-back.md`, waits for Money's redraft) |
| `{what: held}` | a word | given once, held by the holder's own acts; nothing owed after the proof (friction O1) |

## 3. Accepts and produces

**Accepts** (§6's K1 row, TRACED): "the Text act `body` names, by its act id (5.2.2)", with its parameters, the acts held and the clock's answers. **Needs more, named**: the filling, as the K5 cMIP gives it (signer, proof, Terms, class): §6's K1 row does not give it (friction O2).

**Produces**, for one filling: **valid** (what it gave still applies: an entry of `gives` is still owed), **not valid** (none is), or **unchecked**; with its ground (which entry, which act or which time) and qualifier (**per clock**, **as shown**).

## 4. What it declares it needs

In plain words, **the form is Development's and not written** (`stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development"): **a clock**, where `gives` holds `period` or `until` (5.8.6; a keeper is not a clock). No keeper. Beyond §6's row: the K5 answer for the filling (O2).

## 5. The rules a verifier applies under it

Answers name the K1 cMIP that carries this part, "with the open-obligation part, draft 1".

- **OO-1** (MUST) Asked only of a filling its spot's K5 cMIP answers **valid**, of class `unknown party`. A known party's filling is a known party's act (§3.2): this part is not asked of it, and the dissolution does not wait on it. K5 **unchecked**: this answer **unchecked**.
- **OO-2** (MUST) Read the Terms the filling's proof names, their words and their clock, and nothing a later agreement made (5.10.2, 5.10.6, 5.8.5). A closing pointer, a new agreement, an ending condition's answer are never read (5.10.6; §6, K4: "never asked about a filling").
- **OO-3** (MUST) `delivery`: owed until a delivery is shown, signed by a known party of those Terms (or one their words name), naming the filling's assent or settlement. None held: **valid**, as shown, "no delivery shown". One held: that entry is done.
- **OO-4** (MUST) `period`: owed while the clock's latest answer is before the assent's anchoring plus `length`: **valid**, per clock; past it, done, per clock. The assent not anchored: **valid**, per clock, "its start is not anchored: its end is not shown" (INFERRED: never a no from a missing anchoring).
- **OO-5** (MUST) `until`: owed while the clock's latest answer is before `point`, per clock.
- **OO-6** (MUST) `owed_back`: owed while the stand-in answers owed; done once it answers repaid; its answer unchecked: **unchecked**.
- **OO-7** (MUST) The clock's answers not held: **unchecked** (5.8.5). Terms carrying `period` or `until` and stating no clock: the Terms are **invalid** (5.8.6), before this part is asked.
- **OO-8** (MUST) **valid** where any entry is owed; **not valid** where every entry is done, naming each ground; **unchecked** where none is owed and one is unchecked.
- **OO-9** (SHOULD) `held` gives nothing owed: **not valid** for that entry alone.

**The dissolution, beneath** (the grammar's, 5.5.3, using this part): the agreement is dissolved (**shown**, as shown, naming the keepers it rests on) where it is ended (K4 **valid**) and this part answers **not valid** for every unknown party's filling held. Otherwise **not shown**, with the reason: not ended; a filling still applies (named); a filling's answer **unchecked**; or the K1 cMIP, or this part, not held. Never a yes from a missing act.

## 6. What it never does

- **Who signed**: it counts no act in anyone's name; a delivery is read only where its signer is a known party (or one the words name).
- **What names what**: a delivery counts only where it names the filling's assent or settlement; it never reads a later agreement.
- **A fork**: a fork in the holder's line, or a delivery that is a tip, is answered **fork** by the verifier first; nothing built on a tip is read.
- **The stated where**: an act not at the where is not among those it is given; an unreachable keeper leaves the filling **unchecked** (5.10.6).
- **An anchoring**: times only per the Terms' clock, by each act's own anchoring.
- **The unknown party's protection**: it is the protection's hinge (5.5.3): its errors lean to "still owed", so a missing act bars a dissolution and never ends what a buyer has.

## 7. The header lines a client shows

On the Terms: **C4** (`text`, by `body`), the K1 cMIP's **D1/D3/D4**; **A4** (`clock`). On a delivery: Envelopes' **V5** (`opens`), **C5**. The header lacks (INFERRED, friction O3): a line for what a filling gives and for how long (the `gives` entries are parameters, which no line shows, and "what the words mean" takes no line); a line naming this part inside the K1 cMIP.

## 8. Stand-ins

`stand-ins/declaration-form.md` (waits for Development); `stand-ins/clock-and-anchoring.md` (waits for §7's clock lines); `stand-ins/delivery.md` (waits for Envelopes' rewrite); `stand-ins/owed-back.md` (waits for Money's redraft; what is owed is `stand-in: words of sale`, DubPay's).

## 9. Vectors

`vectors/open-obligation.json`, run by `tools/dublaw/launch-set/open-obligation/check.mjs`. No bytes: encoding 3's open items 14, 15, 21.

## 10. Suite steps (`stand-in: open obligation check`)

- **3.7w** (owed back to a buyer): **passes** on the bar: a closing every member signs does not dissolve while `owed_back` is owed (oo-owed-back, oo-dissolve-blocked); **does not fit** the repayment's rails, debt rule and payers with no address: Money's, the stand-in only.
- **3.9f** (a service undelivered to its buyer): **passes**: `delivery` owed, not dissolved (oo-delivery-none); debts to creditors who bought through no spot are never asked here: no filling.
- **6.3** (each buyer's key delivered): **passes** with `delivery` done for each and the licence as `held` (oo-dissolve-shown); **fails** under the other reading of "still applies" (O1): a licence that still applies would bar the dissolution for ever.
- **7.10** (a listener's month): **passes**: `period` on the block-height clock: valid while the month runs, per clock, then not valid; dissolved after (oo-period-*); the part not held: not shown (oo-part-not-held).
- **9.4** (a second collective dissolves, none open): **passes** where every filling is held and done; as shown, naming the keepers.

## 11. Friction and breaking

INFERRED, each with its rule and lean.

- **O1 (5.5.3, 5.10.6, §3.3 Dissolved) — breaking.** Draft 26 says "still applies"; v38, the ledger's *Arrived at* and the stand-in's line say "still binds the known parties" and "an obligation open". A bought licence still applies for ever, so under the words a perpetual sale never dissolves, and v38 6.3 fails. *Lean*: read "still applies" as "something is still owed by the known parties toward the holder"; the core's word needed.
- **O2 (§6, K1's "Accepts").** K1 is given the Text act, not the filling; the part needs the filling (K5's answer) and its proof's anchoring. *Lean*: §6's K1 row adds "and, for this part, the filling K5 gives".
- **O3 (header; §6).** No line shows what a filling gives or for how long; a part inside a K1 cMIP has no D group. *Lean*: a header line for K1's machine parts, or the words must state them and a tool compare; Development's.
- **O4 (§6, "never two cMIPs in one socket").** Every K1 cMIP must carry this part, or no dissolution is ever shown; two DubPay K1 cMIPs might write it two ways. *Lean*: this text quoted whole by each.
- **O5 (the companion's 5.10.8, item 12).** Which act's anchoring starts a period (the assent, the settlement) is open. *Lean*: the assent's.
- **O6 (§3.6).** "valid" meaning "still owed" reads backwards to a person ("valid: not dissolved"). *Lean*: as written, the client's words beside it.
