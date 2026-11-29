# stand-in: notice, ending and delivery kinds (K7)

**Waits for** K7 cMIPs that define these Statement kinds (draft 26 §6, K7: "What does a Statement of this kind state, and which cMIPs read it?"), and for Development's naming of a cMIP by its spec hash (§2). Not part of either cMIP's text. Author: Nobody, allegedly. A proposal.

- `kind:test-notice` — a notice: its signer, or the party its `for` names, says it starts the period of the ending by clock. `content` empty. Ends nothing by itself.
- `kind:test-ending` — an ending: its signer says the agreement ends, for a minimum term to count after its point. Draft 26: "These grammar rules name no Statement kind that ends an agreement: a kind that does is a K7 cMIP's" (5.5.2(e)).
- `kind:test-delivery` — a delivery for a milestone: `content` names what is delivered, by fingerprint (the vectors' `F1`).

In the vectors these are test names, not fingerprints of published cMIPs.
