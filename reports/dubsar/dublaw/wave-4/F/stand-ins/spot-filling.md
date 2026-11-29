# stand-in: a buyer's spot (K5), waits for the launch set's spot cMIP

*For "Fork resolver, draft 1". Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." Kept apart so it can be swapped when the layer it waits for lands; never folded into the cMIP text.*

**Waits for**: DubLaw's spot cMIP for buyers (K5, 5.10.2) in the launch set.

**In the vectors**: a role `{ role: { cmip: "stand-in:buyer-spot", params: {} } }` in `parties`, and `facts.fillings: { dana: "T1" }`: the spot's cMIP is taken to answer **valid** that dana fills a spot of T1 by the proof her assent holds. The checker reads that answer; it does not compute it (F42, F63).
