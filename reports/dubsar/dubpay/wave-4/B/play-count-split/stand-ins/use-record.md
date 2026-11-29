# stand-in: use record, waits for Development's modules

> **Agreements is not to be used bare.** (Agreements, draft 26, §0) His warning (28 November, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> **A stand-in, not a rule.** Kept apart in its own file so it can be swapped when the text it waits for lands; never folded into the cMIP text that cites it. DubPay's session W4-B, 29 November 2026: a proposal, DubPay's.

**Waits for:** Development's modules (the report of draft 26, "What left the core, and where": "Development | module (5), rule (7), §6.1's modules (194)"); v38's step 7.4: "A play-count module reports listening, with its own signed use record". Development draft 12 is not ready; nothing here is its rule.

**What it stands for.** One act, signed by the play-count module the plan's `module` names, for one month on the Terms' clock, listing (listener, creator, number of plays). In the vectors: `{ type: "use-record", signer, month, plays: [[listener, creator, count], …] }`, labels only, no bytes.

**What `Play-count split, draft 1` asks of it:** that it is signed by the module named (P6); one per month, two that disagree leaving the split unchecked (P7); that the split names it in `relies_on`, so the split is read against it as a knot (draft 26, 5.13.1).

**What it does not say, and Development must:** how a module is named and signs (an identity or a spec); what makes one listener one listener (one identity, a key, a device); whether a record is public or sealed to the group; how a listener's plays tie to the receipt they paid (user-centric needs both; FD4). Two Dubs would answer these differently today (INFERRED).

**On the swap.** When Development's modules land, P6 and P7 read the module's own act; the vectors' records change form; P4 and P5 do not change.
