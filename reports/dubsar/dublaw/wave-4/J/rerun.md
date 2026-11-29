# The header study: the rerun

*DubLaw, wave 4, J, 29 November 2026. Author: Nobody, allegedly. On drafts, not a frozen core. His warning: "This version of agreements is not to be used bare. Big warning needs to be placed on it."*

**Used is not checked.** The kit checked no rule above the core. A byte-identical rerun shows the same script read the same copy the same way, and nothing more.

## Ground checked first

`sha256sum` of `docs/agreements-from-scratch/draft-26.md` at `6b058a9a32779b3837348fed0c8c662c392df2d0` is `58ad8a2f5e46b6b8013d7961d65bb37a95959417bcc8059604f97df112d8eff3`, as pinned. Every pinned branch's head is its pinned commit:
- draft 26: `6b058a9a`;
- header draft 1: `96bd525e`;
- v38: `c894ab4c`;
- DubWeb W4-E: `9e85267d`;
- DubPay W4-H: `dc69ed9a`.

## DubWeb's study (the step the order asks for)

- **Copy.** `reports/dubsar/dubweb/wave-4/header-study/` at `9e85267df00d59be442d30470b0ca1480afc5c66`, extracted with `git archive` into a scratch folder outside the repository.
- **Command.** From that folder, as `study.mjs`'s first lines say: `node study.mjs --research ~/Documents/mor-round-2/_research`, on Node v26.10.0, macOS.

| | `study.json` SHA-256 |
| --- | --- |
| committed, at `9e85267d` | `f74fcf359394d6976b2f37d7e519841d071c616213f62f66f831923424763940` |
| run 1 | `f74fcf359394d6976b2f37d7e519841d071c616213f62f66f831923424763940` |
| run 2 | `f74fcf359394d6976b2f37d7e519841d071c616213f62f66f831923424763940` |

- **Result.** `cmp` finds each run byte-identical to the committed file. Both runs exited 0 and printed the same output. The script writes only `study.json`, beside itself, into the scratch copy.

## DubPay's script (rerun so that the page may cite its figures)

The page cites DubPay's figures, so I reran its script too.

- **Copy.** `reports/dubsar/dubpay/wave-4/H/` at `dc69ed9a316832f0fe2c16d9d1ac944a67198bb4`, extracted the same way.
- **Command.** `node header-study-money.mjs`, which reads `~/Documents/mor-round-2/` and the round's kit at `_team/dubpay/wave-2/kit/`.

| | `header-study-money.json` SHA-256 |
| --- | --- |
| committed, at `dc69ed9a` | `c85880138bae17a374d34a4e4bd9f264aa86d04aee2ffaab0a3d8cbb8563b5e7` |
| run 1 | `c85880138bae17a374d34a4e4bd9f264aa86d04aee2ffaab0a3d8cbb8563b5e7` |
| run 2 | `c85880138bae17a374d34a4e4bd9f264aa86d04aee2ffaab0a3d8cbb8563b5e7` |

- **Result.** Byte-identical. The tables the script rewrites inside `header-study-money.md` came out identical to the committed file as well.

## Reading by hand: what I wrote, and why

No script was needed for the rerun, and none is committed. Step 2 asks for the acts to be opened in `_research/`. For that I wrote three throwaway readers in the session's scratch folder, outside the repository. Each is built on DubWeb's `read.mjs`: public acts only, no sealed item, no key, no network.

- `peek.mjs` prints an act's Agreements fields and the sentences of its words that match a pattern. I used it for the acts `reading-A.md` cites.
- `classify.mjs` sorts the Terms of one line's outcome, such as A7 "words only", by a few patterns over their words.
- `k4.mjs` prints what each cMIP in the condition socket says about K4.

These sorts are **INFERRED**, not COUNTED: the 23 true and 23 false hits of A7, the four kinds of A4's 34 hits, and the sort of A3's 37. I checked them by reading the matched sentences, which are quoted in `reading-A.md`. Every ‡ figure comes from `study.json` alone.

Nothing from `_research/` is copied into the repository; acts are cited by eight characters.
