# Keepers: k of n, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

DubLaw, wave 4, session D. Author: Nobody, allegedly. Draft 26 read at commit `6b058a9a32779b3837348fed0c8c662c392df2d0` (pull request 292); the file's SHA-256 checked, `58ad8a2f…` (COUNTED); the tagged hash `c60cc43f559f675b24413ae6d6be08b32248c5218878af71a8522fbb8ef32a7d` taken from encoding 3's E2, not recomputed here. Every choice below that draft 26 does not make is marked **(proposal)**; it decides nothing.

> **WARNING**
>
> **"Agreements is not to be used bare."** (draft 26, §0)
>
> **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"** (Nobody, allegedly; the ledger, `docs/decisions.md`, 28 November, 14:06 and 13:58)

## 1. The task it plugs into

- **Task:** K9, Keepers (draft 26, §6).
- **Socket:** Terms: "the cMIP beside the keepers in `keeper`" (§6, K9; §4.2 `keeper`: "Beside them, a socket (task K9): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3)").
- **Its one question:** "Is this act at enough of the keepers named?" (§6, K9).

One cMIP, one task, one socket. It fills `stand-in: two of three keepers` (v38, Stand-ins; step 1.1) with `k` = 2 and three keepers named.

## 2. Parameters

Exactly one of the two (5.8.3: "a count or a set of the keepers named, never an order"):

| Parameter | Type | Meaning |
|---|---|---|
| `k` | a whole number, 1 ≤ `k` ≤ the number of keepers named | "a count ... of the keepers named": the act must be at `k` of them, any `k` |
| `set` | a set of keeper identifiers (§4.1: "an identifier (of a signer, a keeper or a clock)"), one or more, each one of the keepers named, each once | "a set of the keepers named": the act must be at every keeper of the set; the keepers named outside it are not asked |

Neither parameter carries an order: `set` is a set, sorted only as encoding 3's E18 sorts any set, and no rule below reads its order **(proposal)**. A set and a count together (k of a set) is not offered: draft 26 says "a count or a set" **(proposal)**; see section 13, F8.

## 3. Accepts and produces

- **Accepts** (§6, K9): "what the keepers named hold, for the act asked about, as the verifier fetched it (§3.4)". Beyond that, as every cMIP: its parameters, the acts held, the answers of the clock the Terms name (§6, head); this cMIP reads no clock. It needs nothing more, but one thing the core does not give: what "cannot be reached" is, against "does not hold" (`stand-ins/reaching-a-keeper.md`).
- **Produces** (§6, K9): "yes or no: whether the act is at enough of them, a count or a set, never an order (5.8.3); the same output for the same inputs, for anyone". As the verifier gives it: **valid** or **not valid**, naming this cMIP, with the keepers counted and the keepers that do not hold it (5.8.3); **unchecked** where an answer it needs is not there (5.8.3, §3.6).

## 4. What it declares it needs

In plain words: **a keeper**, at least one, named in the same Terms; with `k`, at least `k` keepers named; with `set`, every keeper of the set among the keepers named. It needs no clock. The form of the declaration is Development's and is not written (draft 26, §7): the need is stated in `stand-ins/declaration-form-keepers-k-of-n.md`, labelled "stand-in: declaration form, waits for Development".

## 5. The rules a verifier applies under it

Fetch answers per keeper are three: **holds** (it served bytes whose fingerprint is the act id), **does not hold**, **cannot be reached** (`stand-ins/reaching-a-keeper.md`). Write *h* for the keepers that hold it, *u* for those that cannot be reached, *n* for the keepers named.

- **KN-R1 (MUST) Parameters.** The socket carries exactly one of `k` and `set`, as section 2 says.
- **KN-R2 (MUST) What it needs** (5.8.6). Terms that name this cMIP and no keeper, fewer than `k` keepers, or a `set` naming a keeper they do not name, do not supply what it declares it needs: the Terms are **invalid**, under 5.8.6 (TRACED: "Terms that do not supply what a cMIP they name, in any socket, declares it needs (a clock, a keeper) are **invalid** as well").
- **KN-R3 (MUST) Parameters it cannot read.** `k` = 0, `k` not a whole number, both `k` and `set`, neither, an empty `set`, or a keeper twice in it: for every act asked about, **not valid**, naming this cMIP, ground "parameters this cMIP cannot read" **(proposal)**: nothing counts for the agreement under a socket nobody can read (F7).
- **KN-R4 (MUST) Valid.** With `k`: *h* ≥ `k`. With `set`: every keeper of the set holds it. The answer is **valid**, naming this cMIP, with the keepers counted; a keeper not reached, or not holding it, is named beside, and changes nothing (5.8.3: only a keeper "whose answer an act needs").
- **KN-R5 (MUST) Not valid.** With `k`: *h* + *u* < `k`. With `set`: a keeper of the set does not hold it. The answer is **not valid**, naming this cMIP, and "the verifier names the keepers that do not hold it" (5.8.3); the act "is no act of the agreement" (5.8.2). It rests on what the keepers fetched did not hold: it is given **as shown**, naming them (§3.6, 5.5.2(c) by analogy) **(proposal; F5)**.
- **KN-R6 (MUST) Unchecked.** Otherwise (with `k`: *h* < `k` ≤ *h* + *u*; with `set`: none of the set refuses it and one cannot be reached): **unchecked**, naming the keepers not reached, and "every signed act the verifier holds that bears on it is shown beside that answer as evidence" (5.8.3, **A keeper that cannot be reached**).
- **KN-R7 (MUST) Wrong bytes.** A keeper that serves, under the act id, bytes whose fingerprint is not that id does not hold the act **(proposal, INFERRED** from §3.1 **Fingerprint** and 5.8.1: "every verifier checks each act for itself").
- **KN-R8 (MUST) A relay the Terms do not name.** A copy there "is evidence a reader may show, and makes no act count" (5.8.2): shown beside the answer, never counted toward `k` or the set, whether or not a keeper can be reached.
- **KN-R9 (MUST NOT) Order.** It never reads when, or in what order, a keeper received or relays the act, nor any record a keeper signs (5.8.1: "gives no order and vouches for nothing"; 5.8.3: "never an order"). Its answer is the same for the same fetches, for anyone (§6, K9).
- **KN-R10 (SHOULD) Answers of absence under this cMIP.** That no act of a kind is held (no ending, nothing later in a line, no filling still applying) is given **as shown**, "naming how many keepers it rests on, and which" (§3.6; 5.5.3): the keepers reached. Where the keepers not reached could alone hold an act this cMIP would answer valid for (with `k`: *u* ≥ `k`; with `set`: every keeper of the set not reached), the absence is **unchecked** instead **(proposal, INFERRED; F3)**: an act could count there that no reached keeper holds. This is the verifier's answer, which rests on this cMIP's parameters; it is not K9's output.
- **KN-R11 (MUST) A filling where a keeper cannot be reached** (5.10.6). Where KN-R6 holds for an act a filling rests on, whether the filling stands is **unchecked**, every signed act that bears on it shown as evidence, and "it stays under its Terms for as long as their words say" (5.10.6). Where KN-R4 holds, the where is answered **valid**, naming this cMIP, and whether the filling stands is the spot's cMIP's (K5), even with a keeper down **(proposal; F2**: 5.10.6 read literally says unchecked whenever "a keeper the agreement names cannot be reached").
- **KN-R12 (MUST) Forks** (5.7.2, 5.5.5, 5.12.2). An act this cMIP answers **not valid** for "makes no fork"; where it answers **unchecked**, "whether it is a tip is **unchecked**" (5.7.2); where both acts are **valid**, the verifier answers **fork** as 5.7.2 says.
- **KN-R13 (MUST) The verifier lacks this cMIP.** Whether the act is at enough keepers is **unchecked** (5.8.3, §3.6), and so is every answer that rests on it.

The answer words it gives: **valid**, **not valid**, **unchecked** (its own); **invalid** (the Terms, KN-R2); **not shown** and **fork** (the verifier's, KN-R10, KN-R12), each naming this cMIP. It never gives **shown**: it orders nothing. Its qualifier is **as shown**; never **per clock** (it asks no time), and **disputed** reaches it only through 5.12.6, never by its own answer.

## 6. The default beside it

With the socket empty, the same questions are answered by the default of 5.8.3, every keeper named, "with the words 'by default'" (§3.6). This cMIP with `k` = *n* gives the same yes or no, naming itself instead; a verifier that lacks it answers **unchecked**, which the default never does (KN-R13).

## 7. What it never does

- **Who signed** (§5.1, §5.4, §5.6, §5.7): it reads no signature; an act at every keeper counts in no one's name by that.
- **What names what** (§5.13): it reads no knot; it orders nothing (KN-R9).
- **A fork** (§5.12): it never resolves or hides one; it only says, per act, whether the act is at the where (KN-R12).
- **The stated where** (§5.8): it never answers valid for an act at no keeper named: `k` ≥ 1, a set has one keeper or more (KN-R1, KN-R3); a copy elsewhere never counts (KN-R8).
- **An anchoring** (§5.8): it reads no clock and places nothing in time.
- **The unknown party's protection** (§5.10, 5.5.3): it never ends or reaches a filling; where it cannot answer, the filling is unchecked and stays under its Terms (KN-R11).

## 8. The header lines a client shows for it

By header draft 1's line ids (commit `96bd525e`): **A7** `keepers`: each keeper's identifier, then `; at how many: under` and this cMIP's `mspec`; **D1** `cmip` (`in` the socket beside `keeper`), **D3** `tasks` (`Agreements K9`), **D4** `fee` where its specification states one.

**What a person lacks:** the parameters. A7: "The number itself is in the cMIP's parameters, which no line shows". A person agreeing to Terms cannot see whether two of three, one of three, or a set of two named keepers will do (F10). Until encoding 3 gives the socket a key (open item 15), every Terms reads `at how many: empty` (header companion, line 284): the header shows the default over a Terms that names this cMIP.

## 9. Stand-ins

- Stand-ins used, each in its own file: `stand-ins/declaration-form-keepers-k-of-n.md` (waits for Development, §7); `stand-ins/keeper-identifier.md` (waits for Identity and Envelopes; encoding 3, E6, open); `stand-ins/reaching-a-keeper.md` (waits for the MICS: the three verbs). None rests on Money.

## 10. Vectors

`vectors/keepers-k-of-n.json`: 29 cases (COUNTED), every rule KN-R1 to KN-R13 and every answer word of section 5, in draft 26's field names, no bytes. Encoding 3's keys for the keepers' cMIP (open item 15), the closing pointer (14) and the price (21) are open; the vectors say so. Checker: `tools/dublaw/launch-set/keepers-k-of-n/check.mjs`.

## 11. Suite steps

- **v38, step 1.1** (`stand-in: two of three keepers`, three sealed keepers, one disappears), with this cMIP, `k` = 2, in the socket:
  - "the deal runs on the two that remain": **pass**, KN-R4 (case KN-02).
  - "every answer of absence naming those two": **pass**, KN-R10 (KN-17): *u* = 1 < `k`, so the absence rests on the two, as shown.
  - "an act held only in a party's copy, at no keeper, is unchecked for the deal": **fails as written** (KN-05, COUNTED). With the two remaining keepers reached and not holding it, *h* + *u* = 1 < 2: **not valid**, naming this cMIP, the two named as not holding it; the copy is evidence (5.8.2). It is **unchecked** only where too few keepers can be reached (KN-04). The step's answer fits the ledger's "Rely when a relay dies" (an act that *was* at a keeper now dead), not two live keepers that answer "not held".
  - "without it every keeper named must show an act": **pass**, the default (KN-25).
- Not a v38 step, but the companion's 8.38 ("Q answers yes for (3): it is at two of three"; absence "naming K1 and K2"): **pass**, KN-02, KN-17.

## 12. Friction and breaking

In the report, F1 to F14, shared with the two other texts of this session.

- **F2** (5.10.6 against 5.8.3): see KN-R11. INFERRED.
- **F3** (5.5.3, §3.6): when an absence under `k` of *n* is unchecked is not written. INFERRED.
- **F5** (5.8.3 against §3.6): a K9 "not valid" rests on keepers' "not held", an answer of absence. INFERRED.
- **F6** (§4.4): KN-R2's invalid has no case number. TRACED.
- **F7** (§6, §4.1): parameters a cMIP cannot read have no answer in the core. INFERRED.
- **F8** (5.8.3): "a count or a set": `k` of a set is neither. INFERRED.
- **F10** (header A7): parameters not shown. TRACED.
