# Stand-in: the clock and an act's anchoring, waits for the clock's layer

*DubLaw, wave 4, session E, 29 November 2026. Author: Nobody, allegedly. A stand-in. **Waits for** Agreements draft 26, §7, its first two lines: "How Terms name their clock" and "How an act is anchored to a clock" (5.8.5, 5.6.4). TRACED. DubLaw's session W4-C writes the clock for endings and deadlines; where the two differ, W4-C's governs.*

In the vectors only:

- A clock is a test identifier, `clock:test-1`; its answers are a number, a point in its own order (say, a block height). `env.clock_now` is the clock's latest answer the verifier holds; `env.clock_answers_held: false` stands for "holds no answer, or two that contradict" (5.8.5: **unchecked**).
- An act's anchoring is `env.anchor[actId]`, a point on that clock; an act missing from it is not anchored.
- Terms that state a clock carry `env.terms_anchored`; false is "provisional until anchored" (5.8.5).
- A point and a length are numbers on the same order. Their real form is the clock's layer's.
