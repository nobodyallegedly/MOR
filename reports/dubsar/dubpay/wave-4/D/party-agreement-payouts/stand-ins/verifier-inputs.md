# stand-in: other sockets' answers as inputs, waits for their cMIPs and the MICS

*DubPay, wave 4, session D, 29 November 2026. A stand-in, kept apart so that it can be swapped when the rule it waits for lands; never folded into the cMIP's text. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." (draft 26, §0). Author: Nobody, allegedly.*

**The rule it waits for.** Draft 26, §6: "These grammar rules take a task's output and use it where they need it; they never compute it themselves" (§3.1, **Task**), and the cMIPs that fill K2, K4, K5, K9 (DubLaw, wave 4, B to F); the MICS's rules on how a reader answers. TRACED.

**What it does.** This cMIP is given, and never computes, these answers (each a field of a vector's `given`):

| Given | Whose answer | Absent means |
| --- | --- | --- |
| `complete` | the deal's K2, or 5.4.1 | valid |
| `ended` | the party agreement's K4, and the deal's (5.5.2) | not ended, **as shown** |
| `k1_parts` | the party agreement's own K1 cMIP: its receiver, as a part for machines (K1's row: "any parts for machines that other cMIPs … read") | the verifier lacks that cMIP |
| `agreement_signature` | 5.1.2, for an act whose `for` names the party agreement | not valid |
| `after_ending` | 5.13.4, an act shown after an agreement's ending | not shown after |
| `forked_tips`, `rests_on_set_aside` | 5.7.2, 5.12.3, 5.12.6 | none |
| `fillings` | K5, an unknown party's filling answered valid | none |
| `kinds_held`, `cmip_held` | whether the verifier holds those cMIPs | lacking |

The Money inputs (`verification`, `rail_fee`) are not here: they rest on DubPay's Money stand-ins S4 and S3, cited in the cMIP's text by name.

**To swap.** When those cMIPs exist, the verifier computes each row under them; the vectors keep the same answers or change where those cMIPs answer otherwise.
