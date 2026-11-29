# stand-in: other tasks' answers, given as inputs

**Waits for** the cMIPs of those tasks (DubLaw wave 4: W4-B for K4 by signatures, W4-D for K9, W4-F for the resolver) and the MICS's rules on how a reader answers. Not part of either cMIP's text. Author: Nobody, allegedly. A proposal.

Each vector's `given` holds, as answers already made:

| Field | Whose answer | Draft 26 |
|---|---|---|
| `verifier_holds_cmip` | the verifier's | 5.5.2(g); §6, opening |
| `clock` (`answered`, `now`, `anchorings`) | the clock's layer | 5.8.5; stand-in clock-and-anchoring.md |
| `where.keepers`, `absent`, `unreachable` | K9 (empty socket: every keeper named) | 5.8.2, 5.8.3 |
| `stopped` | the verifier, on forks | 5.12.3 |
| `shown_after` | the verifier, from knots | 5.13.3 |
| `complete` | K2 | 5.4.1, 5.5.4 |
| `power_valid` | K3, for an act made `for` a party | 5.6.1(b) |
| `reader_clock` | a reader's own anchoring | 5.8.5 |

The checkers compute none of these.
