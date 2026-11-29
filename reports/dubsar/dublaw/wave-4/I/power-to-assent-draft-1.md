# A power to assent, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session I, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Same ground and marks as `filling-term-draft-1.md`. The report's line 11: "What a power to assent reaches (5.6.2): whether an agent's assent to Terms carrying a closing pointer signs that pointer." It rests **on the lean of question 9** of `questions-mor-lead.md` (already sent): "Counted in their signers' names" (5.5.4) is read "in the name 5.6.1 counts it in".*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (`docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> An agent under this power can end your agreements in your name, where you let it. It is a draft, built on a draft. Do not give it over anything of value.

## 1. The task it plugs into

- **Task**: K3, Power (§6). **Socket**: Terms, one entry of `powers`, of sort `assent` (§4.2). TRACED.
- **Its one question** (§6, quoted): "Does this act, of the kind this power's sort names, count in the parties' names: was it made by those who may?"
- One cMIP, one task, one socket. What follows from the assent (whether the pointer then closes the old agreement) is that agreement's ending condition's (K4, 5.5.4), not this cMIP's.

**In plain words.** Ana signs a mandate: Terms with Ben, giving an agent the power to assent for her. The agent signs new Terms in her name. Where those new Terms carry a closing pointer, the agent's assent would close Ana's old agreement for her. This cMIP says whether the mandate lets it: by default it does not; it does only for the pointers the mandate names, or for any but the mandate itself.

## 2. Parameters

The entry is `(assent, [this cMIP's fingerprint, params])`. INFERRED, each a proposal.

| Parameter | Type (§4.1's kinds) | Meaning |
|---|---|---|
| `agents` | a list of signer identifiers | who may assent for a grantor |
| `grantors` | a list of positions among the mandate's parties; optional | for whom; absent: every party it names as a signer (5.6.1(b) still asks that the mandate carry that party's assent) |
| `pointers` | the word `none` or `any`, or a list of roots; optional, absent: `none` | which closing pointers an assent made under this power may carry. `any` reaches every root but the mandate's own; the mandate's own root only by name |

## 3. Accepts and produces

**Accepts** (§6's K3 row, TRACED): "the Terms that give the power; the act asked about (a Statement of that kind)". **Needs more, named**: the Terms the assent names (its `terms`), to read their `closing_pointer`; they are among the acts held, so no new input.

**Produces**: **valid** or **not valid** (§3.6, *A task's output*), naming this cMIP, with the grantor and the agent.

## 4. What it declares it needs

`stand-ins/declaration-form.md` (waits for Development): **no clock, no keeper.**

## 5. The rules a verifier applies under it

Beneath (the grammar's, first, 5.6.1(b), 5.6.4, 5.7, 5.10.7): the act counts through `for` only where the mandate carries the grantor's own assent as a known party, was complete and not ended when the act was made; a filling gives no power; an act shown after the mandate's ending does not count, one with no order against it is **not shown** as counting; a fork in the agent's line is answered **fork**; a `previous` naming another signer's act is **invalid**. Each answer below names "a power to assent, draft 1".

- **PA-1** (MUST) The act is a Statement of kind `assent`, with `for` naming a signer and `under` naming the Terms that carry this power. Otherwise **not valid**. A `for` naming an agreement: **not valid** (this power is for signers; INFERRED).
- **PA-2** (MUST) Its signer is one of `agents`. Otherwise **not valid**.
- **PA-3** (MUST) Where `grantors` is set, the party `for` names is at one of its positions. Otherwise **not valid**.
- **PA-4** (MUST) The Terms the assent names are held. Otherwise **unchecked** (5.13.3).
- **PA-5** (MUST) Every root in those Terms' `closing_pointer` is reached by `pointers`: with `none` (the default), none is; with a list, each must be in it; with `any`, each but the mandate's own root. One root not reached: **not valid**, naming it. One assent, one answer: an assent to Terms that close two agreements, one reached and one not, is not valid for either.
- **PA-6** (MUST) Where PA-1 to PA-5 hold, **valid**: the assent counts in the grantor's name (5.6.1(b)), never in the agent's (5.6.3). **On the lean of question 9**, it then signs each closing pointer those Terms carry in the grantor's name, counted toward the ending condition of the agreement each names (5.5.4): **shown**, naming this rule. **As 5.5.4 is written** ("counted in their signers' names"), its signer is the agent, in whose name 5.6.3 never counts it, so it signs the pointer for no one: **not shown**. The vectors give both answers for every pointer case.
- **PA-7** (SHOULD) Report the assent with the power it was made under (the mandate, the entry's position), the agent and the grantor (as 5.12.5 asks for a resolve; here INFERRED).

## 6. What it never does

- **Who signed**: it never counts an assent in the agent's own name (5.6.3), and never in the name of anyone the mandate does not carry an assent from (5.6.1(b)).
- **What names what**: it reads the pointer by the `closing_pointer` field of the Terms the assent names; it decides nothing about whether the pointer closes: the old agreement's ending condition does (5.5.4).
- **A fork**: a fork in the agent's line is answered by the verifier before this cMIP is asked.
- **The stated where**: an assent not at the where of the new Terms is no act of that agreement (5.8.2) and never reaches this cMIP.
- **An anchoring**: it reads no clock; the mandate's ending is placed by 5.6.4.
- **The unknown party's protection**: a filling of the mandate's spot gives no power (5.10.7); an agent cannot assent, or close anything, in a holder's name.

## 7. The header lines a client shows

On the mandate: **A1** (`parties`), the power's **D1/D3/D4** group (D1 `in powers`, D3 `Agreements K3`). On the agent's assent: **C2** (the agent), **C3** (`Agreements, Statement, assent`), **C4**, **C5** (`terms`), **A2** (`for` Ana's `mid`, `under` the mandate's `mact`). On the new Terms: **C5**, the pointer written `no longer valid`.

Lacking (INFERRED): D1 shows the field, not the power's sort (`assent`), and no line shows `agents`, `grantors` or `pointers` (question 23 of the batch, already sent, asks for "a power's sort and positions"). And no line ties A2 on the assent to C5 on the Terms: a person sees "for Ana" and "O1 no longer valid" on two acts, never "this closes O1 in Ana's name". The client must say it; the header does not.

## 8. Stand-ins

`stand-ins/declaration-form.md` only (waits for Development). Nothing rests on Money.

## 9. Vectors

`vectors/power-to-assent.json`: 31 cases, 5 of them asking whether the assent signs a pointer, each with its answer on the lean and as written; `node tools/dublaw/launch-set/power-to-assent/check.mjs`: 31 of 31 match (COUNTED). No bytes: encoding 3's open items 14 (the closing pointer's key), 15 and 21.

## 10. Suite steps

v38 names no stand-in for a power to assent. The one step that names it (searched: "power to assent", "agent's assent"):

- **Core components, the closing pointer** (v38 line "The closing pointer: no longer valid … an agent's assent signs it for the giver unless the power's rule says otherwise (5.6.2)"): **passes on the lean of question 9** where `pointers` reaches the root (pa-sign-pointer); **fails as 5.5.4 is written** (as_written: not shown). **Does not fit** its default: the step reads "signs it … unless the power's rule says otherwise", a yes by default; this cMIP's default is no (pa-pointer-default-none). The step cites 5.6.2, which left the core.

## 11. Friction and breaking

INFERRED, each with its rule and lean.

- **F1 (5.5.4, 5.6.3) — breaking as written.** An agent's assent signs a closing pointer for no one: 5.5.4 counts the pointer's signatures "in their signers' names", and 5.6.3 never counts an act made for another in its signer's name. So no agent can close an agreement by assenting to new Terms. *Lean*: question 9's, already sent; nothing new asked.
- **F2 (the old 5.6.2's default) — two readers differ.** The rule that left the core said the agent's assent signs the pointer "unless the power's rule says otherwise"; v38 keeps that. With it gone, a cMIP chooses. An honest reader keeps the old yes; this one says no unless named, because an agent closing an agreement is an ending in the grantor's name (5.6.1(c)) that she may never have pictured. *Lean*: no by default; the default the core's, if anyone's.
- **F3 (5.6.4) — circular.** An agent may close the mandate itself, by assenting to Terms whose pointer names it; the assent is made before the ending it helps make, so 5.6.4 lets it count. Draft 26 is silent on an act that ends the agreement it is made under. *Lean*: only where `pointers` names the mandate's root (pa-own-root-listed), never by `any`.
- **F4 (header).** Section 7: no line joins `for` to the pointer it signs.
