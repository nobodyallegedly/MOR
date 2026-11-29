# The buyer's spot, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session E, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Read at draft 26 commit `6b058a9a` (pull request 292; the file's sha256 `58ad8a2f…`, checked, as encoding 3's E2 gives it), header draft 1 at commit `96bd525e` (pull request 433), the freeze test suite v38 at commit `c894ab4c` (pull request 373). Marks: TRACED (to a rule, a line, a step), COUNTED (by the checker, rerunnable), INFERRED (DubLaw's).*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This cMIP is one of DubLaw's launch set. It is a draft, built on a draft. Do not sign under it with anything of value.

## 1. The task it plugs into

- **Task**: K5, Spot (draft 26, §6). TRACED.
- **Socket**: Terms, `parties`: the spot socket of one role (5.10.1; §4.2, `parties`). One role, one socket; a Terms act with two roles has two sockets, and this cMIP fills each apart (§6: "each role in `parties`" is its own socket). TRACED.
- **Its one question** (§6, quoted): "Who fills this spot, by which proof, and on whose word; and does it still take new identities?"
- One cMIP, one task, one socket. The open-obligation check is not part of it: it is K1's (`open-obligation-part-draft-1.md`).

**In plain words.** A buyer fills the spot by her own assent to the Terms, and, where the Terms carry a price, by a payment naming those Terms. She is then an unknown party: bound by those Terms alone, with no say in the ending, and nothing later reaches her (5.10.6). The spot holds one filling or many; it stops taking new buyers on a date, at a count, or once the agreement is ended.

## 2. Parameters

The role's spot socket is `[this cMIP's fingerprint, params]`; only this cMIP reads `params` (5.10.1). Each parameter is a proposal (INFERRED).

| Parameter | Type (draft 26's kinds, §4.1) | Meaning |
|---|---|---|
| `holds` | one of the words `one`, `many` | whether the spot holds one filling or many (§6, K5's "Produces"). `one` is read as `count` 1 |
| `count` | a number, 1 or more; optional, only with `many` | the most fillings the spot takes; past it, it takes no new identities |
| `until` | a point on the clock the Terms name, in that clock's form (§7, open); optional | after it, the spot takes no new identities, per clock |

No parameter names the price: the price is the Terms' own `amount` (5.9.2), held once, and this cMIP reads it there. No parameter names a confirmer: the buyer's own word, and Money's settlement where there is a price, are the whole proof (section 7, BS-3).

## 3. Accepts and produces

**Accepts** (§6's row, TRACED): "the role (its socket's parameters) as the Terms its proof names state it (5.10.2)", with, as every cMIP, its parameters, the acts held and the answers of the clock the Terms name (§6's opening).

**Needs more, named** (INFERRED; each a friction, section 13):
1. **Which spot.** The position of the role the question is about. 5.10.2 says "the role's position among their parties that the question gives": the question gives it; no field of the buyer's assent does (an assent's `content` is empty, §4.3).
2. **Whether the agreement is ended, and the order of the buyer's assent against the ending.** The answer of the ending condition (K4) for those Terms, and whether the assent is shown after the acts that met it (5.13.4), or anchored after it, per clock. §6's row for K5 does not give it (section 6 declares it).
3. **Whether the Terms are complete** (K2's answer, or the default of 5.4.1).

**Produces** (§6's row, TRACED): "each filling: the signer who fills it, its proof (the acts it rests on), and the Terms that proof names (5.10.7); or none; whether the spot holds one filling or many; whether it still takes new identities, and why". Here, for each filling: the signer; the proof (the assent, and the settlement where there is a price); the Terms; and its **class**: `unknown party`, or `known party` where the signer is named as a signer in the same Terms (§3.2).

## 4. The proof

A filling of the spot at position *p* of Terms T, by signer X, rests on (proposal, INFERRED, read from 5.10.2, 5.13.2 and 5.9.2):

1. **The assent.** A Statement of kind `assent`, its `terms` naming T, signed by X, in X's own name: no `for`, no `under` (5.6.3).
2. **The payment, where T carry `amount`.** The assent's `settlement` names a settlement that meets `stand-ins/payment-proof.md` (it names T as the Terms its payment read, 5.13.2; its amount is T's, 5.9.2; X is its payer). **That file is a stand-in: it waits for Money's redraft**, and is not part of this text.

On whose word: X's own signature, and, for the price, Money's (the settlement). No seller, witness or keeper confirms a filling (K5's "Trust": "whoever the cMIP names as confirming": here, none but these).

## 5. A buyer named as a signer is a partner

A Terms act that names the buyer in `parties` as a **signer** gives her no spot: she is a known party, "a partner, bound as the known parties are, by what she signed" (ledger, "A buyer named as a signer is a partner", 28 November, *Arrived at*, to check). TRACED. The two differ so (draft 26, §3.2, 5.5.2(e), 5.6.1(c), 5.10.6):

| | Through this spot (unknown party) | Named as a signer (partner) |
|---|---|---|
| What binds her | the Terms her proof names, and nothing later (5.10.6) | what she signed, the ending condition included (5.6.1(c)) |
| Her say in the ending | none; no ending counts in her name (5.6.1(c)) | by default her signature is needed (5.5.2(e)); under a named condition, as it says |
| An ending reaches her | never (5.10.6) | yes, as the condition says (5.6.1(c)) |
| A power over her | only one she gave in an act of her own (5.10.7) | any power of Terms she assented to, as a known party (5.6.1(b)) |
| A contest | counts where this cMIP answers her filling valid (5.14.1) | counts, a known party (5.14.1) |

**A known party who also fills this spot** stays a known party (§3.2): the filling is answered, with class `known party`, and the known parties' rules apply to it; the open-obligation check is not asked of it (scenario 8.29, 8.36).

**What a client must say before she signs** (client conformance, the ledger: "Warning a person before they sign as a party is a client's"; the words below are DubLaw's proposal, INFERRED):

- *Before an assent that fills this spot:* "You are taking part through a spot. You are bound by these Terms only, and no later act reaches what you get. You have no say in how this agreement ends. What you get lasts as these Terms' words say, on the clock they name [the A4 line; or: these Terms name no clock, so no term in time can be read from them]. This spot [holds one buyer / takes N / closes on D, per clock]."
- *Before an assent to Terms that name her as a signer:* "You are signing as a party: a partner. You are bound as every party is, by what you sign, its ending condition included [the A3 line]. The protection of those who buy through a spot does not stand for you. Under this ending condition [the D group of `condition`], an ending you do not sign can end what you have."

## 6. What it declares it needs

As 5.8.6 asks, in plain words; **the form is Development's and not written** (§7): `stand-ins/declaration-form.md`, labelled "stand-in: declaration form, waits for Development".

- **A clock**, where `until` or `count` is set, or `holds` is `one`: the Terms MUST state a clock (A4). Terms that set one of these and state no clock do not supply what this cMIP declares, and are **invalid** (5.8.6). With none of the three set, no clock is needed.
- **No keeper.** The keepers, where the Terms name them, are the verifier's, beneath this cMIP (5.8.2).
- **Beyond §6's row** (section 3): the ending condition's answer and the order of the assent against it; the completion's answer. A declaration naming another task's output has no form anywhere (friction F2).

## 7. The rules a verifier applies under it

Beneath (the grammar's, applied first, not this cMIP's): Terms invalid by §4.4 (a role's cMIP not named by fingerprint, case 3) are **invalid**; an assent whose `previous` names another signer's act is **invalid** (5.7.1); two assents of X naming the same `previous` are a **fork** (5.7.2), and neither is a proof; where a keeper the Terms name cannot be reached, whether the filling stands is **unchecked**, with the acts that bear on it shown (5.10.6, 5.8.3); Terms that state a clock and are not yet anchored are **not shown** as anchored, and nothing counts under them (5.8.5); without this cMIP, the filling is **unchecked** (5.10.2, §3.6).

Under this cMIP, each answer naming "the buyer's spot, draft 1" (its fingerprint):

- **BS-1** (MUST) The spot asked is the role at the position the question gives. Where the same Terms name two or more roles under this cMIP, the check is **not valid**, with the ground "an assent names no spot, and these Terms give two under this cMIP".
- **BS-2** (MUST) The proof holds an assent of X to T in X's own name. None held: **not valid**, as shown. An assent made for X under `for` and `under` is no proof of this spot (INFERRED: a filling begins by the holder's own act; 5.10.7 lets a power she gave change what she has afterwards).
- **BS-3** (MUST) Where T carry `amount`, the assent's `settlement` names a settlement meeting the stand-in. None named: **not valid**. Named and not held: **unchecked** (§3.6, 5.13.3). Held and failing the stand-in: **not valid**, with the stand-in's ground. The stand-in's own answer unchecked: **unchecked**. Where T carry no `amount`, no settlement is asked.
- **BS-4** (MUST) T are complete: the completion's check answers **valid** (K2, or "by default", 5.4.1). Not shown complete: **not valid**, as shown. Completion unchecked: **unchecked**. The assent need not be shown after the completing assents (INFERRED).
- **BS-5** (MUST) Once T are ended (K4 answers **valid**), the spot takes no new identities. An assent shown after the acts that met the ending (5.13.4), or anchored after the ending per clock, is **not valid**, with the ground "the agreement is ended: the spot takes no new identities". Where nothing orders them, the filling is **valid**, as shown, with the note "not shown before or after the ending" (INFERRED: the principle leans to the buyer; friction F3). Where the ending is **unchecked** and the assent is shown after the acts that would meet it, **unchecked**.
- **BS-6** (MUST) Where `until` is set: the assent's own anchoring to the Terms' clock (5.8.5) is at or before `until`, per clock. After it: **not valid**, per clock, "the spot closed on its date". Not anchored: **not valid**, per clock, "not anchored: its place against the date is not shown". The clock's answers not held: **unchecked** (5.8.5).
- **BS-7** (MUST) Where `count` is set (or `holds` is `one`): the proofs held that meet BS-1 to BS-6, of any signer, are ordered by their assents' anchorings, per clock. X's proof is a filling where fewer than `count` proofs are anchored before it and the place is clear: **valid**, as shown, per clock. Where `count` proofs are anchored before it: **not valid**, per clock, "the count is reached". Where proofs tied at one anchoring straddle the count: **not valid** for each, per clock, "tied at the count's edge, no order shown" (INFERRED). Not anchored: **not valid**, per clock, "its place in the count is not shown". A second proof of the same signer is one filling (INFERRED).
- **BS-8** (MUST) Class: X named in T as a signer: the filling is **valid** with class `known party` (§3.2); otherwise `unknown party`.
- **BS-9** (MUST) **Whether the spot still takes new identities**: **not valid** where T are ended (K4 **valid**), naming why; **not valid**, per clock, where the clock's latest answer is past `until`; **not valid**, as shown, where `count` fillings are held; otherwise **valid**, as shown (and per clock where `until` is set). The ending condition is asked here only for "ended or not", never about a filling (§6, K4).
- **BS-10** (MUST) A filling resting on an act of a branch whose tip was set aside, signed by one who signed none of that branch, is answered as if that tip had stood alone, and qualified **disputed** (5.12.6).
- **BS-11** (MUST NOT) Read a later agreement, a closing pointer, an ending, or a counter signature as changing a filling (5.10.2, 5.10.6). A counter signature cancels only for the completion (5.4.5); a buyer's walking back is her Terms' words' (K1), not this cMIP's.
- **BS-12** (SHOULD) Give each filling with its proof by act id and the Terms its proof names (5.10.7).

**A contest** from X (5.14.1, beneath, the grammar's): it counts as an act of the agreement where this cMIP answers X's filling **valid**; it is **shown**, naming 5.14.1. Without this cMIP, whether it counts is **unchecked**. From one who is no known party and holds no filling: shown as its signer's act, and **not shown** as an act of the agreement, naming 5.14.1.

## 8. What it never does

The six guarantees §6 keeps beneath every cMIP (TRACED), and how this one leaves each whole (INFERRED):

- **Who signed** (§5.1, §5.4, §5.6, §5.7): it reads only X's own signed assent; it never counts a filling in anyone else's name (5.10.3), never makes an assent a power (5.6.1(b)), and never adds the holder to an ending's signers (5.5.2(e)).
- **What names what** (§5.13): it reads the Terms by the assent's `terms`, the settlement by `settlement`, and order by knots or the clock only; it never reads a filling into a later agreement.
- **A fork** (§5.12): a fork in X's line is answered **fork** by the verifier before this cMIP is asked; it never chooses a tip.
- **The stated where** (§5.8): an assent not at the where is not among the acts it is given; an unreachable keeper stays **unchecked**.
- **An anchoring** (§5.8): `until` and `count` read only the assent's own anchoring to the Terms' clock; no reader's anchoring.
- **The unknown party's protection** (§5.10, 5.5.3): it gives no ending a way to a filling; its "no new identities" closes the spot to newcomers and leaves every filling already made.

## 9. The header lines a client shows

By header draft 1's line ids (TRACED): on T, **A1** (`parties`: `spot`, `under` and this cMIP's `mspec`), with its **D1/D3/D4** group (D3: `Agreements K5`); **A6** (`amount`) where there is a price; **A4** (`clock`) where `until` or `count` needs one; **A3** (`ending`). On the buyer's assent: **C2**, **C3** (`Agreements, Statement, assent`), **C4** (through `terms`), **C5** (`terms`, and `settlement`). On the settlement: **A6**, **M1**, **C5**.

Lines a person needs to decide, which the header lacks (INFERRED; friction F6): which spot her assent fills (no field, no line); the spot's parameters (`holds`, `count`, `until`), shown by no line, as A7's number is not; how long what she buys lasts (the K1 part's parameters; "what the words mean" takes no line); that the payment is tied to her (the payer takes no line).

## 10. Stand-ins

- `stand-ins/payment-proof.md`: the payment proof, **waits for Money's redraft** (Money draft 14; 5.9.1, 5.9.2, 5.13.2).
- `stand-ins/declaration-form.md`: **stand-in: declaration form, waits for Development** (§7; 5.8.6).
- `stand-ins/clock-and-anchoring.md`: the clock's identifier and an act's anchoring, **wait for §7's first two lines** (the clock's layer).

## 11. Vectors

`vectors/buyer-spot.json`. Run by `tools/dublaw/launch-set/buyer-spot/check.mjs`. No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 14, 15, 21).

## 12. Suite steps

v38 names **no K5 stand-in** (its "Stand-ins" list has fourteen, none for a spot); the companion's scenarios run on "R's K5 cMIP (a test cMIP)" (8.10, 8.11, 8.29, 8.36, 8.39). The steps that read a buyer's spot, with this cMIP in the socket (INFERRED, each walked in the vectors where marked):

- **7.10** (a listener's month): "its spot takes no new identities, no new assent counts": **passes**, by BS-5 and BS-9, only with the ending's answer declared as an input (F2); vectors bs-ended-*.
- **3.7w**, **3.9f** (owed back; a service undelivered to a buyer): the buyer is "an unknown party, the buyer having taken part through a spot": **passes** for the filling (bs-price-ok); the obligation is the K1 part's.
- **3.9am** (the album's buyers through its spot): **passes**: nothing of "we use" reaches a filling (bs-closing-pointer).
- **1.9d** (an investor holding a share by a spot): **does not fit**: the investor's proof is a stake's transfer, not an assent and a payment; another K5 cMIP (`stand-in: stake and transfer`'s side).
- Companion **8.10**: passes, but its "R takes no new identities … (5.10.5)" cites a rule that left the core; here it is BS-5's.

## 13. Friction and breaking

Each with the rule and DubLaw's lean, INFERRED. The report gathers them.

- **F1 (5.10.2, §4.3) — breaking.** No field says which spot an assent fills. An assent's `content` is empty; "the question gives" the position. Two roles under one cMIP cannot be told apart, and one assent may fill two spots under two cMIPs. *Lean*: a K7 kind "assent to a spot", or the assent naming the position; the core's word needed.
- **F2 (§6 K5's "Accepts"; the companion's 5.10.5) — breaking.** "Once the agreement is ended, its spots take no new identities, whatever its K5 cMIP answers: that answer is the core's" left the core with 5.10.5. Now only a cMIP says it, and §6 gives K5 no ending answer. A K5 cMIP that ignores the ending lets newcomers fill an ended agreement and so bar its dissolution; 5.5.3's "nothing made within it after its ending counts" catches only an assent shown after. *Lean*: the guarantee back beneath every cMIP, one line in §6 or 5.10.2.
- **F3 (5.5.3, 5.13.4).** An assent with no order against the ending: valid (BS-5, the buyer's side) or not. Two honest readers differ. *Lean*: valid, as shown; a client anchors the assent.
- **F4 (5.4.3, 5.4.5).** The counter signature reaches completion only; a buyer cannot withdraw by one. *Lean*: as written; her Terms' words say it.
- **F5 (§3.6, *A task's output*).** K5's "still takes new identities" must be said **valid**/**not valid**; and a count reached "as shown" is an absence read as a no. *Lean*: as written, qualified **as shown**.
- **F6 (header).** The lines missing in section 9.
- **F7 (§4.3, scenario 8.29).** "The signer does not assent to them again", but 8.29 has the author assent again to fill her spot. *Lean*: 8.29's assent is read as a Statement of kind `assent`, allowed; one sentence in §4.3.
