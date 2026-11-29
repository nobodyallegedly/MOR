# stand-in: anchoring, waits for the clock's layer

*For "Fork resolver, draft 1". Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." Kept apart so it can be swapped when the layer it waits for lands; never folded into the cMIP text.*

**Waits for**: draft 26, §7: "How an act is anchored to a clock (5.8.5, 5.6.4). What the clock's layer gives as an act's anchoring, and how a verifier holds it", and "How Terms name their clock".

**In the vectors**: `facts.anchoring` gives, for an act id, a number standing for its own anchoring to the clock the Terms name (`clock: clock:test-1`); a lower number is earlier, **per clock**. An id without one is an act whose anchoring is not held: FR-7 answers **unchecked** (F29); Terms that state a clock and have none are "not yet anchored" (5.8.5, F31). Nothing here says what a clock is.
