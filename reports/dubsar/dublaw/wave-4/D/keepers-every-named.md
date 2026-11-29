# Keepers: every one named (cross verification), draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

DubLaw, wave 4, session D. Author: Nobody, allegedly. Draft 26 read at commit `6b058a9a32779b3837348fed0c8c662c392df2d0` (pull request 292); SHA-256 `58ad8a2f…` checked (COUNTED); tagged hash `c60cc43f559f675b24413ae6d6be08b32248c5218878af71a8522fbb8ef32a7d` taken from encoding 3's E2, not recomputed. Every choice draft 26 does not make is marked **(proposal)**.

> **WARNING**
>
> **"Agreements is not to be used bare."** (draft 26, §0)
>
> **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"** (Nobody, allegedly; the ledger, `docs/decisions.md`, 28 November, 14:06 and 13:58)

## 1. The task it plugs into

- **Task:** K9, Keepers (draft 26, §6). **Socket:** "the cMIP beside the keepers in `keeper`". **Its one question:** "Is this act at enough of the keepers named?"
- It writes out, as a cMIP Terms can name, the default of 5.8.3: "Where that socket is empty, an act must be at every keeper named." His words, the ledger, "Keepers: cross verification by default, a socket to lift it" (27 November, 23:52, to 28 November, 00:00): "Do we force cross verification, or simply redundancy." and "Agreed, and there is a socket to lift it."

Why name it when the empty socket gives the same yes or no: the answer names a cMIP the parties chose, not "by default"; the header shows `at how many: under` it, not `empty`, so a person sees that every keeper was chosen, not left (section 8). That is the whole difference **(INFERRED)**; see F11 in the report.

## 2. Parameters

None. A socket that carries parameters for it is read as EV-R2 says.

## 3. Accepts and produces

As §6's K9 row: **accepts** "what the keepers named hold, for the act asked about, as the verifier fetched it (§3.4)"; **produces** "yes or no: whether the act is at enough of them, a count or a set, never an order (5.8.3); the same output for the same inputs, for anyone". Beyond that it needs only what "cannot be reached" is (`stand-ins/reaching-a-keeper.md`).

## 4. What it declares it needs

In plain words: **a keeper**, at least one, named in the same Terms; no clock. The form is Development's, not written (§7): `stand-ins/declaration-form-keepers-every-named.md`, "stand-in: declaration form, waits for Development".

## 5. The rules a verifier applies under it

Fetch answers per keeper: **holds**, **does not hold**, **cannot be reached**, as in "Keepers: k of n", draft 1, section 5.

- **EV-R1 (MUST) What it needs** (5.8.6). Terms that name it and no keeper are **invalid**, under 5.8.6.
- **EV-R2 (MUST) No parameters.** A socket that gives it parameters: for every act, **not valid**, naming this cMIP, ground "parameters this cMIP does not take" **(proposal**, the same as KN-R3; F7).
- **EV-R3 (MUST) Valid.** Every keeper named holds the act: **valid**, naming this cMIP, every keeper named counted.
- **EV-R4 (MUST) Not valid.** A keeper named does not hold it (bytes of another fingerprint included, as KN-R7): **not valid**, naming this cMIP and the keepers that do not hold it (5.8.3), **as shown** **(proposal; F5)**; the act "is no act of the agreement" (5.8.2). A keeper that refuses it settles it, whatever the others: no unreached keeper's answer is then needed.
- **EV-R5 (MUST) Unchecked.** No keeper refuses it and one or more cannot be reached: **unchecked**, the keepers not reached named, every signed act that bears on it shown as evidence (5.8.3).
- **EV-R6 (MUST) A relay the Terms do not name**: evidence, counts for nothing (5.8.2), as KN-R8.
- **EV-R7 (MUST NOT) Order**: as KN-R9 (5.8.1, 5.8.3).
- **EV-R8 (SHOULD) Absence**: **as shown**, naming the keepers reached, while one or more is reached: an act this cMIP answers valid for is at every keeper, so at each one reached; **unchecked** where none is reached **(proposal, INFERRED; F3)**.
- **EV-R9 (MUST) A filling** (5.10.6): any keeper named not reached, and none refusing, leaves the filling's act **unchecked** under EV-R5, so the filling is **unchecked**, with evidence, and stays under its Terms. Under this cMIP 5.10.6's literal words and 5.8.3 agree (F2).
- **EV-R10 (MUST) Forks** (5.7.2): as KN-R12.
- **EV-R11 (MUST) The verifier lacks this cMIP**: **unchecked** (§3.6). The default never is: that is the one answer where naming it differs from leaving the socket empty.

Answer words: **valid**, **not valid**, **unchecked**; **invalid** (EV-R1); **not shown**, **fork** (EV-R8, EV-R10). Never **shown**. Qualifier **as shown**; never **per clock**.

## 6. The default beside it

With the socket empty, the same yes or no, "naming the default ... with the words 'by default'" (§3.6). "Keepers: k of n" with `k` = *n* gives the same yes or no too (F11): three ways to write one rule.

## 7. What it never does

As "Keepers: k of n", draft 1, section 7, each guarantee left whole the same way: it reads no signature (who signed), no knot (what names what), resolves no fork, never counts a copy elsewhere or an act at no keeper (the stated where), reads no clock (an anchoring), never reaches a filling (the unknown party's protection).

## 8. The header lines

**A7** `keepers`: each keeper's identifier, `; at how many: under` and this cMIP's `mspec`; **D1**, **D3** (`Agreements K9`), **D4** where a fee is stated. A person needs nothing more: it has no parameters. But until encoding 3 gives the socket a key (open item 15), A7 reads `at how many: empty` over a Terms that names it (header companion, line 284), which is the one thing this cMIP is for.

## 9. Stand-ins

`stand-ins/declaration-form-keepers-every-named.md` (Development, §7); `stand-ins/keeper-identifier.md` (Identity, Envelopes; E6); `stand-ins/reaching-a-keeper.md` (the MICS). None rests on Money.

## 10. Vectors

`vectors/keepers-every-named.json`: 17 cases (COUNTED), every rule EV-R1 to EV-R11 and every answer word above; no bytes (encoding 3, open items 14, 15, 21). Checker: `tools/dublaw/launch-set/keepers-every-named/check.mjs`.

## 11. Suite steps

No v38 step names a stand-in for it: cross verification is the suite's default ("Where several keepers are named, every one must show an act, unless a cMIP in their socket lifts it", v38, "The model in v38's steps"). Step 1.1's "without it every keeper named must show an act" runs the same with this cMIP named: **pass** (EV-03: with one of three keepers gone, every act after is **unchecked**; and the companion's 8.38 variant, "with no cMIP beside the three keepers, every keeper named is needed").

## 12. Friction and breaking

F1 (what "cannot be reached" is), F2, F3, F5, F7, F11, with rules and leans, in the report. INFERRED where marked.
