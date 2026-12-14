# Working in this repository

Start with `docs/state-of-mor.md` (what exists now), then `docs/build-brief-v1.md` and `docs/roadmap-v1.md` (the history). Each working session does one roadmap step.

The current version of every core text is the one marked LATEST in `spec/README.md`; older versions are in `spec/archive/`. Read it before citing any text.

**Names.** Never write the author's personal name or nicknames in anything that enters this repository: files, commit messages, branch names, pull requests. Write "Nobody, allegedly". Earlier records keep their wording; do not copy the name from them into anything new.

- **Only `docs/decisions.md` records what Nobody, allegedly, decided.** It records exchanges, read whole: his words quoted exactly, never a sentence lifted out of one, with what the exchange arrived at marked "to check" and any technical wording labelled as the lead's. The current stint's wish stays at the top. Everything else (findings, reviews, prompts, reports, a lead's settlement) is a proposal or a record of work, labelled with whose it is. Never write "decided by Nobody, allegedly" over words he did not write; never paraphrase his decisions into a prompt, quote them. Every prompt for a stint opens with its wish, quoted.
- The protocol is defined by the MIR (`docs/mir/MIR.md`), one document: a common frame and six chapters. Its companion holds the reasons; the freeze test suite is being rewritten for it. The earlier drafts are in `spec/`. `docs/findings/` records why each rule exists. Never guess at a rule: if the spec is silent or unclear, ask Nobody, allegedly.
- The freeze test suite is the specification of what to test.
- Rust for the core library, relays and homes; TypeScript for clients.
- Nobody, allegedly, has no coding background: explain in plain language first, then precisely. One question at a time on technical foundations.
- If building exposes a flaw in a MIR, stop, name it plainly and resolve it with Nobody, allegedly. Writing code is also a review.
- Where a rule is marked as client conformance, a stated cost, or a working rule about rare cases and markets, do not quietly take the convenient path.
- **MOR is MOR.** This repository holds the core: what it is (`spec/`), what proves it (`core/`, its vectors, `verifier2/`, and the freeze test suite in `spec/`, which informs the freeze), and the record (`docs/`). Anything built on the core (cMIPs, Modules, relay programs, clients, their sites and workflows) lives in the Dubsar repository and starts there, never here, even for a day. Each repository reads the other by pinned commit and copies only where the job at hand needs it.
