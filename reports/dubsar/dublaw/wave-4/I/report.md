# DubLaw wave 4, session I: lines 9 to 12 and line 14

*DubLaw, wave 4 (wave two, first part), session I, 29 November 2026, to the Dubsar Suite lead. Author: Nobody, allegedly. A record of work, not a decision: every choice is a proposal. Marks: TRACED, COUNTED (by the checkers, rerunnable), INFERRED.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

> **Agreements is not to be used bare** (draft 26, §0). His words (`docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**Ground**: draft 26 `6b058a9a` (PR 292), its sha256 `58ad8a2f5e46b6b8013d7961d65bb37a95959417bcc8059604f97df112d8eff3`, checked (the tagged hash `c60cc43f…` not recomputed: it needs the core library), with encoding 3, companion and report; header draft 1 `96bd525e`; v38 `c894ab4c`; main's handover, note and ledger; wave one's B to F and DubPay's stand-ins at their commits; the Mac's order, rules, answers, questions and wave three's award.

## What I wrote, file by file

All under `reports/dubsar/dublaw/wave-4/I/`; checkers under `tools/dublaw/launch-set/`.

| Line | File | What |
|---|---|---|
| 9 | `filling-term-draft-1.md` | **What a filling gave**, a K1 part beside E's open-obligation part, reading E's `gives` unchanged: the start ("the anchoring of the purchase", `from`, the assent by default), the end per clock, and a withdrawal the spot sets up (his answer 3) |
| 10 | `line-10-new-identities.md` | a finding page: E's buyer's spot checked sentence by sentence against the rule that left (5.10.5); E covers the line; four things it leaves out (N1 to N4) |
| 11 | `power-to-assent-draft-1.md` | **A power to assent**, K3, sort `assent`, **on the lean of question 9**: which closing pointers an agent's assent may carry (`none` by default, a list, or `any` but the mandate's own) |
| 12 | `judge-draft-1.md` | **A judge**, K3, a power whose sort is a decision's K7 kind: a chain of judges, each with a period on the Terms' clock; silence decides nothing; a signed decline passes the matter on; unclear words never favour an author (`authors` as input) |
| 14 | `line-14-contest.md` | a finding page with the general shape: no task reads what a contest of kind `contest` says; whom it reaches, who answers, what follows, each from a cMIP already in a socket |
| | `stand-ins/` | `declaration-form.md`, `clock-and-anchoring.md` (wave one's C governs), `kinds.md` (decision, withdrawal) |
| | `vectors/` | `filling-term.json`, `power-to-assent.json`, `judge.json` |

The judge does not repeat the award's fault (F1: "an arbiter can rule by doing nothing"): J-8 says what silence means (no decision, no outcome for either side), by when (the end of each judge's turn), on the Terms' clock.

## Vectors and checkers (COUNTED)

| cMIP | Cases | Checker | Result |
|---|---|---|---|
| What a filling gave | 35 | `filling-term/check.mjs` | 35 of 35 match |
| A power to assent | 31 (5 answered twice: on the lean, and as written) | `power-to-assent/check.mjs` | 31 of 31 match |
| A judge | 48 | `judge/check.mjs` | 48 of 48 match |

114 cases. Every MUST rule has a case; the three SHOULD rules on reporting (FT-9, PA-7, J-11) have none, since they shape the report, not the answer. Every answer word each can give appears. With every expected rule overwritten, each checker matches 0 cases. Each checker says in its first lines that it is no verifier of the core. No bytes: encoding 3's open items 14, 15, 21.

## Suite steps (INFERRED; each walked in its text)

| Step | cMIP | Result |
|---|---|---|
| 7.9, a subscription that states a clock | filling term | passes (the month from the assent's anchoring; no clock, invalid) |
| 7.10, a listener's month | filling term | passes for the term; the dissolution is E's |
| 6.3, buyers' keys delivered | filling term | passes (the licence held, no end); shows E's O1 |
| 3.9f, a service undelivered | filling term | does not fit (a delivery has no term) |
| 1.8, a missed deadline | filling term / judge | does not meet line 9; the judge passes where the dispute is a contest, does not fit "given the keys" |
| core, the closing pointer, "an agent's assent signs it" | power to assent | passes on the lean of question 9; fails as written; its yes-by-default does not fit |
| core, "A chain of judgment" | judge | passes |
| 3.7u, the chain's period | judge | passes; "invalid in every client" fits in part (not valid, question 11) |
| 3.7p, a chain of judgment | judge | passes for the arbitrators; the chain of condition cMIPs does not fit |
| 3.7s, 3.7au, 3b.7f, a judge swapped | judge | pass beneath (a new agreement) |
| core, "Arbitrator given keys" | judge | does not fit (Envelopes') |
| core, "A buyer's contest" (general part) | line 14 | passes; "shows nothing" fits in part |
| core, §5.11's legs and contest | line 14 | does not fit (§5.11 left) |
| three core lines on judicial tiers and abandonment | | withdrawn in v38; not walked |

## Friction and breaking (INFERRED, each with its lean; details in each file)

**Breaking**
- **K3 says yes or no; silence is a state** (judge F1; §6). Who has the matter, until when, decided or not: no task produces it. *Lean*: K3's row allows a matter's state, per clock.
- **No one can answer a contest after the ending** (judge F2, line 14 C2; 5.6.4 against 5.14.1). A decision is the agreement's signature, which needs Terms not ended; a buyer's month outlives her judge.
- **No task reads a contest** (line 14 C1; §4.3, §3.1). A K7 kind is no contest; kind `contest` has no K7 socket.
- **An agent signs no pointer as written** (power to assent F1): question 9, already sent.

**Two readers differ**
- A withdrawal the spot set up against "nothing changes what a filling has" (filling term F2; 5.10.7; his answer 3).
- No clock: the old 5.10.8's "shows nothing" against 5.8.6's invalid (filling term F1). *Lean*: 5.8.6.
- An agent's reach by default: the old 5.6.2's yes, or no (power F2); an agent closing its own mandate (F3).
- "Applies" and "owed" for a licence: two parts, two answers (filling term F3): question 3, already sent.
- A count by knots or by clock (line 10 N1). *Lean*: E's clock.
- "Whom a contest reaches": shown to, or bound to answer (line 14 C3).

**The header**
- `authors` takes no line, yet a judge's J-6 turns on them (judge F3).
- A contest's `relies_on` is written `relied on`, the opposite of a contest (line 14 C4).
- No line joins an assent's `for` to the pointer it signs (power F4).
- Parameters (periods, chain, `from`, windows, `pointers`) take no line: question 23, already sent.

## Stand-ins used

- **Declaration form**: waits for Development (draft 26 §7, third line; 5.8.6).
- **Clock and anchoring**: waits for §7's first two lines (5.8.5, 5.6.4); wave one's C governs.
- **Decision and withdrawal kinds**: wait for K7 cMIPs (§6, K7).
- **Money** (only for `from: settlement`): DubPay's S4 and S5, `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (waits for: not named; the purchase version goes). No Money stand-in of my own.

## Questions

**For the MOR lead, one batch** (none in `questions-mor-lead.md`; each with my lean, INFERRED):

1. **A matter's state under K3** (judge F1; §6). *Lean*: K3's row adds "and, for a power whose acts answer a matter, the matter's state, per clock".
2. **Contests after the ending** (judge F2, line 14 C2; 5.6.4, 5.14.1, 5.10.6). *Lean*: a power to answer a contest counts after the ending for contests by holders whose filling still applies.
3. **Which task reads a contest** (line 14 C1; §3.1 **Contest**, §4.3 `kind`, 5.14.1). *Lean*: a K7 kind whose cMIP declares it a contest is read under 5.14.1; one line in §4.3.
4. **A condition the spot set up, against 5.10.7** (filling term F2). *Lean*: using a condition the Terms set is reading them, not changing what she has; one clause in 5.10.7.
5. **The reach of a power to assent** (power F2, F3; the old 5.6.2). *Lean*: the cMIP's, no by default; an agent may close the mandate itself only where it is named.
6. **Two header lines** (judge F3, line 14 C4): `authors` gets a line where a cMIP reads it; a contest names what it contests in a field the header writes `contested`. *Lean*: both.

**For Nobody, allegedly** (one): A buyer through a spot can be decided for and never against: a judge's decision reaches nothing she bought (5.10.7; the judge's J-10). Is that the protection you mean? *Lean*: yes, as draft 26 is written.
