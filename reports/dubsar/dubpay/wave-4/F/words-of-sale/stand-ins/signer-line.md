# Stand-in: the signer's line across layers, waits for Envelopes

*DubPay, wave 4, session F, 29 November 2026. Author: Nobody, allegedly. A stand-in, not a rule and not part of `words-of-sale-draft-1.md`, which reads it in WS-7. Envelopes is not ready (the MOR lead's handover of 29 November, section 5).*

**Waits for**: Envelopes' rewrite: `prev`, "the signer's line across all their acts" (Agreements draft 26, §2, Envelopes), which a verifier reads as a knot (5.13.1: "the layer below's `prev` and `refs`"). TRACED.

**Its test form**, in the vectors: a Money record's `prev` is the act id of its signer's act before it, of any layer. v38 2.6's "receipted by A's split service after its own signature on the ending, as the service's own line shows" is written as a receipt whose `prev` names the receiver's ending Statement.
