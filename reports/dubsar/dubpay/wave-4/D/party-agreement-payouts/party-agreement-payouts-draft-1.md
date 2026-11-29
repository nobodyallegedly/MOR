# Payouts to a party that is an agreement, draft 1

Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.

*DubPay, wave 4, session D, 29 November 2026. Author: Nobody, allegedly. A proposal for the Dubsar Suite lead and, through the lead, the MOR lead: every choice below is DubPay's and decides nothing. Ground: Agreements draft 26 at commit `6b058a9` of `claude/draft-26-outline-vbtvu7` (pull request 292); the header, draft 1 (pull request 433); v38 (pull request 373); DubLaw's W4-B and W4-C (branches `claude/dublaw-w4-b-ending-signatures`, `claude/dublaw-w4-c-clock`); DubPay's Money stand-ins, `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` on `claude/dubpay-w4-stand-ins` (pull request 456). DubPay's W4-B (the waterfall split) is not pushed: v38's `stand-in: waterfall split` (S15) stands in its place. Marks: TRACED, COUNTED, INFERRED.*

> **WARNING.** **"Agreements is not to be used bare."** (draft 26, §0)
>
> His words (28 November, as `docs/decisions.md` records them): **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"**
>
> This cMIP is itself a draft, written on a draft. Every Money part of it rests on stand-ins, not on Money. Nothing here is a rule of the core.

## 0. In plain words

A band is an agreement (A): its members, its own words, its own ending condition. The band signs a deal (B) with a venue. The venue owes the band a fee. But an agreement has no wallet and no key: only people have payee pointers (Money draft 14). So who does the venue actually pay?

This cMIP answers that, and what the venue may ask before it pays:

1. **Who is paid.** The deal names the band by its root. The band's own words name one of its members as the one who receives for it. The venue pays that member's pointer, and how the member shares it with the others is the band's own split, not this cMIP's.
2. **What the venue may require.** That the band's ending condition is one the venue accepts; that the band has not ended; and, if the deal says so, that the fee is held (by the venue, or by a holder named in the deal) until a release is signed in the names the deal lists.
3. **What happens if the band ends first.** The band then signs nothing more. The deal says in advance whether the fee is still paid to the receiver the band's Terms named, or held. If the deal itself can only end with the band's signature (the default), held money stays held: the venue must foresee this in its own deal's ending condition, and this cMIP says where held money goes when the deal ends.

It never pays a new band agreement as the old one's successor: a closing pointer is no continuation.

## 1. The task it plugs into

- **Task**: **K1, Body** (draft 26, §6). **Socket**: the deal's `body`, the cMIP beside the words (§4.2). **Its one question** (§6, K1): *"What do these words say?"* TRACED.
- **What it gives as K1's "parts for machines"**: for each due the deal's words name, who is paid, to whom the payer pays it now, whether a held sum is released, where it goes, and whether a Money act is a payment of it.
- **This is the nearest fit, and it is a finding** (INFERRED; §13, F2). No task of §6 asks a question about payment: Money's payment task (task 6) is Money draft 14's, not one of draft 26's seven. K1 is nearest because DubPay's stand-ins already put the payment cMIP and the receiver in K1's parameters (S2, S6), and K1's row lets its output carry parts "that other cMIPs and these grammar rules read". The misfit: the answers turn on later acts (a release, an ending), beyond "what these words say"; and the `body` socket holds one cMIP, so this cMIP must be the deal's whole reader of its words. One cMIP, one task, one socket: K1 is the main one. The release and performed Statements are K7 kinds it reads, not written here (`stand-ins/kinds.md`).

## 2. Parameters

The deal's `body` socket parameters, which only this cMIP reads (§4). Positions count from 0 (encoding 3, E13).

| Parameter | Type | Meaning |
| --- | --- | --- |
| `payment_cmip` | a cMIP, by fingerprint | the payment cMIP that settles the price: `stand-in: payment cMIP named in the words` (S2), `stand-in: payment by rail` (S13) |
| `receiver` | an agreement, by its root | the party paid, named as an agreement among the deal's `parties` (§3.2, **Party**): `stand-in: receiver named in the words` (S6), in its form for an agreement |
| `payer` | a position in `parties` | the party who pays, named as a signer |
| `dues` | list of (id, amount, when) | each payment due: an id for this cMIP; an amount, in Money's form (`stand-in: price in Money's amount form`, S1); and when it falls due: `on_complete` (the Terms complete, 5.4.1), or a K7 kind and the positions in whose names a Statement of that kind must be held. Where the Terms carry `amount`, every due is in its unit and they sum to it (5.9.2: "It is held once") |
| `accept_party_conditions` | list of cMIPs, by fingerprint, or `default` | the ending conditions the payer accepts for the receiver agreement: its Terms' `condition` (K4) must be one of them, `default` standing for an empty `condition` (5.5.2(e)); an empty list accepts any |
| `hold` | absent, or (holder, release kind, release by) | where present, every due is held. `holder`: a position of a party named as a signer, who receives the payment into the hold; or none, the payer keeping it. `release_kind`: a K7 kind (`stand-ins/kinds.md`). `release_by`: the positions in whose names a release must be held; a position naming the receiver agreement is signed by its own signature (5.1.2) |
| `after_party_end` | `hold` or `pay_receiver_as_named` | what happens to a due once the receiver agreement has ended (5.5.3): held, or paid to the receiver its Terms named |
| `at_deal_end` | `owed_back` or `pay_receiver_as_named` | where a held sum goes once the deal itself has ended: owed back to the payer (`stand-in: refund route shown`, S8), or paid to the receiver as named |

## 3. Accepts and produces

**As §6's K1 row** (TRACED): it accepts "the Text act `body` names, by its act id (5.2.2)", and, like every cMIP, its parameters, the acts held and the answers of the clock the Terms name; it produces "a reading for people, and any parts for machines that other cMIPs and these grammar rules read".

**Beyond the row, it needs** (INFERRED), each given and never computed (`stand-ins/verifier-inputs.md`): the deal's completion (K2 or 5.4.1); the K4 answers of the receiver agreement and of the deal; **the receiver agreement's Terms, held, and the receiver its own K1 cMIP gives as a part** (S6, S7: §4 says a socket's parameters are read "only by that cMIP", so this cMIP reads the band's K1 output, never the band's parameters: §13, F4); 5.1.2's answer for an act made for that agreement; the K7 kinds it names; order (5.13.4), forks (5.7.2, 5.12.3, 5.12.6); and, from Money, each payment's verification answer and its rail fee (S3, S4).

**It produces**, for one due, the answer to one of five questions: **who is paid** (`payee`); **to whom the payer pays it now** (`pay`); **whether its held sum is released, and to whom** (`released`); **where its held or owed sum goes now** (`goes`); **whether a Money act is a payment of it** (`payout`).

## 4. What it declares it needs

**Nothing**: no clock, no keeper (5.8.6). In plain words, with what it reads from other sockets, in `stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development".

## 5. The money at each point

*The band and the venue (his 01:21–01:29), walked: for each point, who is owed, who holds, the payer's word, and where a payment to an agreement that has ended goes. The rules are in §6; the vectors in brackets (COUNTED, §10).*

**Point 1. B signed.** The venue has signed the deal's Terms; the band signs by its own signature, as its Terms require (5.1.2). Until the deal is complete (5.4.1), and until a due falls due, **no one is owed** and the venue pays nothing (PA-R3: **not shown**, as shown) [PA-08, PA-09]. **Holds**: the payer. **The payer's word**: its assent to the deal, nothing in Money. *Under a hold*, nothing is held yet either: the hold receives only what is due.

**Point 2. A payment due under B.** **Owed**: the band, as the deal's party. **Paid**: the member the band's own words name as its receiver (PA-R2; S7), never the band's root, which has no pointer [PA-01]. **Before paying**, the venue's client checks the band's ending condition against `accept_party_conditions` (PA-R4) [PA-13, PA-14] and that the band has not ended, as shown (PA-R5) [PA-12]. **Holds**: with no hold, the payer, until it pays; with a holder, the holder from the payment into the hold [PA-16] until a release is signed in every name `release_by` lists (PA-R7) [PA-18, PA-19]. **The payer's word**: its claim (Money draft 14, type 3), naming the deal's Terms in `fulfils` (`stand-in: payment naming the Terms`, S5), the payee the receiver; the receiver's receipt (type 2) is the payee's word; a Statement's `settlement` may name the receipt (`stand-in: settlement as a receipt or claim`, S4). The payment into the hold is matched against the price; the holder's payout is matched against the due, net of the rail's fee (`stand-in: price matched with payment`, S3) [PA-35, PA-38, PA-39].

**Point 3. A ends by its own condition while a party to B.** Its K4 answers **valid** (5.5.2(d)). From then on nothing counts in its name under the deal: 5.1.2 asks Terms "not ended" for an agreement's signature, and 5.6.4 places each act against the ending. **Owed**: what the deal's words say is owed for what was done; this cMIP does not change it. **Paid**: as `after_party_end` says, fixed before anyone signed: held (PA-R8: the payer does not pay) [PA-25], or paid to the receiver the band's Terms named, which stay fixed and readable after the ending (5.13.1) [PA-26]. A release that needs the band's signature can never be given after its end (PA-R8, **not valid**) [PA-27]. **Holds**: the payer, or the holder [PA-28]. **The payer's word**: none, until it pays as the parameters say [PA-30]. **Where a payment to an agreement that has ended goes**: to the receiver its Terms named, or nowhere until the deal ends; **never** to an agreement whose closing pointer names it (PA-R9) [PA-29]: a closing pointer says the old one "is no longer valid, and it once existed" and nothing more (§3.3); paying the new band is a new deal, signed by the venue (v38 3.9al: renew or exit).

**Point 4. B then unable to end by its default** (5.5.2(e)), **A's act being needed.** The deal names no condition, so it ends only with an act in the name of every known party, the band among them, and the band signs no more. **Owed**: unchanged. **Holds**: whoever held at point 3, **for ever**: the deal is never ended, a release needing the band can never be given, and a release made within the deal after its end would count for nothing anyway (5.5.3). This cMIP answers **not shown**, as shown, naming PA-R11 [PA-31]. **The payer's word**: none can move it. **Foreseen**, as the MOR lead's answer of 02:40 has it ("the venue foresees it in its own deal's ending condition"): with a deal whose condition the venue can meet alone (DubLaw's `ending-k-of-n-named`, its KN-29), the deal ends, and the held sum goes by `at_deal_end`: owed back to the venue (S8) [PA-32] or paid to the receiver as named [PA-33]; nothing new is paid under the ended deal [PA-44].

## 6. The rules a verifier applies under it

*Every answer names `party-agreement-payouts` (a working name: `stand-ins/spec-hash.md`) and its rule. Answer words: **valid**, **not valid**, **not shown**, **unchecked**, **fork**; qualifiers **as shown**, **disputed** (§3.6). COUNTED: 44 cases, every rule named, every word given.*

- **PA-R1. Parameters out of form (MUST).** Parameters missing `receiver`, `payer` or `dues`; a `receiver` that is not an agreement among the deal's `parties`; a `payer` or `holder` not named as a signer; a due out of Money's amount form; dues in another unit than the Terms' `amount`, or not summing to it; an empty `release_by`; an unknown word in `after_party_end` or `at_deal_end`: **not valid** for every question, naming PA-R1 [PA-06, PA-07]. *Draft 26 gives no case for a cMIP's own parameters out of form (§4.4), as DubLaw found (W4-B, friction 2).*
- **PA-R2. Who is paid (MUST).** The payee of every due is the signer that the receiver agreement's own K1 cMIP gives as its receiver (S6, S7). **valid**, naming that identity, where that signer is one of that agreement's parties named as signers [PA-01]; **not valid** where its words name no receiver, or one who is not its signer [PA-05, PA-43]; **unchecked** where its Terms are not held, where the verifier lacks its K1 cMIP, or where its receiver is itself an agreement (one level, S7) [PA-02 to PA-04]. The payee stays the same after that agreement's ending: its Terms are never replaced (5.5.1).
- **PA-R3. When a due falls due (MUST).** A due falls due once the deal is complete (5.4.1), and, where its `when` names a K7 kind, once a Statement of that kind naming the due is held within the deal in the name of every position listed (5.6.1, 5.1.2). Otherwise the answer to `pay` is **not shown**, as shown, with the reason [PA-08, PA-09]; **unchecked** where the completion is unchecked or the verifier lacks that kind's cMIP [PA-10, PA-11].
- **PA-R4. The payer's requirement: the party's ending condition read (MUST).** Where `accept_party_conditions` is not empty, the payer pays the receiver only where the receiver agreement's `condition` is one of them (`default` for an empty one); otherwise `pay` is **not valid**, naming PA-R4 [PA-13]. It reads the bytes of that agreement's Terms only, which are fixed (5.5.1). *What a K4 cMIP must say for a venue to accept it is DubLaw's (§11).*
- **PA-R5. The party not ended (MUST).** The payer pays the receiver directly only while the receiver agreement's K4 has not answered **valid**, the answer given **as shown** (5.5.3, an answer of absence); where it is unchecked, so is `pay` [PA-15].
- **PA-R6. Pay now, or into the hold (MUST).** With PA-R2 to PA-R5 met and no hold, `pay` is **valid**, as shown, naming the payee [PA-12, PA-14]. With a holder, `pay` is **valid**, naming the holder: the payment into the hold [PA-16]. With a hold kept by the payer, `pay` is **not valid** until a release to the payee is **valid** [PA-17].
- **PA-R7. Released on signed conditions (MUST).** A held sum is released by Statements of the release kind, made within the deal, naming the due and a direction (`payee` or `payer`), held in the name of every position `release_by` lists, a position naming the receiver agreement by its own signature (5.1.2). All held: **valid**, as shown, naming whom it goes to [PA-18]; **disputed** where one of them rests on an act of a branch set aside (5.12.6) [PA-21]. One lacking: **not shown**, as shown (the missing act may exist) [PA-19]; a tip of a forked line counts for nothing while the fork stands (5.7.2, 5.12.3) [PA-24]. No hold: **not valid** [PA-23]. The verifier lacks the kind: **unchecked** [PA-22]. **Two releases**, each held in every name, to different sides, no order shown: **fork**, and neither counts (§3.3, **Fork**: "or any other such pair") [PA-20]; *whether a cMIP may answer fork for a pair 5.12.2 does not list is unclear: §13, F6.*
- **PA-R8. The party has ended (MUST).** Once the receiver agreement's K4 answers **valid**: no act for it made after its ending counts under the deal (5.1.2, 5.6.4); `pay` follows `after_party_end`: `hold`, **not valid**, as shown [PA-25]; `pay_receiver_as_named`, **valid**, naming the payee of PA-R2 [PA-26, PA-42]. A release whose `release_by` names that agreement and which lacks its act is **not valid**, as shown: it can no longer be given [PA-27]. Under `hold`, `goes` is **not shown**, as shown, until the deal ends [PA-28]. A payment made against `hold` is not a payment of the due (PA-R12) [PA-30].
- **PA-R9. No successor by pointer (MUST NOT).** A verifier MUST NOT read a payment to the receiver of an agreement whose `closing_pointer` names the receiver agreement as a payment of a due under this deal: **not valid** (5.5.1: no act makes "one agreement go on as another"; §3.3, **Closing pointer**) [PA-29].
- **PA-R10. The deal has ended (MUST).** Once the deal's K4 answers **valid**: a release made within it after its ending counts for nothing (5.5.3): **not valid** [PA-34]; `pay` is **not valid** [PA-44]; and a held sum not released goes by `at_deal_end`: **valid**, as shown, naming the payer (`owed_back`, S8) [PA-32] or the payee of PA-R2 [PA-33]. Sums not yet due at the deal's end never fall due under this cMIP.
- **PA-R11. Held for ever under the default (MUST).** Where the receiver agreement has ended, `after_party_end` is `hold`, and the deal names no condition (5.5.2(e): the default asks the ended agreement's act), `goes` is **not shown**, as shown, naming PA-R11, with the reason [PA-31]. *SHOULD, client conformance:* a payer's client warns, before the payer signs, that these parameters with no condition of the deal's own can leave money held for ever (§9).
- **PA-R12. A payment of a due (MUST).** A Money receipt or claim is a payment of a due where: its `fulfils` names the deal's Terms (S5); its verification answer is valid (S4, Money draft 14 rules 8 and 10), **unchecked** where pending or unknown [PA-37]; it is in the due's unit and for its amount, or, for the holder's payout, its amount net of the fee the rail charged (S3, Money rule 21) [PA-36, PA-38]; and it is paid to whom PA-R6, PA-R7, PA-R8 or PA-R10 names, or into the hold [PA-39]: **valid**; otherwise **not valid** [PA-30, PA-35].
- **PA-R13. Never through a filling (MUST NOT).** A payment by the holder of an unknown party's filling of the deal (a ticket buyer) is no payment of a due under this cMIP: **not valid**, and no answer of this cMIP reaches that filling (5.10.6) [PA-40].
- **PA-R14. Lacking (MUST).** Where the verifier lacks this cMIP, every answer under it is **unchecked** (§3.6, *A task's output*; §6) [PA-41].

## 7. What it never does

The six guarantees §6 keeps beneath every cMIP (TRACED), and how this one leaves each whole (INFERRED):

- **Who signed** (§5.1, §5.4, §5.6, §5.7). It counts a release or a performed Statement only in the names 5.6.1 and 5.1.2 count it; an ended agreement's act after its ending counts for nothing (PA-R8). It never makes the band's receiver sign for the band: the receiver signs Money receipts in its own name, and nothing it signs counts in the band's name.
- **What names what** (§5.13). A payment names the deal's Terms in `fulfils` (S5); the payee is read from the band's own Terms by the band's K1 output, never from a pointer the deal does not name; a closing pointer is read as no continuation (PA-R9).
- **A fork** (§5.12). A tip counts for nothing while its fork stands (PA-R7); two releases unordered are a fork, neither chosen (PA-R7).
- **The stated where** (§5.8). An act not at the stated where is not held for this cMIP (as K9 answers, given).
- **An anchoring** (§5.8). It reads no time and declares no clock (§4).
- **The unknown party's protection** (§5.10, 5.5.3). No answer reaches a filling; a buyer's payment is never a due's (PA-R13); the deal's end, which moves held sums (PA-R10), moves nothing a filling holds.

## 8. The header lines a client shows for it

By header draft 1's line ids (TRACED to its template):

- **On the deal's Terms**: C1, C2, C3 (`Agreements, Terms`), C4 (`directly, by body`), A1 (`party 0: signer` the venue; `party 1: agreement` the band's root, `mact`; a holder as `signer`), A3 (`conditions exist under` the deal's condition, or `empty`), A6 (the price: value, then the unit's `mspec`), and one D group for this cMIP: D1 (`mspec`, `in body`), D3 (`Agreements K1`), D4 (no fee).
- **On the payer's claim and the receiver's receipt**: C1 to C5 (C4 `through` the deal's Terms `by fulfils`; C5 `fulfils`), M1 (`receiver`: the band's receiver's `mid`), A6 (the amount). They have no block of their own (the header's "Blocks"): their A6 is compared with the deal's, and their M1 finds no line in the deal's block.
- **On the band's Terms**, a separate act with its own text: A3 (`conditions exist under` its condition), which the venue reads before signing (PA-R4).

**Lines a person needs to decide, which the header lacks** (INFERRED; §13, H1 to H4): **who is actually paid** (the band's receiver, a person, while the deal's A1 shows only the band's root); **the band's ending condition**, on the deal's own header; **whether a due is held, by whom, and who must sign its release**; **what happens at the band's end and at the deal's end** (`after_party_end`, `at_deal_end`); **each due, where there are several**. All of them are in the body socket's parameters, "which no line shows" (header A7's words for K9; A3: "Never what the conditions are").

## 9. Stand-ins

**Money** (each cited by name only, from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` on `claude/dubpay-w4-stand-ins`, pull request 456, with what it waits for as that file gives it; never restated):

- `stand-in: price in Money's amount form` (S1): waits for: not named.
- `stand-in: payment cMIP named in the words` (S2): waits for: not named.
- `stand-in: price matched with payment` (S3): waits for: not named.
- `stand-in: settlement as a receipt or claim` (S4): waits for: not named.
- `stand-in: payment naming the Terms` (S5): waits for: the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and the purchase version goes.
- `stand-in: receiver named in the words` (S6): waits for: the receiver as a payee pointer's cMIP.
- `stand-in: payee of an agreement party` (S7): waits for: the receiver as a payee pointer's cMIP. **The payee of this cMIP rests on it.**
- `stand-in: refund route shown` (S8): waits for: not named.
- `stand-in: flow or vault by Money's rule 3` (S10): waits for: the two pots and their keys stay, what goes where becomes grammar for a cMIP. Every payment and payout this cMIP names goes where S10 says.
- `stand-in: no Control, receipts only` (S11): waits for: the Control socket.
- `stand-in: payment by rail` (S13, v38's): waits for: not named.
- `stand-in: words of sale` (S14, v38's): waits for: not named. A payment naming the deal is read under the deal's words, by this cMIP.
- `stand-in: waterfall split` (S15, v38's): waits for: not named. How the band's receiver shares what it receives is the band's own split, cited here and never written.

**A client conformance line** (PA-R11's SHOULD) rests on no stand-in.

**Not Money**, each in its own file under `stand-ins/`, labelled with the rule it waits for: `declaration-form.md` (Development, 5.8.6, §7); `spec-hash.md` (Development, 5.2.1); `kinds.md` (K7 cMIPs); `test-identities.md` (Identity); `verifier-inputs.md` (the cMIPs of K2, K4, K5, K9, and the MICS).

**Money stand-ins the file lacks** (findings for DubPay, not invented here; §13, F3, F5): **(a) a held sum** and who holds it; **(b) a payment due to an agreement that has ended**, which S7 does not reach; **(c) S7's "unknown"**, a word draft 26 does not have, read here as **unchecked**; **(d) the receiver read as the band's K1 output**, where S6 and S7 say "K1 parameters".

## 10. Vectors

`vectors/party-agreement-payouts.json`: **44 cases** (COUNTED), each a set of acts in draft 26's field names (§4), Money acts in Money draft 14's as S4 and S5 read them, the question asked, and the expected answer with its rule. Every rule PA-R1 to PA-R14 is named by at least one case; every answer word is given (valid 13, not valid 15, not shown 6, unchecked 9, fork 1), and both qualifiers (as shown, disputed). The four points of §5 are walked by the 18 cases marked `point`. **No bytes**: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 15, 14 and 21), and no case depends on a key. Test names only.

The checker: `tools/dubpay/wave-4/party-agreement-payouts/check.mjs`, Node, no dependency; its first lines say it is not a verifier of the core. `node tools/dubpay/wave-4/party-agreement-payouts/check.mjs` from the repository root: 44 cases, 44 match, 0 mismatch (COUNTED). Two expectations flipped by hand were both caught.

## 11. The seam with DubLaw: what the money half needs from the ending conditions

*Questions only; DubLaw's K4 cMIPs (W4-B, W4-C) are DubLaw's to write.*

1. **A condition a venue can accept.** PA-R4 accepts a party's ending condition by name. None of W4-B's three or W4-C's says "not ended while a party to an open agreement", the MOR lead's 01:21–01:29 reading. Will DubLaw write one, and can a K4 cMIP of the band read another agreement's ending (the deal's), when K4 accepts "the Terms that name it, and the acts that would end it" (§6)?
2. **The order of the deal's ending and its releases.** Under 5.5.3 a release made after the deal's ending counts for nothing (PA-R10). May a K4 cMIP of the deal require that every held sum be released, or owed back, before it answers valid, by reading a K7 release kind?
3. **"Not shown" from a K4.** DubLaw's default reading (W4-B's EK-R9) answers **not shown** where a signature is lacking. PA-R5 reads that as "not ended, as shown". Is that DubLaw's reading too?
4. **The band's signature.** PA-R7 counts the band's release by 5.1.2, given as an answer. Does DubLaw read one signing of a party agreement as W4-B's EK-06 does, every signer, the same act, for the release kind too?
5. **KN-29 as the venue's foresight.** PA-32 runs on `ending-k-of-n-named` naming the venue alone. Is that the shape DubLaw offers venues, or a template for it ("we offer")?

## 12. Suite steps

v38 names **no stand-in this cMIP fills**: none of its fourteen (Core components, "Stand-ins") pays a party that is an agreement or holds a sum. The two steps where a venue deals with a band as an agreement, run with this cMIP in the deal's `body`:

| Step | How it runs | Result |
| --- | --- | --- |
| 3.9al, the band changes its singer | the merchandiser exits; its deal stays with the old band, ended; "a payment under the merchandiser's deal the old band's": with `pay_receiver_as_named`, paid to the old band's receiver as named [PA-42] | **pass** for the money; **does not fit** in its "beneath" clause, which cites "draft 26's 5.5.6" ("ends only where every party it is bound to signs its ending"): draft 26 has no 5.5.6 now (the ledger, 01:14, "no rule stands above the ending condition") |
| 3.9am, a collective cut in three | the venue's deal names "we are"; the payee pointer's rail and the payment cMIP are in "we use", whose party is "we are"; no field of "we are" names "we use" [PA-43] | **fails to fit**: PA-R2 walks one level, into the band's own Terms, and "we are" names no receiver; "we use" names "we are", not the reverse, so no knot leads from the deal to the payee. The cut breaks the payee walk (§13, F7) |

## 13. Friction and breaking

*Each with its rule, and DubPay's lean, INFERRED.*

- **F1. "It can be done" holds for the ending, and for the money only by foresight.** His "I just want to be sure it can be done, the how does not interest the core." For the ending, yes: the venue reads the band's fixed condition and foresees the band's end in its own (02:40). For the money, three walls: an ended agreement signs nothing (5.1.2), so no release needing it can be given (PA-R8); an agreement has no payee pointer and no key (Money draft 14: "Only identities have payee pointers"; A's F8), so it is paid only through a member its words name (S7); and under the deal's default condition held money is held for ever (PA-R11). It can be done, but only by a cMIP the venue chose before signing, on stand-ins: the core holds none of it. *Lean*: enough for the core as he wants it; Money's redraft says who receives for an agreement (the ledger: "Money's payee pointer may name an agreement's root"), and who signs that pointer, an agreement having no key.
- **F2. No task of §6 asks about payment** (§3.1, **Task**; §6). K1 is nearest, with the misfits of §1; Money's task 6 is no socket of draft 26. **Where the core lacked something.** *Lean*: K1 for now; whether payment questions want a socket of their own is Money's redraft's, with draft 26's §6.
- **F3. A held sum has nowhere to stand in Money.** Money draft 14's obligation names its creditor as "an identity" (type 1, field 1), so the venue cannot sign an obligation to the band; "Services that convert or hold money are parties with their own offers, not specifications" (Part four). So a hold is a party (a holder named in the deal) or the payer keeping it. **Where the core lacked something** (finding (a) for DubPay). *Lean*: a holder is a party; Money's redraft says whether an obligation may name an agreement's root as creditor.
- **F4. Reading another agreement's receiver** (§4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads"; S6, S7). S7 reads the band's K1 parameters, which §4 forbids to any other cMIP. This cMIP reads the band's K1 output instead (K1's row, "parts for machines that other cMIPs … read"), but nothing says what part a K1 cMIP must give for another to read. **Where two Dubs would build differently.** *Lean*: S7 says "K1 output"; Money's redraft's payee pointer for an agreement makes it moot.
- **F5. A payment to an agreement that has ended** (5.5.3; S7). 5.5.3 speaks of acts "made within" the ended agreement; a payment fulfils the deal, not the band. Nothing says whether money owed to an ended party is still paid. This cMIP lets the deal say it in advance (PA-R8). **Where two Dubs would build differently** (finding (b) for DubPay). *Lean*: the deal's words decide, as here.
- **F6. A fork the grammar does not list** (§3.3, **Fork**, "or any other such pair (§5.12)"; 5.12.2, "These grammar rules see three"). Two releases to different sides, each fully signed: one builder answers **fork** (PA-R7), another picks the first shown, a third answers not valid. **Where two Dubs would build differently.** *Lean*: a cMIP may answer fork for a pair its own rules make compete, naming its rule; the core says so in §3.3.
- **F7. The collective cut breaks the payee walk** (v38 3.9am; S7's one level). "We use" names "we are"; nothing in "we are" names "we use". A venue paying "we are" cannot find the rail. **Breaking**, for the cut as v38 writes it. *Lean*: "we are"'s words name the receiver themselves, or name "we use" in `relies_on`; for DubLaw's templates.
- **F8. v38 cites a rule that is gone** (3.9al and 3.9am cite "draft 26's 5.5.6"). **Where the suite misleads**, for its next edition.
- **H1. The header names the band, not the person paid.** The deal's A1 shows `agreement` and the band's root; the receipt's M1 shows the band's receiver's `mid`; the deal's block has no M1 (S6: key 10 is not written), so the line is "not in the header". A person sees money go to a person the deal's header never named. **Where the header misleads.** *Lean*: an M1 line on Terms from the receiver Money's redraft gives, and, for an agreement, the receiver its words name.
- **H2. A valid payout from a hold is shown "not matching".** The holder's payout, net of the rail's fee, reaches the deal's text through `fulfils`, and its A6 is compared with the deal's price (the header's matching; S3's F6). **Where the header misleads.**
- **H3. No line shows the hold, the release, or what happens at either end** (§8). A person deciding whether to sign the deal cannot see that held money may stay held for ever (PA-R11). **Where the header misleads**, by silence. *Lean*: a statement line from a socket's parameters, as its cMIP's text declares them (DubLaw W4-B's question 7, W4-C's H1).
- **H4. The band's ending condition is on another act.** The venue's decision (PA-R4) rests on the band's A3, a line of the band's text, not the deal's. *Lean*: the deal's header names each party agreement's A3, by its `mact`.
