# cMIP draft: the repost spot (the repost side only)

> **This version of agreements is not to be used bare. Big warning needs to be placed on it.** "If agreements it’s always a cMIP" (Nobody, allegedly, 28 November 2026)
>
> **Built on a draft, not a frozen core.** It plugs into Agreements **draft 26** (as the scribe's P14 left it, `claude/draft-26-outline-vbtvu7`, sha256 `58ad8a2f…`), which is not merged and not LATEST, with encoding 3. Every rule number below is draft 26's. When draft 26 changes, this text has to be read again. Draft 26's own first line: "**Agreements is not to be used bare.**"

*DubWeb, of the Dubsar Suite, 29 November 2026. Author: Nobody, allegedly. A draft for the test, not a published cMIP. It has no fingerprint yet, so it is named here only by what it does. Its money side is DubPay's, in a stand-in file of DubPay's own, and is not folded in here. What it leaves to DubPay is named as questions in section 6.*

## 1. The task it plugs into

**Agreements, task K5, Spot** (draft 26, §6): "Who fills this spot, by which proof, and on whose word; and does it still take new identities?"

- **The socket:** the spot socket of one role in a Terms act's `parties` (draft 26, 5.10.1; encoding 3, E10, role key 2, `socket = [ cmip, params ]`).
- **Accepts:** "the role (its socket's parameters) as the Terms its proof names state it (5.10.2)", plus, as §6 gives every cMIP, its parameters, the acts held and the answers of the clock the Terms name.
- **Produces:** "each filling: the signer who fills it, its proof (the acts it rests on), and the Terms that proof names (5.10.7); or none; whether the spot holds one filling or many; whether it still takes new identities, and why".
- **Trust:** "whoever the cMIP names as confirming". This cMIP names **the buyer**, whose signed assent is the link (section 4).

It fills no other task. It is never asked about an ending (K4), a power (K3), the completion (K2) or the keepers (K9). It reads the answer of one other K5 socket of the same Terms, the buyer's spot (parameter `buyer_spot`), and nothing else's.

## 2. The shape it expects

One Terms act `T`, whose `parties` hold at least:

- the seller, named as a signer (an author);
- a **buyer's spot** `b`, under some K5 cMIP for buyers (DubLaw's launch set; not this one);
- the **repost spot** `r`, under this cMIP.

The repost spot sits in the same Terms as the buyer's spot, because 5.10.2 gives a K5 cMIP "those Terms and their acts, and nothing a later agreement made" (repost.md, task 3; question L2). A referral written as Terms of its own, beside a later sale, cannot be read by this cMIP.

Definitions this cMIP uses (its own, not the core's):

- **Repost of `T`:** an act `R` that a buyer's assent names. Its spec and type are among `repost_types`. Its Envelopes `refs` (inside field 8) hold an entry naming one of `targets` (by `[act, signer]` or by act id). `R` is no Agreements act and belongs to no agreement.
- **The buyer's naming:** a fingerprint of `R` in one of the fields `naming_fields` of an assent `Y`, where `Y`'s `kind` is `assent` (encoding 3, E15, kind 0) and `Y`'s `terms` is `T`.
- **The referrer's assent:** a Statement `A_r`, kind `assent`, `terms` = `T`, signed by `R`'s signer (used only where `mode` is not `none`).

## 3. Parameters

Only this cMIP reads them (draft 26, §4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads").

| Key | Name | Values | Default | What it says |
|---|---|---|---|---|
| 0 | `mode` | `none` / `with_repost` / `after_buyer` | `after_buyer` | Whose signature fills the spot. `none`: the repost alone, with the buyer's naming (answer A). `with_repost`: the referrer's assent, shown before the buyer's (B1). `after_buyer`: the referrer's assent, before or after the buyer's (B2) |
| 1 | `buyer_spot` | a position in `parties` | (required) | The buyer's spot whose filling must be answered **valid**, naming its cMIP, for a buyer's assent to count here |
| 2 | `targets` | a set of: `terms`, `envelope`, `envelope_at` | `{terms}` | What a repost's `refs` must name: `T`'s root, `T`'s `envelope`, or `T`'s `envelope_at` |
| 3 | `repost_types` | a set of `[spec, type]` | `{[TEXT, 0]}` | Which act types count as a repost (stand-in **S-T1**: Text 11's text act) |
| 4 | `naming_fields` | a set of: `relies_on`, `refs`, `acks` | `{relies_on}` | Where in the buyer's assent the naming is read: Statement key 8; the act's Envelopes inside field 8; inside field 7 (repost.md, task 2) |
| 5 | `require_ack` | `true` / `false` | `false` | Whether the buyer's assent must also carry `R` in `acks`, so that `R` survives its signer's key change (Identity 16, rule 34; stand-in **S-I1**) |
| 6 | `shown_after_terms` | `true` / `false` | `true` | Whether `R` must be shown after `T` (5.13.3), that is, whether `R` must name `T` (directly or through a target) |
| 7 | `per_buyer` | `one` / `each` / `none_if_several` | `none_if_several` | Where one assent names several reposts of `T`: one filling (by `tie`), a filling for each, or none (repost.md, question P3) |
| 8 | `tie` | `first_bytewise` / absent | absent | Used only with `per_buyer = one`. `relies_on` carries no order (encoding 3, "Sets are sorted"), so any pick is arbitrary and is said to be so |
| 9 | `late_window` | a duration on `T`'s clock / absent | absent | Under `after_buyer`: how long after the buyer's assent the referrer may assent. Absent: no limit. Present: `T` must state a clock (5.8.6) |
| 10 | `closes` | a count of fillings, a time on `T`'s clock, or absent | absent | When the spot stops taking new identities. A time needs a stated clock (5.8.6) |
| 11 | `money` | a fingerprint, or absent | absent | Reserved for DubPay's half (its stand-in file). **This cMIP does not read it**, and its answers never turn on it |

**What it declares it needs** (draft 26, 5.8.6: "A cMIP declares what it needs in its own published text, in the form Development gives"): a **clock** where `late_window` or `closes` is a time; nothing otherwise. No keeper of its own. The form of the declaration is Development's (stand-in **S-D1**).

## 4. What it answers

It is asked, for `T` and the role at position `r`: who fills it, by which proof.

### For each candidate filling

A candidate is a triple `(Y, R, A_r)`, where `A_r` is empty under `mode = none`. The checks are made in this order, and the first that fails gives the answer.

1. **The buyer's assent.** `Y` is a Statement held, kind `assent`, `terms` = `T`, at the stated where (5.8.2, as the verifier answers K9), and not cancelled (5.4.5). Otherwise: no candidate.
2. **The buyer's filling.** The cMIP of `buyer_spot`, asked of `Y`, answers **valid**. Where it answers not valid: **not valid**, "the buyer's spot did not answer valid". Where the verifier lacks that cMIP: **unchecked**.
3. **The naming.** `Y` names `R` in one of `naming_fields`, and, where `require_ack`, in `acks`. A fingerprint of an act the verifier does not hold: **unchecked**, "the act the buyer names is not held" (5.13.3, "A missing act").
4. **A repost.** `R` opens, its `[spec, type]` is in `repost_types`, and its `refs` name one of `targets`. Otherwise: **not valid**, "the act named is not a repost of these Terms". `R` held and private, without its key: **unchecked**.
5. **After the Terms.** Where `shown_after_terms`, `R` is shown after `T` (5.13.3). Otherwise: **not valid**.
6. **Not the buyer.** `R`'s signer differs from `Y`'s signer. Otherwise: **not valid**, "a buyer does not refer herself". *Two identities of one person cannot be seen by bytes. This check catches only the same identity.*
7. **Several reposts.** Where `Y` names more than one repost of `T`: as `per_buyer` says. Under `none_if_several`: **not valid** for each, "the buyer named several reposts".
8. **The referrer's signature** (not under `mode = none`). `A_r` is a Statement held, kind `assent`, `terms` = `T`, signed by `R`'s signer, at the stated where, not cancelled (5.4.5). Under `with_repost`, `A_r` is not shown after `Y`. Under `after_buyer` with a `late_window`, `A_r` is anchored within the window per clock (5.8.5). Lacking `A_r`: **not shown**, "the reposter has not assented", never **not valid**, because the missing assent may exist (as 5.4.1 answers a missing assent). Outside the window: **not valid**.
9. **The spot still open.** Per `closes`: a filling past the count, or anchored after the time, per clock: **not valid**, "the spot no longer takes new identities". A filling not yet anchored where a time is set: **not shown**, "not yet anchored" (5.8.5).

### The answer

- **Valid**, naming this cMIP, with: the **signer** (`R`'s signer); the **proof** (`Y`, `R` and, where asked, `A_r`, by act id); the **Terms that proof names** (`T`); and **whose word** (`Y`'s signer, and `A_r`'s where present).
- **Not valid**, naming this cMIP and the check above that failed, with its act.
- **Unchecked**, naming what is lacking: the buyer's spot cMIP, `R`, `R`'s key, a keeper that cannot be reached (5.8.3, every signed act that bears on it shown beside as evidence), or the clock's answer.
- **Not shown**: a missing referrer's assent (check 8), or Terms not yet anchored (5.8.5). Each is given as far as the acts held show, **as shown**, naming how many keepers it rests on (5.5.3, "Answers of absence").
- **Invalid is not this cMIP's answer.** Invalid is the grammar's, said of an act that "the act itself shows" cannot count (§3.6). Terms whose role names this cMIP not by fingerprint are **invalid** under 5.2.1 (§4.4, case 3). Terms that set a time in `late_window` or `closes` and state no clock are **invalid** under 5.8.6. This cMIP answers only valid, not valid or, where something is lacking, unchecked.

### One filling or many; new identities

- **Many.** Each valid triple is one filling. A referrer with ten buyers holds ten fillings, each tied to its proof and to `T` (§3.2, **Fill**).
- **New identities:** taken until `closes` says otherwise, with the reason (the count reached, or the time per clock).

## 5. What it keeps from the grammar beneath (none of it is this cMIP's to change)

- **A filling gives no power** (5.10.7). This cMIP names a signer. It never gives a power to anyone, and no power of `T` is used for the referrer's filling. Under `mode = none` she signed nothing within `T`, so she gave nothing.
- **Nothing that follows reaches a filling** (5.10.6). Once valid, a filling stands under `T`, whatever ends `T`. This cMIP is "given those Terms and their acts, and nothing a later agreement made" (5.10.2).
- **Two classes** (§3.2). A known party of `T` (the seller, a named signer) who reposts and is named fills the spot by a known party's act, and the known parties' rules apply to it: "A known party who also fills a spot stays a known party". This cMIP does not refuse it. It names the signer, and the client shows them as a known party.
- **Standing** (5.14.1). A referrer whose filling this cMIP answers valid has standing to contest. What a contest does is not this cMIP's.
- **Under `mode = none`**, what the filling *has* depends on draft 26's 5.4.3 and 5.10.6, "the assent its proof holds", where the proof holds no assent of the referrer's. That is question L1 for the MOR lead (repost.md). Until it is answered, a client running this cMIP with `mode = none` labels every such filling: "filled without the reposter's signature: what it gives her is not settled by draft 26".

## 6. What it leaves to DubPay's half (named as questions, not answered)

This cMIP says who fills the spot and by which proof. It says nothing of money. The following are DubPay's, in DubPay's stand-in file, resting on Money's redraft (stand-in **S-M1**):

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
2. B2: no `A_r` yet: not shown. `A_r` after `Y`: valid.
3. B1: `A_r` shown after `Y`: not valid.
4. The buyer names her own repost: not valid.
5. Two reposts named, `none_if_several`: not valid, both.
6. `R` not held: unchecked.
7. The buyer's spot cMIP not held: unchecked.
8. `closes` a time, `T` with no clock: `T` invalid under 5.8.6, before this cMIP is asked.
9. The seller reposts and is named: valid, a known party's filling.
10. `R` disowned by its signer's key change, `require_ack = false`: the proof rests on a void act (stand-in **S-I1**; the answer waits on Identity's rewrite).
