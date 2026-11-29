# Stand-in: the clock and an act's anchoring, waits for the clock's layer

*DubLaw, wave 4, session I, 29 November 2026. Author: Nobody, allegedly. A stand-in. **Waits for** Agreements draft 26, §7, its first two lines: "How Terms name their clock" and "How an act is anchored to a clock" (5.8.5, 5.6.4). TRACED. Not part of any cMIP's text.*

**Wave one's C governs**: `reports/dubsar/dublaw/wave-4/C/stand-ins/clock-and-anchoring.md` (`claude/dublaw-w4-c-clock`, `b58c0422`, #454): whole-number points, one anchoring per act per clock, the clock's latest point held as "now", "by the deadline" including the deadline, a Statement anchored to its Terms' clock. Nothing is restated here. What this session's vectors add, in their own names:

- `env.clock_now`: the clock's latest point held; `env.anchor[actId]`: an act's anchoring, absent where it is not anchored; `env.clock_answers_held: false`: "holds no answer, or two that contradict" (5.8.5); `env.terms_anchored: false`: provisional.
- **A period's end is not inside it** (INFERRED): a period of 30 from point 100 runs at 100 to 129 and has run at 130 (`ft-period-edge`, `j-decide-at-edge`). A window "within" a length includes its last point (`ft-withdrawal-at-edge`). Where C's "by the deadline includes the deadline" reads otherwise for a period, C's governs and these two vectors change.
