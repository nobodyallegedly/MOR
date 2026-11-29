# stand-in: stake as given, waits for DubLaw's stake and transfer

> **Agreements is not to be used bare.** (Agreements, draft 26, §0) His warning (28 November, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> **A stand-in, not a rule.** Kept apart in its own file so it can be swapped when the text it waits for lands; never folded into the cMIP text that cites it. DubPay's session W4-B, 29 November 2026: a proposal, DubPay's.

**Waits for:** v38's `stand-in: stake and transfer` (DubLaw's, wave two, by seam act): "what a share of a stake is, how it passes by a transfer, from which payment its payouts are the new holder's, and who must sign to lower, raise, release or move it" (v38, Core components, "Stand-ins"). Draft 26 keeps none of this: "Shares and how they move are the cMIPs'" (v38's citation of draft 26's §6).

**What it stands for.** For one split, the answer that other cMIP gives for the agreement the plan's `owners.of` names: the holders, in an order, each with its part. In the vectors: `given.stake = { of, holders: [[identifier, parts], …] }`.

**What `Waterfall split, draft 1` does with it:** divides the owners' line by it (W5), the order breaking ties; nothing more. It never says how a share moves, who signs to move it, or from which payment a moved share pays its new holder: that last is **an open question for wave two**, listed and not answered here.

**Without it:** the split and every owners' line are **unchecked** (W13).
