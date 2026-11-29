# Stand-in: the contest's answer, waits for DubLaw's contest cMIPs

*DubPay, wave 4, session C, 29 November 2026. Author: Nobody, allegedly. A stand-in, not part of the cMIP's text. **Waits for** DubLaw's cMIPs for the buyer's contest and the baker's contest (draft 26's companion, "For the Dubsar Suite (P12)"; draft 26's report, "For the Dubsar Suite", lines 7, 8 and 14), not written when this was read (none among DubLaw's wave-4 branches on 29 November). TRACED (that none is written); the form, INFERRED.*

**What it stands for.** For one contest, by its act id, the answer of the cMIP the power's `decided_by` names: one of `upheld`, `rejected`, `none` (no decision held), or `unchecked`; where upheld, optionally an amount in Money's form (`stand-in: price in Money's amount form`), no more than was paid; and the signer of the decision, where that cMIP names one (the judge).

**In the vectors**: `env.decision[contestId] = { answer, judge?, amount? }`.

**What this cMIP needs it to say** (questions for DubLaw, the seam; see the report): whether a decision is an act (a Statement of a K7 kind a release can name in `relies_on`) or only a computed answer; whether it is final; whether it may give a partial amount; who signs it.
