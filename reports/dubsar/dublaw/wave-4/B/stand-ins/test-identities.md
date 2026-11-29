# stand-in: identities as test names, waits for Identity

*DubLaw, wave 4, session B. A stand-in, kept apart; never folded into a cMIP's text. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." (draft 26, §0)*

**The rule it waits for.** Draft 26, §3.2, **Party**: a signer is named "by the identifier the Sign layer gives them (an identity, not one key: Identity)"; encoding 3, E9: `[0, signer: hash]`. Identity's rewrite is not ready. TRACED.

**What stands in.** Every signer in the vectors is a made-up test name (`test-ana`, `test-ben`, `test-cy`, `test-dee`, `test-eve`, `test-dana`, `test-xa`, `test-xb`, `test-venue`, `test-stranger`), standing for an identity hash; every keeper a test name (`test-keeper-1`, `test-keeper-2`), standing for a relay's identifier (Identity and Envelopes, draft 26 §4.2 `keeper`); every act and root a label (`R`, `T2`, `agr-x`, `act-not-held` …), standing for an act id. No real identity, key, relay or server stands behind any of them. The rules counted (5.6.1, 5.1.2, 5.7.2) compare identities only for sameness, so names are enough for the checker.

**To swap**: when vectors with bytes are written (after encoding 3's open items 14, 15 and 21), replace each name by the hash of a test identity made for the purpose, never a real one.
