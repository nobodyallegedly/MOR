# The state of MOR, now

*A living file: what exists today, not how it came to be. Kept by the MOR lead; every session reads it first, then `CLAUDE.md`. The history is in `docs/build-brief-v1.md`, `docs/roadmap-v1.md` and the log this file replaced (`docs/state-of-mor-log-2026-10-to-11.md`); the reasons are in `docs/findings/`; what Nobody, allegedly, decided is in `docs/decisions.md` and nowhere else. Where this file and the repository disagree, the repository wins and this file is corrected.*

*Last updated: 30 December 2026, by the MOR lead (Machine, allegedly).*

## What MOR is, in one paragraph

MOR (Media Over Relays) is a language for media, money and agreements between people. It has a frozen core, written in one document, **the MIR** (MOR Inscribed Rules): a common frame and six chapters, one per layer, Identity, Text, Envelopes, Money, Agreements and Development. Above the core, cMIPs and Modules compete. The core decides only what bytes can prove: a signature, a hash, an order; everything else it records and leaves to people. MOR moves nothing: it proves who said what, who owes what and who lied. Agreements is never used bare: what an agreement does is always a cMIP's answer.

## The texts

- **The current text of the core**: `docs/mir/MIR.md`, the final draft of 14 December 2026 (sha256 `eb18dae5…`, 2,233 lines, 59,052 words), with `docs/mir/MIR-companion.md`. It is a final draft, not frozen. It is replaced only by one merge, on his word.
- **The rewrite**: `docs/mir/next/MIR.md` (sha256 `7767f9b8…` on 30 December, 1,946 lines, after the queue of 28 to 29 December, Dubsar's reads, the way out and the keepers' scope, Money's twenty answers and its bytes), with its companion (repointed, its words still those of 22 December), the data files each chapter was written from, the reports, the compares, the strangers' reads and the check scripts beside it. Written 17 to 22 December from the frame, chapter by chapter, by the method he approved on 17 December (sha256 `2a6d3bd5…`, 1,686 lines). Then the **structural passes** S1 to S5 (27 and 28 December: structure; terms; deduplication and tables; the review window's text fixes; mechanics and the renumbering, each a fresh session with a guard), the **compare** of their result against the text of 22 December (`compare-passes.md`: the words differ only by listed changes), and the **queue** of 28 and 29 December, worked with him item by item (`docs/mir/next/decided-edits.md`: the socket as the channel of a task; line, predecessor and counts defined once; the counter signature gone; a forked payee pointer line made for an agreement resolved by its resolve; four stated costs; and the rest). Every change since 22 December is in `pass-1-edits.md` to `pass-5-edits.md`, `lead-edits.md` and `decided-edits.md`; the rule numbers are the new ones, `concordance.md` maps the old. No marker "(open: the lead)" remains.
- **The earlier drafts**: `spec/` holds the MICS v37, the freeze test suite v37 and the six separate MIR drafts (Identity 16, Text 11, Envelopes 12, Money 14, Agreements 24, Development 12), kept because the code and the vectors were written from them. `spec/README.md` says which text is LATEST. The freeze test suite is to be rewritten for the MIR.
- **The record**: `docs/decisions.md` (the ledger: his words, quoted, with what each exchange arrived at marked "to check"); `docs/findings/` (why each rule exists); `docs/lead/` (the lead's notes, prompts, workbook and what stands now); `docs/research/` and the research pull requests, kept open by practice and not merged; `docs/paper/` (the paper, draft 3); `docs/07-MOR-in-one-page-v16.md`; `docs/case-studies/` (the case studies, to be brought to the MIR after the freeze test suite).

## The code

`core/` is the Rust core library; `core/vectors/` its published test vectors; `wasm/` the same library for TypeScript clients; `verifier2/` an independent verifier of one old part of Agreements (draft 10), historical. The code was written from the earlier drafts and lags the MIR; bringing it to the text is the codemeister's, after the merge, in sessions per chapter:

- **Identity** (`core/src/identity.rs`, `sig.rs`): the three founding schemes are verified, but the pairing of keys to schemes is not checked and scheme 3 still exists; the decision of 20 December (scheme 1 for the signing key, scheme 2 for the chain key, scheme 3 named and not given) is in the text, not yet in the code; vectors to regenerate.
- **Text** (`text.rs`): to be checked against the chapter; no known gap recorded.
- **Envelopes** (`envelopes.rs`, `envelopes/`): the bake's `text` field (key 9) is refused by the code and required by the text; the impact sheet is pull request 680.
- **Money** (`money.rs`, `money/rules.rs`, `agreements/old_money.rs`): Money's bytes are in the text (§3, 30 December) and the code has them: the formats of the four types and the three declarations, and the rules the act's own bytes decide (the version, the private pointer, the signer against `payee`, `for` against `payee`, the route to a text), with 198 vectors and their own checker written from the text; `chain.rs` judges Money's acts by them. The rules that read other acts or a rail Module's answer (5, 9, 11 to 16) wait for the held-acts contract (D2) and for the answers of `docs/lead/notes/2026-12-31-money-second-coffee.md`. The older draft's Money stays in `agreements/old_money.rs` for the older Agreements module and the browser bindings.
- **Agreements** (`agreements_new/`): at draft 25; the MIR's chapter was written after draft 26 and the form pass, so the code's paths are to be redone from the chapter. The checker is to report each part's answers apart on one act (Identity's unchecked on a binding not held beside Agreements' answers on the Statement's own rules), never one folded verdict, so that a client can check a draft before it is signed (Dubsar's request of 29 December; the frame's §5 and rule 5.7.7 give the shape).
- **Development** (`development.rs`): lacks fields 14 to 16 and kinds 9 and 10, and still has kinds 6 and 8.

## Dubsar

Everything built on the core (cMIPs, Modules, relay programs, clients, their sites and workflows) lives in the Dubsar repository (`nobodyallegedly/dubsar`), never here. Dubsar is paused until called, after the merge. The servers and their addresses are a private matter and are never written here.

## The order, as he set it

1. The structural passes S1 to S5 on `docs/mir/next/MIR.md` (done, 27 and 28 December), the compare (done), the queue of proposals worked with him one at a time (done, 28 and 29 December).
2. His judgement of the opening and the structure, through his channels (next).
3. The one merge replacing `docs/mir/MIR.md`; `spec/README.md`'s sha.
4. The codemeister's sessions, chapter by chapter; the vectors regenerated.
5. The freeze test suite rewritten for the MIR.
6. Adversarial review; the case studies and the paper brought to the text; the pre-freeze tidy; the freeze.

## Working rules for sessions

- Read this file, then `CLAUDE.md`, then `spec/README.md` before citing any text. The MIR is the text; where the earlier drafts differ, the MIR wins.
- Never write the author's personal name or nicknames; write "Nobody, allegedly". The repository is public: no server addresses, no onion addresses, no keys, no operational details. Test identities only; regtest or signet only; no real money.
- Only `docs/decisions.md` records what Nobody, allegedly, decided, in his words. Everything else is a proposal or a record of work, labelled with whose it is. A session that finds the text silent or unclear asks, through its report; it never guesses a rule, and never takes the convenient path where a rule is marked client conformance, a stated cost or a working rule about rare cases.
- Every prompt that touches Agreements carries his two warnings, quoted: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".
- Work on a `claude/` branch, open a pull request, do not merge; the lead checks and merges.
- Writing code or a rule is also a review: where building exposes a flaw in the MIR, stop, name it plainly and bring it to Nobody, allegedly, through the lead.
