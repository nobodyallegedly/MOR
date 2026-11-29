# Stand-ins: what the repost half rests on that is not ready

*DubWeb, of the Dubsar Suite, 29 November 2026; corrected by session G after check F2 (`corrections.md`). Author: Nobody, allegedly. Every item below rests on a layer the handover lists as not ready (§5: "Money …, Development …, the MICS, Identity, Text and Envelopes rewrites. Where your work needs them, use a stand-in and say so."). Each is labelled with the rule it waits for. None is folded into `repost.md` or `cmip-repost-spot-draft.md`: those name the stand-in by its label, and this file holds it.*

> This version of agreements is not to be used bare. Big warning needs to be placed on it. "If agreements it’s always a cMIP"

## Money (redraft next)

- **S-M1. The cut, its payment and its settlement.** *Stand-in:* the referrer's cut is paid by a payment that names `T` (draft 26, 5.13.2: "A payment (Money, §2) names the Terms of the agreement it read"), and proven by a settlement a Statement may name (5.9.1). Who pays it, from which pipeline, when, and whether it comes back on a refund are DubPay's half. *Waits for:* Money's redraft, its payment act and its sockets ("routing to a cMIP", the handover, §5), and DubPay's stand-in file.
- **S-M2. The receiver line for Terms.** *Stand-in:* the header's M1 for Terms reads "the field the Money rewrite gives (today Agreements' Terms key 10, `receiver`, which no rule of draft 26 reads)". A referrer's spot has no `mid` when `T` is written, so M1 cannot name her. *Waits for:* Money's redraft (the receiver), and encoding 3's open item 19 (key 10).
- **S-M4. A money parameter for the spot, moved out of the socket** (after check F2). *Stand-in:* the first text of the draft cMIP reserved its parameter key 11, `money`, "for DubPay's half", and said "This cMIP does not read it". Draft 26, §4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads"; 5.10.1: "those parameters, which only that cMIP reads". A parameter the spot's cMIP does not read is read by no one, or DubPay's half would read another cMIP's parameters, against §4. So whatever DubPay's half needs to point at (a split, a pipeline, a cMIP of its own) is not in the repost spot's socket: it is DubPay's, here, until Money's redraft says where the Terms point to Money's sockets (5.9.2: "For how it is settled, it points to Money's sockets"). Key 11 is retired in the draft cMIP. *Waits for:* Money's redraft and DubPay's stand-in file.
- **S-M3. Money 14's claim field 6, `referral`.** *Not used.* It goes ("the referral field and the purchase version go", the handover, §5), and Money keeps no referral field (settled). The round's client used it (`clients/dub/src/money.ts:760`). It is cited only as what was built. *Waits for:* nothing. It is listed so that no one reads it as a route.

## Text (rewrite pending)

- **S-T1. A repost is a Text act.** *Stand-in:* a repost is a Text act (`TEXT`, type 0; Text 11, rule 14) whose `refs` name what is reposted, as the round's client wrote it (`clients/barebone/src/sealed.ts:374-391`). The draft cMIP's `repost_types` defaults to `{[TEXT, 0]}`. *Waits for:* Text's rewrite: whether a text act still carries `refs` (rule 14: "optionally `refs` (the acts or web resources it responds to or mentions)"), and whether a repost becomes an act type of its own.
- **S-T2. A Text act carries no header lines.** *Stand-in:* as the header, draft 1, "Which acts", says: "Acts of Identity and of Text find no text, and carry no header lines." A repost therefore shows nothing of its own. *Waits for:* Text's rewrite and the MICS's header section (question L6).
- **S-T3. Plain text before signing terms.** *Stand-in:* the cost of answer B (the referrer reads `T`'s words) rests on Text 11, rule 6 ("SHOULD show it that way by default for agreements, terms and grants"). *Waits for:* Text's rewrite.

## Envelopes (rewrite pending)

- **S-E1. What a repost is, and what it names.** *Stand-in:* Envelopes 12, rule 20: "A repost is a reference to a bake or a post, never a bake of its own: it pays nobody by itself". Its last clause, "a reposter earns through a role share where the owners' split plan offers one (Agreements)", rests on role shares, which draft 26 no longer holds. The stand-in drops that clause and adds Terms as a thing a repost names. *Waits for:* Envelopes' rewrite of rule 20 (question L5).
- **S-E2. `refs` and the reference form.** *Stand-in:* `ref = hash / [ act, signer ] / [ address, ? hash ]` (Envelopes 12, Part three), and the client conformance that a reference to a public act names its signer (rule 20). The draft cMIP reads `refs` entries of both act forms. *Waits for:* Envelopes' rewrite of Part three.
- **S-E3. `acks` on an Agreements act.** *Stand-in:* an assent may carry `acks` (Envelopes 12, rule 18: only act types "defined by the Identity, Money or Agreements MIR"). The draft cMIP's `require_ack` rests on it. *Waits for:* Envelopes' rewrite of rules 17 to 19.
- **S-E4. The way back.** *Stand-in:* no core path leads from Terms to their reposts ("left to the relays' market and the relay transport", rule 20, *Why*). A seller lists reposts only through a relay service, "as far as I can see". *Waits for:* Envelopes' rewrite and the relay transport (Development).

## Identity (rewrite pending)

- **S-I1. A repost disowned by its signer's key change.** *Stand-in:* Identity 16, rule 34 voids an act left out or disowned unless "another identity acknowledged it" (by `acks`) or a keeper recorded it. A repost named only in `relies_on` is not acknowledged, so a proof could come to rest on a void act. *Waits for:* Identity's rewrite: how relying (draft 26's `relies_on`, 5.13.2) keeps an act (question L7).
- **S-I2. Two identities of one person.** *Stand-in:* the draft cMIP refuses only a buyer whose identity equals the reposter's. It cannot see one person behind two identities. *Waits for:* nothing in the core: that is a cMIP's or nobody's to answer (draft 26, §1: "it records who said so").

## Development (not ready)

- **S-D1. How the cMIP declares that it needs a clock.** *Stand-in:* the draft cMIP declares a clock where `late_window` or `closes` is present (draft 26, 5.8.6: "in the form Development gives"; corrected after check F2: a count in `closes` is read on anchorings too, so it needs a clock). This declaration turns on the parameter values the Terms set, while 5.8.6 reads the declaration "from that act", the cMIP's own published text. Whether Development's form allows a declaration that turns on the Terms' parameters is this stand-in's (said here after check F2). *Waits for:* Development's form for a cMIP's declaration (draft 26, §7, "How a cMIP declares what it needs").
- **S-D2. The cMIP's name, its tasks and its fee.** *Stand-in:* the draft cMIP has no fingerprint, so the header's D1 (`mspec`), D3 (`tasks: Agreements K5`) and D4 (`fee`) for it cannot be written yet. *Waits for:* Development's specification act and its route to a text (the header, the routes table: "a Development act type naming its specification's Text act").

## The MICS (not ready)

- **S-X1. The header as a section of the MICS.** *Stand-in:* every line in `repost.md`, task 4, reads the header, draft 1 (pull request 433), "not a part of the MICS until they take it in". *Waits for:* the MICS's version after 37.
- **S-X2. The client's label beside a line.** *Stand-in:* what `repost.md` proposes a client shows beside C5 ("this fills party 2 for …") is client conformance, modelled on A2's note ("shown by the client beside the line and never written in a header"). *Waits for:* the MICS's client conformance.

*Counted: 17 stand-ins (4 Money, S-M4 added after check F2; 3 Text; 4 Envelopes; 2 Identity; 2 Development; 2 MICS). Used is not checked: a count says a text was applied, never that it works.*
