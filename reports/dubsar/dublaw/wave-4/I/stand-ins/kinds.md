# Stand-in: the decision and withdrawal kinds (K7)

*DubLaw, wave 4, session I, 29 November 2026. Author: Nobody, allegedly. **Waits for** K7 cMIPs that define these Statement kinds (draft 26, §6, K7: "What does a Statement of this kind state, and which cMIPs read it?"), and for Development's naming of a cMIP by its spec hash (§2). Not part of any cMIP's text. A proposal, INFERRED, in the form of wave one's C (`C/stand-ins/kinds.md`).*

- `kind:test-decision` — a judge's decision, read by `judge-draft-1.md`. Made `for` the agreement's root `under` its Terms; `relies_on` names the one contest it decides. `content`: `outcome` (a word of the judge's `outcomes`, or `declined`), `favours` (a party's position; absent for `declined`), `grounds` (`words`, or `words_unclear` where the words fail to mean one thing). What an outcome moves is for the cMIP that reads the decision, never this kind.
- `kind:test-withdrawal` — a holder's withdrawal from a filling, read by `filling-term-draft-1.md` where the spot's Terms set one up (`conditions`). Made in the holder's own name, within the Terms of her filling. `content` empty.

In the vectors these are test names, not fingerprints of published cMIPs. That the decision reads its outcome from `content` is allowed (K7 "the meaning of `content`"); that it names its contest in `relies_on` keeps the knot in a field (5.13.1).
