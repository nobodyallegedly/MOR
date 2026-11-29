# Stand-in: clock and anchoring, waits for the clock's layer

*DubPay, wave 4, session F, 29 November 2026. Author: Nobody, allegedly. A stand-in, not a rule and not part of `words-of-sale-draft-1.md`, which reads it in WS-7 and WS-10. TRACED to draft 26, §7, its first two lines: "How Terms name their clock" and "How an act is anchored to a clock … What the clock's layer gives as an act's anchoring, and how a verifier holds it".*

**Waits for**: the clock's layer (draft 26, §7, first two lines; 5.8.5).

**Its test form**, in the vectors: a Terms act's `clock` is a test name (`clock:test-height`); an act's `anchor` is a whole number, its place on that clock as its own anchoring gives it; an act with no `anchor` is not anchored. An ending on the clock is given as `ending.anchor`, its point. The window of a refund (`refund.within`) is a difference of two such numbers. Nothing here says what a clock is. It reads the clock as DubLaw's W4-E stand-in `reports/dubsar/dublaw/wave-4/E/stand-ins/clock-and-anchoring.md` reads it, a point and a length being numbers on the clock's own order; only where the number is written differs (on the act here, `anchor`; in `env.anchor[actId]` there), and Terms not yet anchored are `env.terms_anchored: false` in both.
