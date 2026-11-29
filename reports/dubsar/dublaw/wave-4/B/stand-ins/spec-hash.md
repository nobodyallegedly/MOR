# stand-in: a cMIP's name, waits for Development

*DubLaw, wave 4, session B. A stand-in, kept apart; never folded into a cMIP's text. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." (draft 26, §0)*

**The rule it waits for.** Draft 26, §3.1, **cMIP**: "a document, named by fingerprint"; 5.2.1: every cMIP named in a Terms act "MUST be named by fingerprint"; encoding 3, section 1: "A cMIP's spec hash (Development)", and E2's `tagged_hash("MOR/spec", …)` for a MIR, with no form yet for a cMIP's specification, which Development's redraft is to give as a Text act (the ledger, "A specification is a Text act, named by its id", 27 November). TRACED.

**What stands in.** Each cMIP is named, in its text, its vectors and its checker, by a working name: `ending-every-known-party`, `ending-majority-known-parties`, `ending-k-of-n-named`. In a Terms act these names would be **invalid** (5.2.1, §4.4 case 2): they are not fingerprints. Every vector's `condition.cmip` is such a name; the test cMIPs the vectors name (`test-kind-ends`, `test-kind-note`, `test-power`, `test-spot`) likewise.

**To swap**: once Development fixes how a cMIP's specification is published and hashed, publish each text, compute its spec hash, and replace each working name by it, in the vectors and in the header lines (D1's `mspec`).
