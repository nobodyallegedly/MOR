# stand-in: declaration form, waits for Development

*For "Keepers: k of n", draft 1. Draft 26, 5.8.6: "A cMIP declares what it needs in its own published text, in the form Development gives (§2, §7)"; §7: "How a cMIP declares what it needs ... Development's." Not written yet; this file is swapped when it is. Never folded into the cMIP's text.*

What the cMIP needs, in plain words:

- **A keeper.** At least one keeper named in the same Terms' `keeper` field.
- **With the parameter `k`:** at least `k` keepers named.
- **With the parameter `set`:** every keeper of the set among the keepers named.
- **No clock.**

Terms that do not supply this are **invalid**, under 5.8.6 (rule KN-R2).

**Open for Development (INFERRED):** this need depends on the cMIP's parameters (`k`, `set`). 5.8.6 reads the need "from that act", the cMIP's published text; whether a declaration may be a rule over parameters ("at least `k`") or must be a fixed list is not said (friction F7 in the report).
