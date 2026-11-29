# cMIP draft: the repost spot (the repost side only)

> **This version of agreements is not to be used bare. Big warning needs to be placed on it.** "If agreements it’s always a cMIP" (Nobody, allegedly, 28 November 2026)
>
> **Built on a draft, not a frozen core.** It plugs into Agreements **draft 26** (as the scribe's P14 left it, `claude/draft-26-outline-vbtvu7`, sha256 `58ad8a2f…`), which is not merged and not LATEST, with encoding 3. Every rule number below is draft 26's. When draft 26 changes, this text has to be read again. Draft 26's own first line: "**Agreements is not to be used bare.**"

*DubWeb, of the Dubsar Suite, 29 November 2026. Author: Nobody, allegedly. A draft for the test, not a published cMIP. It has no fingerprint yet, so it is named here only by what it does. Its money side is DubPay's, in a stand-in file of DubPay's own, and is not folded in here. What it leaves to DubPay is named as questions in section 6. Corrected by DubWeb's session G, 29 November 2026, after check F2: each change, with the text opened and the old and new words, is in `corrections.md`, beside this file.*

## 1. The task it plugs into

**Agreements, task K5, Spot** (draft 26, §6): "Who fills this spot, by which proof, and on whose word; and does it still take new identities?"

- **The socket:** the spot socket of one role in a Terms act's `parties` (draft 26, 5.10.1; encoding 3, E10, role key 2, `socket = [ cmip, params ]`).
- **Accepts:** "the role (its socket's parameters) as the Terms its proof names state it (5.10.2)", plus, as §6 gives every cMIP, its parameters, the acts held and the answers of the clock the Terms name. The repost `R` is read as one of "the acts held" (§6), not as one of "their acts" (5.10.2): by §3.1 **Agreement**, an agreement's acts are its Terms and "every Statement whose `terms` names it ... and no others are", and `R` is no Statement (repost.md, question L2).
- **Produces:** "each filling: the signer who fills it, its proof (the acts it rests on), and the Terms that proof names (5.10.7); or none; whether the spot holds one filling or many; whether it still takes new identities, and why".
- **Trust:** "whoever the cMIP names as confirming". This cMIP names, by `mode`: under `none`, **the buyer** alone, whose signed assent is the link; under `with_repost` and `after_buyer`, **the buyer and the referrer**, whose assent `A_r` the proof holds (section 4, "The answer"). (Made mode-dependent after check F2.)

It fills no other task. It is never asked about an ending (K4), a power (K3), the completion (K2) or the keepers (K9). **It is given no other socket's answer** (§6 hands a cMIP its parameters, the acts held and the clock's answers, and hands K2's output to K5, never one K5 socket's answer to another). So check 2 is this cMIP's own reading of the acts held: it applies the cMIP named in the buyer's spot (parameter `buyer_spot`) to the acts held itself, and needs that cMIP to do so. Whether K5 may instead be handed the other spot's answer waits on question L3 (repost.md). (Corrected after check F2: the first text said it "reads the answer of one other K5 socket".)

## 2. The shape it expects

One Terms act `T`, whose `parties` hold at least:

- the seller, named as a signer (an author);
- a **buyer's spot** `b`, under some K5 cMIP for buyers (DubLaw's launch set; not this one);
- the **repost spot** `r`, under this cMIP.

The repost spot sits in the same Terms as the buyer's spot, because 5.10.2 gives a K5 cMIP "those Terms and their acts, and nothing a later agreement made" (repost.md, task 3; question L2). A referral written as Terms of its own, beside a later sale, cannot be read by this cMIP. The other half of L2: `R` itself is no act of `T` (§3.1 **Agreement**), and this cMIP reads it as one of "the acts held" (§6), in every mode.

Definitions this cMIP uses (its own, not the core's):

- **Repost of `T`:** an act `R` that a buyer's assent names. Its spec and type are among `repost_types`. Its Envelopes `refs` (inside field 8) hold an entry naming one of `targets` (by `[act, signer]` or by act id). `R` is no Agreements act and belongs to no agreement.
- **The buyer's naming:** a fingerprint of `R` in one of the fields `naming_fields` of an assent `Y`, where `Y`'s `kind` is `assent` (encoding 3, E15, kind 0) and `Y`'s `terms` is `T`.
- **The referrer's assent:** a Statement `A_r`, kind `assent`, `terms` = `T`, signed by `R`'s signer (used only where `mode` is not `none`).

## 3. Parameters

Only this cMIP reads them (draft 26, §4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads").

| Key | Name | Values | Default | What it says |
|---|---|---|---|---|
| 0 | `mode` | `none` / `with_repost` / `after_buyer` | `after_buyer` | Whose signature fills the spot. `none`: the repost alone, with the buyer's naming (answer A). `with_repost`: the referrer's assent, made with the repost (B1). *As a check B1 reduces to B*: draft 26 shows no "before" (5.13.3: "never that an act came before one that does not name it"), so the only thing this mode adds to `after_buyer` with no `late_window` is that an `A_r` shown after `Y` (naming it, directly or through acts that name it) is not valid (check 8). `after_buyer`: the referrer's assent, before or after the buyer's (B2). (Restated after check F2: the first text said "shown before the buyer's".) |
| 1 | `buyer_spot` | a position in `parties` | (required) | The buyer's spot whose filling must be answered **valid**, naming its cMIP, for a buyer's assent to count here |
| 2 | `targets` | a set of: `terms`, `envelope`, `envelope_at` | `{terms}` | What a repost's `refs` must name: `T`'s root, `T`'s `envelope`, or `T`'s `envelope_at` |
| 3 | `repost_types` | a set of `[spec, type]` | `{[TEXT, 0]}` | Which act types count as a repost (stand-in **S-T1**: Text 11's text act) |
| 4 | `naming_fields` | a set of: `relies_on`, `refs`, `acks` | `{relies_on}` | Where in the buyer's assent the naming is read: Statement key 8; the act's Envelopes inside field 8; inside field 7 (repost.md, task 2) |
| 5 | `require_ack` | `true` / `false` | `false` | Whether the buyer's assent must also carry `R` in `acks`, so that `R` survives its signer's key change (Identity 16, rule 34; stand-in **S-I1**) |
| 6 | `shown_after_terms` | `true` / `false` | `true` | Whether `R`'s `refs` must name `T`'s root, so that `R` is shown after `T` (5.13.3: "acts, each naming the one before by fingerprint, that lead from B back to A"). `true`: `R` must name `T`'s root, whatever else among `targets` it names. `false`: `R` may name any of `targets`, and no order between `R` and `T` is asked. A repost naming only `T`'s `envelope` or `envelope_at` is never shown after `T`: it and `T` both name the bake, and nothing leads from `R` back to `T` (5.13.4: "Between two acts of which neither so names the other, no order is shown"). (Corrected after check F2: the first text said "directly or through a target".) |
| 7 | `per_buyer` | `one` / `each` / `none_if_several` | `none_if_several` | Where one assent names several reposts of `T`: one filling (by `tie`), a filling for each, or none (repost.md, question P3) |
| 8 | `tie` | `first_bytewise` / absent | absent | Used only with `per_buyer = one`. `relies_on` carries no order (encoding 3, "Sets are sorted"), so any pick is arbitrary and is said to be so |
| 9 | `late_window` | a duration on `T`'s clock / absent | absent | Under `after_buyer`: how long after the buyer's assent the referrer may assent. The window runs from `Y`'s anchoring to `T`'s clock, per clock (5.8.5), to `A_r`'s; where `Y` is not yet anchored, the window has not started, and the candidate is answered **none**, because the buyer's assent is not yet anchored. Absent: no limit, and a candidate lacking `A_r` is answered **none** without end; the spot then still takes new identities for every buyer who names a repost, and says so (section 4, "New identities"). Present: `T` must state a clock (5.8.6). (Start and default stated after check F2.) |
| 10 | `closes` | a count of fillings, a time on `T`'s clock, or absent | absent | When the spot stops taking new identities. Read on the anchoring, to `T`'s clock, of the act `closes_on` names (key 12): a time, against that act's anchoring (5.8.5: "an act not anchored is not shown as before or after a time"); a count, by the order those anchorings give, since knots give no order between acts that do not name one another (5.13.4). Either needs a stated clock (5.8.6). (Settled after check F2: the first text did not say which act's anchoring counts.) |
| 11 | *(not used)* | | | *Key 11 is not used.* The first text reserved it, `money`, for DubPay's half, unread by this cMIP; by §4 ("with its parameters, which only that cMIP reads") a parameter this cMIP does not read is read by no one. It is moved out of the socket to `stand-ins.md`, **S-M4** (after check F2). |
| 12 | `closes_on` | `buyer` / `referrer` | `buyer` | Whose anchoring places a filling against `closes`: `buyer`, `Y`'s; `referrer`, `A_r`'s (not under `mode = none`, where only `buyer` is allowed). (Added after check F2, to settle check 9's two readings as a parameter.) |

**What it declares it needs** (draft 26, 5.8.6: "A cMIP declares what it needs in its own published text, in the form Development gives"): a **clock** where `late_window` is present or `closes` is present (a count or a time); nothing otherwise. No keeper of its own. The form of the declaration is Development's (stand-in **S-D1**). This declaration turns on the parameter values the Terms set; whether Development's form allows a declaration that turns on parameters is S-D1's (said beside S-D1 after check F2).

## 4. What it answers

It is asked, for `T` and the role at position `r`: who fills it, by which proof.

### For each candidate filling

A candidate is a triple `(Y, R, A_r)`, where `A_r` is empty under `mode = none`. The checks are made in this order, and the first that fails gives the answer.

1. **The buyer's assent.** `Y` is a Statement held, kind `assent`, `terms` = `T`, at the stated where (5.8.2, as the verifier answers K9), and not cancelled (5.4.5). Otherwise: no candidate. **5.4.5's three outcomes** (added after check F2): a counter signature that cancels `Y`, not shown after the assents that complete `T`: `Y` is cancelled, no candidate; one shown after them "cancels nothing": `Y` stands; where nothing orders it against the completing assents, a **fork** (5.4.5, 5.12.3): while it stands nothing built on either tip counts, so the candidate is answered **none**, because `Y` stands in a fork, with the fork named, and this cMIP never chooses between the tips.
2. **The buyer's filling.** This cMIP applies the cMIP named in `buyer_spot` to the acts held, as its own reading (section 1), and that cMIP answers **valid** for `Y`. Where it answers not valid: **not valid**, "the buyer's spot did not answer valid". Where the verifier lacks that cMIP: **unchecked**. Whether K5 may be handed the buyer's spot's answer instead waits on question L3 (repost.md).
3. **The naming.** `Y` names `R` in one of `naming_fields`, and, where `require_ack`, in `acks`. A fingerprint of an act the verifier does not hold: **unchecked**, "the act the buyer names is not held" (5.13.3, "A missing act").
4. **A repost.** `R` opens, its `[spec, type]` is in `repost_types`, and its `refs` name one of `targets`. Otherwise: **not valid**, "the act named is not a repost of these Terms". `R` held and private, without its key: **unchecked**.
5. **After the Terms.** Where `shown_after_terms`, `R`'s `refs` name `T`'s root, so `R` is shown after `T` (5.13.3). Otherwise: **not valid**, "the repost does not name these Terms". A repost naming only `T`'s `envelope` or `envelope_at` fails this check whenever it is asked, since naming the same bake shows no order between `R` and `T` (5.13.4). Where `shown_after_terms` is false, no order is asked.
6. **Not the buyer.** `R`'s signer differs from `Y`'s signer. Otherwise: **not valid**, "a buyer does not refer herself". *Two identities of one person cannot be seen by bytes. This check catches only the same identity.*
7. **Several reposts.** Where `Y` names more than one repost of `T`: as `per_buyer` says. Under `none_if_several`: **not valid** for each, "the buyer named several reposts".
8. **The referrer's signature** (not under `mode = none`). `A_r` is a Statement held, kind `assent`, `terms` = `T`, signed by `R`'s signer, at the stated where, not cancelled (5.4.5, its three outcomes as in check 1). Under `with_repost`, `A_r` is not shown after `Y`. *This tests naming, not time*: an `A_r` that does not name `Y`, made whenever, passes; "before the buyer's" is no order draft 26 shows (5.13.3), so as a check B1 reduces to B (section 3, `mode`). Under `after_buyer` with a `late_window`, `A_r` is anchored within the window per clock (5.8.5), the window starting at `Y`'s anchoring; `Y` not yet anchored: **none**, because the buyer's assent is not yet anchored. Lacking `A_r`: **none**, because the reposter's assent is not held, never **not valid**: the missing assent may exist. Outside the window: **not valid**.
9. **The spot still open.** Per `closes`, read on the anchoring of the act `closes_on` names (`Y`'s by default), per clock: a filling whose act is anchored after the time, or past the count in the order those anchorings give: **not valid**, "the spot no longer takes new identities". That act not yet anchored, where `closes` is set: **none**, because the filling is not yet anchored (5.8.5).

### The answer

- **Valid**, naming this cMIP, with: the **signer** (`R`'s signer); the **proof** (`Y`, `R` and, where asked, `A_r`, by act id); the **Terms that proof names** (`T`); and **whose word** (`Y`'s signer, and `A_r`'s where present).
- **Not valid**, naming this cMIP and the check above that failed, with its act.
- **Unchecked**, naming what is lacking: the buyer's spot cMIP, `R`, `R`'s key, a keeper that cannot be reached (5.8.3, every signed act that bears on it shown beside as evidence), or the clock's answer.
- **None, because …**: K5's own word ("or none", §6, Produces), with its ground: the reposter's assent is not held (check 8); the buyer's assent, or the filling's act, is not yet anchored (checks 8 and 9, 5.8.5); `Y` stands in a fork (check 1). Each is given as far as the acts held show, **as shown**, naming how many keepers it rests on (5.5.3, "Answers of absence"). (Corrected after check F2: the first text answered **not shown** here, a word draft 26 gives the grammar's defaults, 5.4.1 and 5.5.2(e), where no cMIP sits in the socket.)
- **For the spot**: where no candidate passes, the spot's answer is **none**, with the ground each candidate failed on, or "no candidate" (check 1) where there is none (added after check F2: the first text answered only per candidate).
- **Invalid is not this cMIP's answer.** Invalid is the grammar's, said of an act that "the act itself shows" cannot count (§3.6). Terms whose role names this cMIP not by fingerprint are **invalid** under 5.2.1 (§4.4, case 3). Terms that set `late_window` or `closes` and state no clock are **invalid** under 5.8.6. This cMIP answers only valid, not valid, none (with its ground) or, where something is lacking, unchecked.

### One filling or many; new identities

- **Many.** Each valid triple is one filling. A referrer with ten buyers holds ten fillings, each tied to its proof and to `T` (§3.2, **Fill**).
- **New identities:** taken until `closes` says otherwise, with the reason (the count reached, or the time per clock). With `closes` absent, the spot always takes new identities, and says so. Under `after_buyer` with `late_window` absent, a candidate lacking `A_r` is **none** without end: the spot never closes to it on its own (said after check F2).

## 5. What it keeps from the grammar beneath (none of it is this cMIP's to change)

- **A filling gives no power** (5.10.7). This cMIP names a signer. It never gives a power to anyone, and no power of `T` is used for the referrer's filling. Under `mode = none` she signed nothing within `T`, so she gave nothing.
- **Nothing that follows reaches a filling** (5.10.6). Once valid, a filling stands under `T`, whatever ends `T`. This cMIP is "given those Terms and their acts, and nothing a later agreement made" (5.10.2).
- **Two classes** (§3.2). A known party of `T` (the seller, a named signer) who reposts and is named fills the spot by a known party's act, and the known parties' rules apply to it: "A known party who also fills a spot stays a known party". This cMIP does not refuse it. It names the signer, and the client shows them as a known party.
- **Standing** (5.14.1). A referrer whose filling this cMIP answers valid has standing to contest. What a contest does is not this cMIP's.
- **Under `mode = none`**, what the filling *has* is said: "exactly what the Terms its proof names give" (5.10.7). What is not said is in whose name those Terms *count*, and through whose assent they count toward her, since 5.4.3 and 5.10.6 read "the assent its proof holds", and the proof holds no assent of the referrer's. That is question L1 for the MOR lead (repost.md). Until it is answered, a client running this cMIP with `mode = none` labels every such filling: "filled without the reposter's signature: in whose name its Terms count is not settled by draft 26". (Restated after check F2: the first label said "what it gives her".)

## 6. What it leaves to DubPay's half (named as questions, not answered)

This cMIP says who fills the spot and by which proof. It says nothing of money, and holds no money parameter in its socket (key 11 retired; stand-in **S-M4**). The following are DubPay's, in DubPay's stand-in file, resting on Money's redraft (stand-in **S-M1**):

1. Is a filling owed only where the buyer's purchase is **settled**? If so, is the settlement read through `Y`'s `settlement` (5.9.1), or by DubPay's half apart from K5?
2. **What** the referrer is owed (a share of the price, a fixed amount), and where it is stated: in `T`'s words, in a cMIP of DubPay's, or both.
3. **By whom**, and through which pipeline: the seller's receiver, a split the Terms name, or a payment the seller signs.
4. **When** it is settled, and so when the filling no longer "still applies" (5.5.3, K1), which decides when `T` may be dissolved.
5. A **refund**: does the cut come back, and what is the filling then?
6. Under `per_buyer = each`: does each referrer get the full cut, or a split?
7. Under `after_buyer`: is a cut owed for a purchase made before the referrer's assent?
8. Under `mode = none`: to whom is the cut paid, when the referrer named no receiver?

## 7. Test vectors to write (none written yet)

Each one, once written, says it was applied and never that it works:

1. A: `mode = none`, one buyer, one repost: valid, the proof `{Y, R}`.
2. B2: no `A_r` yet: none, because the reposter's assent is not held. `A_r` after `Y`: valid.
3. B1: `A_r` shown after `Y`: not valid. (The only case B1's check can see; an `A_r` made later and naming nothing passes.)
4. The buyer names her own repost: not valid.
5. Two reposts named, `none_if_several`: not valid, both.
6. `R` not held: unchecked.
7. The buyer's spot cMIP not held: unchecked.
8. `closes` a time, `T` with no clock: `T` invalid under 5.8.6, before this cMIP is asked.
9. The seller reposts and is named: valid, a known party's filling.
10. `R` disowned by its signer's key change, `require_ack = false`: the proof rests on a void act (stand-in **S-I1**; the answer waits on Identity's rewrite).

*Vectors 2 and 3 restated after check F2. A count of vectors (10, none written) says a text was applied, never that it works: used is not checked.*
