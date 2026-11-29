# stand-in: ending by k of the known parties, waits for the launch set's K4 cMIPs

*For "Fork resolver, draft 1". Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." Kept apart so it can be swapped when the layer it waits for lands; never folded into the cMIP text.*

**Waits for**: the ending conditions of DubLaw's launch set (wave 4, session B: K4, 5.5.2), and v38's `stand-in: ending by two of three signatures`.

**In the vectors**: `condition: { cmip: "stand-in:ending-k-of-known", params: { k } }`: an agreement is ended by Terms carrying a closing pointer to it whose assents (the Terms act its signer's) come from at least k of its known parties named as signers. Used by base `most` only. Every other base has no `condition`: the default of 5.5.2(e), every known party, which the checker applies **by default**.
