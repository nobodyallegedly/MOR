# stand-in: declaration form, waits for Development

*For "Fork resolver, draft 1". Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." Kept apart so it can be swapped when the layer it waits for lands; never folded into the cMIP text.*

**Waits for**: draft 26, §7, "How a cMIP declares what it needs (5.8.6, §6). The form in which a cMIP's own published text states that it needs a clock or a keeper: Development's."

**What this cMIP needs, in plain words**: with `shape: computed` and `rule: first_anchored`, a clock, which the Terms that give the power must state (`clock`, §4.2). With any other shape or rule: nothing (no clock, no keeper).

**How the vectors use it**: the checker reads the need from the parameters (vector F30: Terms naming `first_anchored` and no clock are **invalid**, 5.8.6). A verifier would read it from the cMIP's own published text, in Development's form; until then, this line is the declaration.
