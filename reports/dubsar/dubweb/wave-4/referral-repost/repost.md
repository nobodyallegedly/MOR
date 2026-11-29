# DubWeb, wave 4, session C: the referral's repost half

*DubWeb, of the Dubsar Suite, 29 November 2026. Author: Nobody, allegedly. A study, not a decision: everything proposed here is DubWeb's, for Nobody, allegedly, to decide. Built on draft texts, not on a frozen core.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

His warning (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

His words on this wave (29 November): "Yes, header before Dubsar gets to work. It’s too powerful not to have it for ghe exploration"

His words on the referral (29 November, ledger, "The header's lines, one by one"): "The referral is definitely something Dubsar will need to investigate." And, at the end of the same exchange: "To be investigated building above the core"

**Corrected** by DubWeb's session G, 29 November 2026, after check F2: each change, with the text opened and the old and new words, is in `corrections.md`, beside this file. Nothing else was changed.

**How to read this.** Each claim is tagged by what it rests on:

- **[says]**: what a text says, with the text and the rule;
- **[infer]**: what DubWeb reads from it, which a reader should check;
- **[propose]**: what DubWeb proposes. Nothing here binds anyone.

Anything that rests on Money, Text, Envelopes, Development, Identity or the MICS is a **stand-in**, and is listed with the rule it waits for in `stand-ins.md`, beside this file. The draft spot cMIP is `cmip-repost-spot-draft.md`, beside this file. Money keeps no referral field, and the header has no referral line: both are settled, and this text does not reopen them.

**The ground, as read** (git show, no other branch checked out): draft 26 at `6b058a9a` on `claude/draft-26-outline-vbtvu7` (P14; `sha256sum draft-26.md` gives `58ad8a2f…`, the value the report gives for P14), with `encoding-3.md`, the companion and the report; the header, draft 1, at `96bd525e` on `claude/header-section-mics-draft-kvusge`; the suite v38 at `c894ab4c` on `claude/freeze-suite-v38-rewrite-n7xipv`; the handover, the lead's note of 28 November and the ledger on main at `aefafbd4`. For "today", the latest drafts in `spec/` on main: Envelopes 12, Text 11, Money 14, Identity 16, the MICS v37. The round's client code is cited as evidence of what was built, never as a rule.

---

## 1. In plain words

1. **A repost today is a reference.** Envelopes 12 says so: an act that names another in `refs`, "never a bake of its own: it pays nobody by itself". The same sentence (rule 20) goes on: "and a reposter earns through a role share where the owners' split plan offers one (Agreements)": an earning path, which rests on role shares draft 26 no longer holds (task 1, S-E1). Rule 20 names a repost's targets as "a bake or a post", never Terms: a repost of Terms is outside rule 20's words. The round's client wrote it as a public Text act whose `refs` name the post and its price tag. A Text act has no route to a text and carries no header lines, so the person who reposts sees no line that a client could compare, and is shown none.
2. **The buyer's yes can name the repost, but only by a knot.** Her assent (a Statement of kind `assent`) must have empty `content`. That leaves three places, all knots under 5.13.1 ("the layer below's `prev` and `refs`, and any other"): `relies_on` (Statement key 8), the Envelopes `refs` (inside field 8) and the Envelopes `acks` (inside field 7; task 2). The first two are not the same knot: **[says]** 5.13.2 reads a naming in `relies_on` as saying "that what it names still stands, and is relied on", where Envelopes rule 20 reads `refs` as "look at this" only. A verifier can check that she signed a naming of that act, that the act is the reposter's, and what it names. It cannot check that the repost is what brought her. Draft 26 has no field that says "this naming is the one that brought me".
3. **On the letter of its filling rules, draft 26 does not stop a repost from filling a spot with no signature from the reposter.** 5.10.2 and §3.2 **Fill** ask only that the spot's cMIP name a signer "on the strength of a proof", and the buyer's assent plus the repost can be that proof. But the text writes the opposite into its assumptions, in nine places and in no rule (question L1): 5.4.3 and 5.10.6 ("the assent its proof holds"), and 5.10.7, 5.6.1(b), §3.2 **Power**, §3.2 **Two classes**, §0, 5.10.3 and the K2 row (task 3). Whether the cMIP may read the repost at all, under 5.10.2's "those Terms and their acts", bears on every answer, not only on A (question L2).
4. **If it can (answer A):** the reposter becomes a party "from then on" (5.10.3) and has standing to contest (5.14.1). Nothing counts in her name by 5.10.3's second sentence ("What counts in their name is their own assent"), and she has agreed to nothing; 5.4.3 and 5.10.6 leave open through whose assent the Terms count toward her (L1). With the draft cMIP's defaults, a writer of Terms alone cannot make anyone a party: it takes the reposter's own repost naming these Terms (`targets = {terms}`, check 4) and a buyer's assent naming that repost (check 3). **[infer]** With `targets` including `envelope`, a repost of the bake made before the Terms existed could be named by a buyer under later Terms the reposter never saw: for that setting, anyone writing Terms over a bake can make its reposters parties, unasked.
5. **If it cannot (answer B):** the reposter signs an assent to the Terms, at their keepers (5.8.2), and does it again for every new Terms, since nothing is updated (5.5.1). That is a real cost for someone who only shared a link. **[infer]** That she "has to read the Terms" rests on Text 11, rule 6 (stand-in **S-T3**): draft 26 asks no reading, and the header gives her lines (her assent's C1 to C5 and `T`'s block), not the words. A middle way, B2, **[propose]**: she signs only once a buyer's assent has named her repost; draft 26 neither names nor forbids an assent that comes after a buyer's, and supports it only as far as it supports any proof a K5 cMIP reads.
6. **DubWeb's lean, for Nobody, allegedly:** B2. A repost names, an assent fills. The client keeps the cost low (one gesture, after a buyer's assent names her repost), and no one becomes a party to Terms they never accepted (§0; §3.2 **Two classes**: "the Terms they accepted"). The draft spot cMIP can be set to either answer by a parameter, so the test can run both. **Which part rests on what:** the lean for B over A rests on the texts (5.4.3, 5.10.6, 5.10.3, §3.2, §0; task 3), and on one judgment of DubWeb's that no text makes ("drown you in terms" turned around, section 3); the lean for B2 over B1 rests on cost and on the scenario's shape, which no text weighs, and on one textual point: B1's "shown before" is no order draft 26 shows (5.13.3), so as a check B1 reduces to B.

---

## 2. The four tasks

### Task 1. A repost today: which layer, which act, what it names, who signs, how a reader finds it

**Which layer.**

- **[says]** Envelopes 12, "Words used": "**Reference.** An act naming another act, or a web resource, without following or acknowledging it. … A repost is a reference."
- **[says]** Envelopes 12, rule 20: "An act names other acts, or web resources, in `refs`, meaning only "look at this". … A repost is a reference to a bake or a post, never a bake of its own: it pays nobody by itself, and a reposter earns through a role share where the owners' split plan offers one (Agreements)."
- **[says]** MICS v37, "Acknowledgements and references": "A repost is a reference: it pays nobody by itself."
- **[infer]** Rule 20's last clause rests on Agreements' role shares. Draft 26 no longer holds them: "Gone from the core to you: §5.11 whole (legs, sequences, reports), shares and how they move, collectives, succession, referrals, vows" (the handover, §1). So the clause points at a text that is gone. Envelopes is under rewrite, so this is stand-in **S-E1**.
- **[says]** The repost is the layer's, not Agreements'. Draft 26 defines two acts, Terms and Statement (§3.1), and no repost. A Statement is "any other act made within an agreement" (§3.1). A repost made outside any agreement is no Agreements act.

**Which act type.** Envelopes 12 defines `refs` on every act (Part three, inside field 8, `? 8 => [+ ref]`), but it fixes no act type for a repost.

- **[says]** Text 11, rule 14: a text act carries "optionally `refs` (the acts or web resources it responds to or mentions)".
- **[says]**, the round's client, as evidence and not as a rule: `clients/barebone/src/sealed.ts:374-391` writes a repost as a public Text act (`TEXT`, type 0) with the text "Reposted: a sealed post." and `refs` naming the publication and the price tag. Each ref is the two-item form `[act, signer]` (`referenceTo`).
- **[infer]** So today a repost is a **Text act, type 0, whose `refs` name what is reposted**. Text is under rewrite, so this is stand-in **S-T1**.

**What it names, and by which field.**

- **[says]** Envelopes 12, Part three: `ref = hash / [ act: hash, signer: hash ] / [ address: tstr, ? hash ]`. Rule 20, client conformance: "when the act referenced is public, the client that writes the reference MUST hold that act and MUST name its signer."
- **[infer]** Under Envelopes 12 a repost names "a bake or a post". Under draft 26, what is sold is Terms. A repost that is to bring a buyer to Terms should therefore name the **Terms act** (their root) in `refs`. It may also name the bake those Terms are for (`envelope`, A5) or the post that offers them. Envelopes 12 does not list Terms as a target of a repost: rule 20's "a bake or a post" predates draft 26. This is a gap, under stand-in **S-E1**.
- **[says]** Draft 26, 5.13.1, reads every fingerprint as a knot, "the layer below's `prev` and `refs`" included. A repost whose `refs` names the Terms is therefore **shown after** them (5.13.3): the repost came after the Terms.

**Who signs.**

- **[says]** Envelopes 12, "The act": the outside's field 0 is the `signer`, "One signer per act" (MICS). The repost is signed by the reposter alone. The reposter is not one of the Terms' parties, and nothing she signs here is within the agreement.

**How a reader finds it from the work it reposts.**

- **[says]** Envelopes 12, rule 20, *Why*: "The way back, from a post to the replies that name it, which relays do not sort by, is left to the relays' market and the relay transport."
- **[says]** Draft 26, 5.13.3: "Shown after … proves that B came after A, and nothing more: … never that an act does not exist."
- **[infer]** Nothing in the core leads from the Terms (or the work) to its reposts. Only the forward path exists, repost → Terms. A buyer who arrives *through* the repost holds it. A seller, a verifier or the reposter herself who wants to list every repost of an offer depends on relays that index `refs`, a relay service, and every such list is "as far as I can see" (the lead's note, "Answers of absence"). The proof (task 2) does not need the way back, because the buyer's own act names the repost.
- **[says]**, the round's client: `clients/dub/src/money.ts:846-874` lodges the repost *with* the post and price tag it names at the reposter's relays, "so a reader of those relays alone finds it".

**The header for the repost itself.**

- **[says]** The header, draft 1, "Which acts": "Acts of Identity and of Text find no text, and carry no header lines."
- **[infer]** A repost written as a Text act carries **no header line at all**: no `signer`, no `chain`, nothing a client compares. Any line about it appears only on an act that names it (the buyer's assent, C5).

### Task 2. The proof: the buyer's assent naming the repost that brought her

**Which field.**

- **[says]** Draft 26, §4.3: "An assent's `content` is empty: its `terms` field is what it agrees to." Encoding 3, E20: `content` "is left out for an assent …; written there, the act is rejected."
- **[says]** Draft 26, §4.3, `relies_on`: "fingerprints of every act, of this agreement or another, that this act relied on and names in no other field". 5.13.2: "A naming in `relies_on` says that what it names still stands, and is relied on." Encoding 3: Statement key 8, `? 8 => [+ any]`.
- **[says]** The ledger, "The header's lines, one by one", the referral: the MOR lead's reading there (the lead's words, not his) was that the buyer's yes names the referrer's act by a knot, in `relies_on`, with no field of its own; his answer to the whole was "To be investigated building above the core".
- **[infer]** Under draft 26 as written, a buyer's assent can name the repost in exactly two places, and both are knots (5.13.1):
  - (a) **`relies_on`** (Statement key 8): an Agreements field, read by 5.13.2 as "relied on", and shown by the header as C5, `relied on`;
  - (b) **the Envelopes `refs`** (inside field 8) of the assent's own act: "look at this" (Envelopes rule 20). No header line shows it (C5 lists `refs` as never an entry: "A field of the signer's own line (`prev`, `previous`) and a reference (`refs`) are never entries of C5").

  DubWeb **[propose]**: the spot cMIP reads (a), `relies_on`, by default, because (a) is the only one of the two the buyer sees in her header (task 4). A parameter lets it read (b) as well.
- **[infer]**, a third place: the assent's Envelopes `acks` (inside field 7). It is allowed, since "Only act types the Identity, Money and Agreements MIRs define may carry one" (Envelopes rule 18), and an assent is an Agreements act. An ack is the only naming that Identity 16, rule 34, reads as keeping an act "another identity acknowledged" from being made void by its signer's key change. A repost named only in `relies_on` could be disowned by the reposter's rotation, and the proof would then point at a void act. Identity is not ready, so this is stand-in **S-I1**.
- **[says]** Money 14's claim field 6, `referral = [ identity, evidence ]` ("the referrer, and the act (a repost, a page) the payer followed"), is what the round's client used (`clients/dub/src/money.ts:760`). It goes in the Money redraft (the handover, §5: "the referral field and the purchase version go"). It is not used here.

**What a verifier can check from bytes alone.** Given the buyer's assent `Y`, a repost `R` named in `Y`'s `relies_on`, and the Terms `T` that `Y`'s `terms` names:

| # | Check | From | Answer it can give |
|---|---|---|---|
| 1 | `Y` is signed by the buyer | the core: signature, signer | the core's |
| 2 | `Y` is an assent to `T` | `Y`'s `kind` (0) and `terms` | shown |
| 3 | `Y` names `R` | `Y`'s `relies_on` | shown: a knot (5.13.1) |
| 4 | `R` is signed by the reposter `P` | `R`'s outside field 0 | the core's; **unchecked** where `R` is not held |
| 5 | `R` names `T` (or the bake `T` is for) | `R`'s `refs` | shown where held; **unchecked** where `R` is not held (5.13.3, "A missing act") |
| 6 | `R` is shown after `T`; `Y` is shown after `R` | knots (5.13.3) | shown, from naming alone |
| 7 | `Y` is at the stated where | `T`'s `keeper`, K9 (5.8.2) | valid / not valid / unchecked |
| 8 | whether `R` is a "repost" | `R`'s spec and type, and what its `refs` name | only as the spot cMIP's parameters define a repost |

**What no verifier can check.** That the repost is what brought her. That she saw it at all. That she and the reposter are not one person under two identities. That she did not pick a friend's repost to send the cut to the friend. That she would not have bought anyway. **[infer]** Each of these is a cMIP's answer or nobody's. The proof shows what she *said*, by signing, and nothing about the world: "it records who said so" (draft 26, §1).

**Where draft 26 has no field for it.** **[says]** Draft 26 has no field in a Statement that marks one naming as "the act that brought me". **[infer]** Three consequences:

- `relies_on` is a set, and "Order carries no meaning in them" (encoding 3, "Sets are sorted"). An assent that relies on two acts, say the repost and a review, does not say which one brought her. The spot cMIP must tell them apart by reading what each named act *is* (its spec, its type, its `refs`).
- An assent that names two reposts names two referrers. Whether one, both or neither is owed is the cMIP's call, and DubPay's (question P3).
- **[says]** A Statement has no field that says which role it fills (§4.3 gives `terms`, `kind`, `content`, `for`, `under`, `previous`, `relies_on`, `settlement`, `resolves`, `continues`). 5.10.2: the spot is "the one named by those Terms and the role's position among their parties that the question gives". **[infer]** It is the *question* asked of the K5 cMIP that picks the spot, not the act. One assent can be read by two spots' cMIPs (the buyer's and the referrer's) and answered valid by both (question L3).

### Task 3. Can a repost fill a referrer's spot (K5) without the referrer signing the Terms?

**What draft 26 says, before either answer.**

- **[says]** §3.2, **Fill**: "a spot is filled when the cMIP its role names (task K5) says that a signer is linked to it by a proof: the acts that cMIP reads to name them."
- **[says]** 5.10.2: "A spot is filled, by a signer, when its K5 cMIP, applied to the acts held, names that signer on the strength of a **proof** …. That cMIP is given those Terms and their acts, and nothing a later agreement made."
- **[says]** 5.4.3: "the assent of an unknown party's filling (§3.2), which the proof of that filling holds (5.10.2), counts in that signer's name, and the Terms it names count in the known parties' names toward that signer".
- **[says]** 5.10.3: "Each signer who fills a spot is a party in it from then on. What counts in their name is their own assent (§5.6)."
- **[says]** 5.10.6: "those Terms count in the holder's name, by the assent its proof holds (5.4.3), and count in the known parties' names toward the holder".
- **[infer]** **The gap.** 5.10.2 and §3.2 ask for a proof, not an assent: nothing in them requires that the proof holds an act its holder signed. 5.4.3 and 5.10.6 are written as if it always does ("the assent its proof holds"). A filling whose proof is the buyer's assent and the repost, with no assent of the reposter's, satisfies 5.10.2.
- **[says]** Seven more places presuppose that an assent fills (added after check F2):
  - §0: "Agreements protects those who take part through a spot: each is bound by the Terms they accepted";
  - §3.2 **Two classes**: "what counts in an unknown party's name is the Terms they accepted";
  - §3.2 **Power**, 5.6.1(b) and 5.10.7, the same words three times: "an assent that fills an unknown party's spot gives no power";
  - 5.10.3: "What counts in their name is their own assent (§5.6)";
  - §6, K2, "Where the output is used": "for who fills a role, K5's input (§5.10)": the completion cMIP's output, which assents are present, is handed to K5.
- **[infer]** None of these is a MUST on the proof. Together they read as a text written for assents that fill, which never closed the door 5.10.2 leaves open: it writes the opposite into its assumptions, and into no rule.
- **[infer]** **What is open is narrower than what a filling has.** **[says]** 5.10.7: an unknown party's filling "has exactly what the Terms its proof names give, as their K1 cMIP reads them (task K1), with every condition they put on it." So what a filling *has* is not open. What is open is in whose name those Terms *count*, and through whose assent they "count in the known parties' names toward" her (5.4.3, 5.10.6), when the proof holds no assent of hers. This is question L1 for the MOR lead.

**The two classes, the principle, and "a filling gives no power".**

- **[says]** §3.2, **Two classes**: "what counts in an unknown party's name is the Terms they accepted, and no later act reaches them."
- **[says]** The ledger, "Whose place counts; protect the unknown party, as a principle": "*Arrived at (to check):* "Protect the unknown party" is a principle of MOR."
- **[says]** The ledger, 28 November, 08:58: "The known parties are protected by their signatures, or the signature scheme they agreed to."
- **[says]** §3.2, **Power**, and 5.10.7: "An assent that fills an unknown party's spot gives no power: a power the Terms carry is given by their known parties and counts only in their names." The ledger, "A filling gives no power", his correction (18:46): "“that fills an unknown party spot”".

**Where the referrer's spot must sit.** **[infer]** 5.10.2 gives the K5 cMIP "those Terms and their acts, and nothing a later agreement made". If the referral were a Terms act of its own (the seller and a referrer spot), separate from the sale's Terms, then a buyer's assent to a *later* sale agreement would be "a later agreement['s]" act, and the referral spot's cMIP could not read it. So the referrer's spot must sit **in the sale's own Terms**, beside the buyer's spot, so that the buyer's assent is one of "their acts". DubWeb builds both answers on that shape: one Terms act `T` with `parties` = the seller (signer, author), the buyer (spot `b`), the referrer (spot `r`). The other reading of 5.10.2, where "the acts held" (§6) reach further, is question L2.

**[says]**, the other half of L2 (added after check F2): §3.1 **Agreement**: "one Terms act, and every Statement made within it: every Statement whose `terms` names it. Those are the agreement's acts, and no others are". **[infer]** The repost `R` is no Statement, so by 5.10.2's "those Terms and their acts" it is not among what the cMIP is given; by §6's "the acts held" it is. Every mode of the draft cMIP reads `R`, so this bears on A, B1 and B2 alike.

#### Answer A: it can. The repost fills the spot, and the referrer signs nothing

**What the spot's cMIP must answer** (the K5 question, §6: "Who fills this spot, by which proof, and on whose word; and does it still take new identities?"):

1. **Who fills it:** the signer of `R` (its outside, field 0), and no one else.
2. **By which proof:** `{Y, R}`. `Y` is an assent to `T` that the buyer's spot `b` answers **valid** (that cMIP's answer, named). `R` is an act `Y` names in `relies_on`, of a kind the parameters accept as a repost, whose `refs` names `T` (or `T`'s `envelope`).
3. **On whose word:** the buyer's. Her signature on `Y` is the only signature in the proof that bears on the link. **[infer]** K5's trust column, "whoever the cMIP names as confirming", is the buyer here.
4. **Which Terms the proof names:** `T`, by `Y`'s `terms` and `R`'s `refs`. If they differ, **not valid** (proposal).
5. **One filling or many:** one filling per pair `(R, Y)`. A referrer with ten buyers holds ten fillings, each under `T`.
6. **Whether it still takes new identities:** by the parameters (a count, or a date on the Terms' clock, which must then be stated: 5.8.6).
7. **What it refuses:** `R`'s signer equal to `Y`'s signer (self-referral by the same identity; two identities of one person cannot be seen); `R` not shown after `T`, if the parameters ask for it; an `R` the buyer's spot did not answer valid for.

**What standing the referrer then has under 5.14.1.**

- **[says]** 5.14.1: "A contest counts only where the one in whose name it is made … is a known party of the agreement (§3.2), or holds a filling of one of its spots that the spot's cMIP answers **valid** (K5, its proof named, §5.10)".
- **[infer]** Under A she holds a filling the cMIP answers valid. Her contest counts as an act of the agreement, though what it does is a cMIP's (the report's line 14). She gained standing without ever signing anything within the agreement. Her first act there would be the contest itself (`previous` empty, 5.7.1).
- **[says]** 5.10.3: she is "a party in it from then on". **[infer]** Clients will show her among the parties of `T` (A1 names the spot, and the client shows its fillings beside it), on Terms she may never have opened.
- **[says]** She has no say in the ending (§3.2, **Unknown party**; 5.5.2(e): "never a party named by role, and never one whose only place is a filling"). No ending reaches her filling (5.10.6). **[infer]** While her filling "still applies" (K1), the agreement is not dissolved (5.5.3). A referrer who never signed can therefore keep the seller's agreement from dissolving until what her filling gives has run out (question P5, for DubPay).

**What the referrer has not agreed to.**

- **[says]** 5.10.3: "What counts in their name is their own assent (§5.6)". She made none, so **nothing in `T` counts in her name**. She is bound by none of the words: no duty to disclose, no judge, no clawback, nothing that `T`'s words ask of a referrer.
- **[infer]** The other side of it: the protection §3.2 gives, "the Terms they accepted", has nothing to hold on to. She accepted none. Whether the seller's promise to her counts "in the known parties' names toward" her depends on 5.4.3's "assent its proof holds", which here is the *buyer's*. Read strictly, the buyer's assent is the one "the proof of that filling holds". Read so, the seller is bound toward the referrer through the buyer's yes. That is L1 again.
- **[says]** A filling gives no power (5.10.7). **[infer]** Under A this holds trivially: she signed nothing, so she gave no power, and no power of `T` is used for her. No one can act for her. She cannot be made to assent to anything by a power in `T`.
- **[infer]** What she gains unasked: being a party, being shown as one, standing to contest, and her repost's id published inside a buyer's signed assent (the link between her and the buyer is public wherever `Y` is). What she can do about it: nothing in the core. She cannot refuse a filling. A counter signature cancels "an earlier assent", and she made none (5.4.5).

#### Answer B: it cannot. The referrer must sign

**What the referrer must sign.**

- **[infer]** An assent `A_r`: a Statement, kind `assent`, `terms` = `T`, `previous` = her previous act in `T` or none, made at `T`'s keepers (5.8.2: an act "that is not there is no act of the agreement"). The spot's cMIP reads the proof `{A_r, R, Y}` and names her where all three hold and `A_r` is hers. Then 5.4.3 and 5.10.6 read as written: "the assent its proof holds" is hers.
- **[propose] B1, assent first:** `A_r` is made with the repost, before any buyer. It is one gesture in the client: the software prepares the repost and the assent together. **[says]** 5.13.3: "It proves that B came after A, and nothing more: never that an act came before one that does not name it". **[infer]** (after check F2): "before any buyer" is the client's order of making, not an order draft 26 shows. As a check, B1 reduces to B: "the referrer's assent is held"; the one thing bytes add is that an `A_r` that names `Y` (directly or through acts that name it) is shown after `Y`, which an assent made long after the sale and naming nothing also escapes.
- **[propose] B2, assent after:** `A_r` is made only once a buyer's `Y` names `R`. `A_r` may name `Y` in `relies_on` and is then shown after it. The spot is filled from `A_r` on. Until then `R` and `Y` stand as evidence and fill nothing. The cMIP's parameters say how long she has to assent (a count of days on `T`'s clock, or no limit).

**What it costs a person who only shared a link.**

- **[says]** Text 11, rule 6: a client "MUST be able to show all of its text as plain text, character for character, and SHOULD show it that way by default for agreements, terms and grants", and before signing terms "MUST show every bidirectional control visibly". **[infer]** Signing `A_r` means opening `T`'s words, which a repost never asked of her.
- **[says]** 5.8.2: her assent counts only "at the where" `T` states. **[infer]** Her client has to reach `T`'s keepers, which may not be her relays.
- **[says]** 5.5.1, "No versions": a new price is new Terms. **[infer]** A reposter whose offer changes price must assent again, to the new Terms. A repost of the old Terms then fills nothing in the new one. (Under A the same holds for the repost itself, which names the old `T`.)
- **[infer]** She becomes bound: "what counts in an unknown party's name is the Terms they accepted" (§3.2). Whatever `T`'s words ask of a referrer now binds her, for as long as they say.
- **[infer]** Under B1 she signs for every offer she shares, mostly for nothing. Under B2 she signs only where a buyer has named her: one act per sale or one per Terms (the cMIP's choice), after the fact, at the moment there is something to gain.
- **[infer]** What B gives back: she is a party only by her own act ("The known parties are protected by their signatures": the unknown party by "the Terms they accepted", which now exist), and a counter signature can cancel her assent before completion, where 5.4.5 allows it.

---

## 3. The two answers side by side

| | **A: the repost fills the spot** | **B1: assent with the repost** | **B2: assent after the buyer names her** |
|---|---|---|---|
| Proof (5.10.2) | `{Y, R}` | `{A_r, R, Y}` | `{A_r, R, Y}`, `A_r` shown after `Y` or not |
| Acts the referrer signs | `R` only (a Text act, no header) | `R` and `A_r` | `R`; later `A_r` |
| Whose word links her | the buyer's | hers and the buyer's | hers and the buyer's |
| "The assent its proof holds" (5.4.3, 5.10.6) | none of hers: L1 | hers | hers |
| Is she a party (5.10.3) | yes, unasked | yes, by her act | yes, from `A_r` |
| Standing to contest (5.14.1) | yes | yes | from `A_r` |
| Bound by `T`'s words | no | yes | yes, from `A_r` |
| Gives any power (5.10.7) | no | no | no |
| Reaches by any ending (5.10.6) | no | no | no |
| Blocks dissolution while it applies (5.5.3) | yes | yes | yes, once filled |
| Can be made a party against her will | yes | no | no |
| Cost to someone who only shared a link | none | read `T`, sign, reach the keepers, for every repost | the same, only where a buyer named her |
| His scenario ("I hit repost … That was enough to get the share") | met as he put it | met with one extra act per repost | met with one extra act per sale |
| Header lines the referrer sees before she is a party | none | her assent's C1 to C5, and `T`'s block | the same, at `A_r` |

**[infer]** A matches his words most closely, and it is also the only answer in which someone becomes a party of Terms without having accepted them (the texts' word: §0 and §3.2 say "accepted"; whether she saw them is a client's fact). DubWeb's judgment, which no text makes: that is the old shape of "drown you in terms" turned around, onto the referrer. **[infer]**, the other side (check F2): under A she is bound by nothing and loses nothing (5.10.3, 5.10.7), and the reposter did sign an act pointing at these Terms, her `R`, which is not an act of the agreement (§3.1) but is not nothing of hers.

---

## 4. Task 4. The reader's side, line by line

The header, draft 1, has 22 lines: C1 to C5, V1 to V5, M1, M2, A1 to A7, and the D group (D1, D3, D4) for each cMIP an act uses. Counted from its tables: applied, not checked. Below, for each answer, each line the acts carry, what it shows, and where it is silent. **[says]**, header, "Blocks": "Every act made after the text and not prepared with it has no block of its own …: its lines but C1 to C5 are compared with the block of the act through which it reaches the text, and its common lines are shown, not compared." The buyer's `Y` and the referrer's `A_r` are such acts. They reach `T`'s words through `terms` (the routes table: "Statement | through `terms`").

**The Terms `T`, as both the buyer and the referrer read them** (`T` is prepared with its text, so it has a block):

| Line | What it shows | Silent on |
|---|---|---|
| C1 `act` | `T`'s act id | |
| C2 `signer` | the seller's `mid` | |
| C3 `kind` | `Agreements, Terms` | |
| C4 `text` | `directly, by body` | |
| C5 `chain` | `relies_on`, `closing_pointer`, `envelope_at`, where present | any repost: none is named by `T` |
| V1 to V5 | not carried by Terms | |
| M1 `receiver` | for Terms, "the field the Money rewrite gives" (stand-in **S-M2**) | the referrer as a receiver: a spot has no `mid` when `T` is written |
| M2 `refund route` | where the payment pipeline names one | what happens to the referrer's cut on a refund |
| A1 `parties` | `party 0 signer <seller>`; `party 1 spot under <buyer cMIP>`; `party 2 spot under <cmip-repost-spot>` | that party 2 is "a referrer", what it earns, which reposts count, whether she must sign: all in the cMIP's parameters, "which no line shows" |
| A3 `ending` | `conditions exist under <cmip>` or `empty` | that no ending reaches the fillings (that is the grammar's, not a line) |
| A4 `clock` | where `T` states one (needed if the spot closes by a date: 5.8.6) | |
| A5 `envelope` | the bake, where `T` is for one | |
| A6 `amount` | the price, in Money's terms | **the cut**: no field holds it; it is in the words, and DubPay's |
| A7 `keepers` | each keeper; at how many | that the referrer must reach them (under B) |
| D1, D3, D4 for each cMIP | `mspec in parties`; `tasks: Agreements K5`; `fee` | what the K5 cMIP accepts as a repost; whether it asks for the referrer's assent |

**Answer A, the buyer's assent `Y`** (no block; C1 to C5 shown, not compared):

| Line | What it shows |
|---|---|
| C1 `act` | `Y`'s id |
| C2 `signer` | her `mid` |
| C3 `kind` | `Agreements, Statement, assent` |
| C4 `text` | `through` `T` `by terms` |
| C5 `chain` | `terms` `T`'s `mact`; `relied on` `R`'s `mact` |

- **Where the header is silent.** C5 shows `relied on` and an act id. It says nothing that tells her this naming **fills party 2 for the act's signer**, nor whose act it is, nor that it routes part of what she pays (if `T`'s words say so). The header lists no line for "a referral" ("No line … a referral"), and that is settled.
- **Where she lacks a line** **[infer]**: to decide, she needs "naming this act makes its signer a party of `T`, party 2". It is not a field of `Y`, so by the header's own test ("A line with no byte behind it has no place in the template") it cannot be a line. **[propose]** The client shows it *beside* C5, as the client's reading of the K5 cMIP's output, labelled as the cMIP's ("under `<cmip-repost-spot>`: this fills party 2 for `<mid>`"), as A2's note does for a verifier's answer ("shown by the client beside the line and never written in a header"). Without the cMIP, the client shows **unchecked**.
- **If she names the repost in `refs` (b) instead:** no line at all (C5 never takes `refs`). **[propose]** This is why the draft cMIP reads `relies_on` by default.

**Answer A, the referrer:**

| Act | Lines |
|---|---|
| `R` (Text act) | **none**: "Acts of Identity and of Text find no text, and carry no header lines." |
| any act of hers within `T` | none: she has made none |

- **Where the header is silent:** everywhere. She has no act to compare, and no moment of decision. **[infer]** That is answer A's real cost, and the header cannot pay it: a person becomes a party with no line ever shown to her. **[propose]** A client that writes a repost of Terms shows her `T`'s A1 line and the K5 cMIP's D group *before* she reposts, as a client's own screen, not as a header. It also carries the big warning (seams, section 3), because `T` is an agreement.

**Answer B, the referrer's assent `A_r`** (no block; C1 to C5 shown, not compared):

| Line | What it shows |
|---|---|
| C1 `act` | `A_r`'s id |
| C2 `signer` | her `mid` |
| C3 `kind` | `Agreements, Statement, assent` |
| C4 `text` | `through` `T` `by terms` |
| C5 `chain` | `terms` `T`; under B2, `relied on` `Y` (and `R`, if the cMIP asks for it) |

- Before she signs, she reads `T`'s block (above): A1 shows the spot she will fill; D1/D3 show its cMIP; A3, A7 and A6 show the ending, the keepers and the price.
- **Where the header is silent:** **which party she fills.** `A_r` names `T`, not a position. If `T` has two spots, nothing in `A_r`'s lines says "party 2" rather than "party 1, a buyer" (task 2; question L3). Also silent: **her cut** (no field) and **what `T`'s words ask of a referrer** (the words, under C4's pointer, not a line).
- **Where she lacks a line** **[infer]**: "you fill party 2". No field, so no line. **[propose]** The client shows it beside C1, from the K5 cMIP's answer, as under A.

**Answer B, the buyer:** as under A. Her C5 `relied on` `R` is the same line. Beside it, the client can say whether `R`'s signer *has* filled party 2 (B1), or *may* (B2: "the reposter has not signed; she is not a party until she does").

**What a seller sees.** **[infer]** Under both answers, the seller learns of a filling only by holding `Y` (and `A_r`). There is no way back from `T` to its reposts (task 1), and the header shows the seller nothing new.

---

## 5. Questions

### For DubPay (the payment half, sent on MOR)

- **P1.** Is a referrer's filling owed only where the buyer's purchase is settled? If so, does the spot's proof carry the settlement (the buyer's `Y` names it in `settlement`, 5.9.1), or does DubPay's half read it apart from K5?
- **P2.** Who pays the cut, and from which pipeline: the seller's receiver, a split the Terms name, or a payment the seller signs to the referrer? Money is not ready (stand-in **S-M1**).
- **P3.** An assent that names two reposts: one cut, split, the first by some rule, or none? `relies_on` has no order (encoding 3).
- **P4.** A refund: does the cut come back, and how is the referrer's filling then read? It still "applies" by its words (K1).
- **P5.** When is what a referrer's filling gives done, so that it no longer "still applies" (5.5.3) and no longer blocks the seller's agreement from dissolving: at payment of the cut, or at a date on `T`'s clock?
- **P6.** Under B2, may a referrer who assents late still be paid for a purchase made before her assent? Is the purchase or the assent the moment the cut is owed?
- **P7.** Under A, the referrer is bound by nothing: can she be paid at all without a receiver she named? Is her identity enough as a payee (Money's payee pointer)?

### For the MOR lead, one batch, each with DubWeb's lean (INFERRED)

- **L1. A filling whose proof holds no assent of its holder.** 5.10.2 and §3.2 **Fill** ask only for a proof. 5.4.3 and 5.10.6 read "the assent its proof holds", and seven more places presuppose that an assent fills: 5.10.7, 5.6.1(b) and §3.2 **Power** ("an assent that fills an unknown party's spot gives no power"), §3.2 **Two classes** and §0 ("the Terms they accepted"), 5.10.3 ("What counts in their name is their own assent") and the K2 row ("for who fills a role, K5's input"). None of them is a MUST on the proof. Does a filling with no assent of its holder exist? If it does, what a filling *has* is already said (5.10.7: "exactly what the Terms its proof names give"); what is open is whether the Terms *count* in her name, and toward her in the known parties' names, and through whose assent. *Lean:* 5.4.3 and 5.10.6 should say "its holder's assent", so that a filling with none fills nothing (answer B), which the nine places already assume. If he rules for A, the text needs a sentence on in whose name, and through whose assent, such a filling's Terms count. (Restated after check F2.)
- **L2. "Those Terms and their acts, and nothing a later agreement made" (5.10.2).** Can a K5 cMIP read a Text act (the repost), which belongs to no agreement, and acts of another, later agreement? Two halves: 5.10.2's "their acts" are, by §3.1 **Agreement**, the Terms and "every Statement whose `terms` names it ... and no others are", so a repost is not among them; and §6 gives every cMIP "the acts held", so it is. *Lean:* acts that belong to no agreement are read, as acts held, and acts of a later agreement are not. So the referrer's spot sits in the sale's own Terms. Say so in 5.10.2. (Both halves added after check F2.)
- **L3. Which spot an assent fills.** A Statement has no field naming a role. One assent can be answered valid by two spots' cMIPs (a buyer and a referrer). *Lean:* no core field. Each spot's cMIP refuses an assent another spot of the same Terms has claimed, by its parameters. Ask the Development review whether K5 needs to see the other spots' answers.
- **L4. `relies_on` or `refs` for the buyer's naming.** Both are knots (5.13.1). Only `relies_on` is a header line (C5). *Lean:* `relies_on`, as his exchange read it. A K5 cMIP may read `refs` by its parameters.
- **L5. Envelopes rule 20's last clause** ("a reposter earns through a role share … (Agreements)") rests on a text draft 26 removed. *Lean:* for the Envelopes rewrite: "a repost pays nobody by itself; what a reposter earns is the Terms' and their cMIPs'". Rule 20's "a reference to a bake or a post" also lacks Terms.
- **L6. A Text act repost carries no header.** Does a repost of Terms need a route to a text, as every act of the four layers does? *Lean:* no. The repost stays a Text act, and its lines appear on the acts that name it (C5). The client's pre-repost screen (task 4) is a client's duty, not a header line.
- **L7. The repost's key change.** A repost named only in `relies_on` is not "acknowledged" under Identity 16, rule 34. Should a K5 cMIP ask the buyer's assent to `acks` it? *Lean:* yes, by parameter, until Identity's rewrite says how relying keeps an act.

### For Nobody, allegedly, one at a time, each with DubWeb's lean

1. **Can a repost make someone a party to Terms she never signed?** Your scenario, "Offer on my feed, I hit repost … That was enough to get the share", reads as yes. Draft 26's principle ("bound by the Terms they accepted") reads as no. *DubWeb's lean:* no. The repost names; her own assent fills, and may come after a buyer names her (B2). The client makes it one tap at the moment there is a share to claim.
2. *(after 1)* **Under B2, should the referrer's assent be per sale or per Terms?** *DubWeb's lean:* per Terms. One assent covers every buyer who names her repost of those Terms, and a new price is new Terms anyway.
3. *(after 2)* **Should a client warn a reposter that she is sharing an agreement, before she reposts?** *DubWeb's lean:* yes. It shows the big warning and `T`'s A1 line on the repost screen, because "If agreements it’s always a cMIP".

---

*Counts in this text (22 header lines, used is not checked; 14 stand-ins in the suite v38, none of them a spot cMIP for K5, used is not checked; 10 Statement fields in §4.3, used is not checked; 9 places in draft 26 that presuppose an assent fills, the report's 2 and the 7 added after check F2, used is not checked) were counted from the texts named. A count says a text was applied, never that it works.*
