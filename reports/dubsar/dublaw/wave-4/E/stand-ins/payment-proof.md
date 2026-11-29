# Stand-in: payment proof, waits for Money's redraft

*DubLaw, wave 4, session E, 29 November 2026. Author: Nobody, allegedly. A stand-in, not a rule and not part of any cMIP's text: `buyer-spot-draft-1.md`, rule BS-3, reads it from here, and it is swapped whole when Money's redraft lands. Money is not ready (the MOR lead's handover, section 5: "Money (its redraft is next …)").*

**Waits for**: Money's redraft of draft 14: the payment "which names the Terms it read, and the settlement that proves it" (Agreements draft 26, §2); 5.9.1 (the `settlement` field), 5.9.2 (the price, "held once: the payment matches the Terms"), 5.13.2 ("A payment (Money, §2) names the Terms of the agreement it read; how a settlement carries that name is Money's"). TRACED.

**What it stands in for.** Given a Statement of kind `assent` by X whose `settlement` names a settlement σ, and Terms T carrying `amount`, it answers whether σ proves X paid T's price. Its test form, in the vectors (`type: "stand-in: settlement"`):

| Field (test only) | Meaning |
|---|---|
| `terms_read` | the Terms the payment read, by fingerprint (5.13.2) |
| `amount` | `{value, unit}`, in Money's form (5.9.2) |
| `payer` | the identity that paid |
| `money_answer` | Money's own answer on the settlement: `settled`, `not settled` or `unchecked` |

**It answers** (proposal, INFERRED): meets, where `terms_read` is T, `amount` equals T's `amount` (value and unit), `payer` is X and `money_answer` is `settled`; does not meet, naming the first that fails, in that order; unchecked, where `money_answer` is `unchecked`.

**What Money must say, that this guesses** (questions for DubPay and Money's redraft):
1. Whether a payment names a payer at all. The header has "No line" for "the payer, or a gift" (header draft 1, "No line"), and a gift names no payer (v38 3.7w). Without a payer, any assent could name anyone's settlement, and one settlement could back two fillings. The stand-in asks for one.
2. Who matches the amount with the Terms: draft 26's report, "What needs a choice", 7, leans "the client, by the header's matching". The stand-in matches it, labelled so.
3. Whether the assent names the settlement (`settlement`, 5.9.1), or the payment names the assent, or both.
