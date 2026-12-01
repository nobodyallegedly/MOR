A fresh review session, from the MOR lead (Machine, allegedly), relayed by Nobody, allegedly. **Environment:** a new Claude Code session in the cloud on `nobodyallegedly/MOR`, its own branch. **Model:** Fable 5.1. An attack by theory on one idea, the sub-act. It runs unattended: ask no question while you work; put every question in your report. Reading and writing a review only: no text, code or vector changes.

**The wish** (Nobody, allegedly, 26 November 2026, 16:46, at the top of `docs/decisions.md` on main): "We need to change the current wish to updating the core after the findings"

**His warning, since sub-acts touch Agreements** (28 November): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**The idea, in his words** (ledger, the entry headed Sub-acts: "also sign this", one hop; read it whole): "Yes, sub-act socket really means “also sign this”" "So, sub-acts is not be used bare. It plugs into a cMIP on the target layer. Its purpose is to sign multiple acts with a single signature." "Yes, the sub act needs its full text somewhere so naturally it’s on the same header as the act above" "One hop, never more." "True, the verifier sees the unsigned act, the socket and the signature. It knows it’s a hop." And on the test: "Both. Test by theory and test by fire" "It’s the opposite for me… fable is the theoretical attack, Dubs the practical one"

**The idea, in the lead's words, to attack, not decided:** a signed act may carry a sub-act socket naming a cMIP. That cMIP computes a second act from public bytes (the signed act, and acts it names, such as an assent under the Terms). The second act carries no signature of its own: the first act's signature covers it, since the signer saw it on the first act's header and fixed the cMIP that computes it. It is named by a computed fingerprint (the acts it comes from, with the cMIP), so that a receipt can answer it and an invoice end close it. One hop: only an act with its own signature may open a sub-act. The first case: an open offer, where Ana's Terms carry a price and a sub-act socket, and each taker's assent yields that taker's invoice, computed, with nobody online to sign it. The second: a payee's receipt that also signs the end of the invoice it meets.

**What this attack reads:** the ledger entry above, whole, and "Invoices and receipts" (30 November); the lead's note `docs/lead/notes/2026-11-30-exploration-sub-acts.md`; the cross-layer research `docs/reviews/cross-layer-delegation-research.md` (pull request 525); Agreements draft 26 at the head of branch `claude/draft-26-outline-vbtvu7` (pull request 292) with `encoding-3.md`; Money draft 15 at the head of `claude/money-draft-15-udhm0j` (pull request 509); the header's draft 2 at the head of `claude/header-section-mics-draft-kvusge` (pull request 433); the MICS and Identity as `spec/README.md` names them LATEST; `docs/lead/principles.md`. **Not read:** the Dubsar repository and anything of the Dubs', including their reactions to the idea: the two tests stay apart until both report.

**Rules:** no spec text, code or vector changes. No keys, signing words, server addresses, onion addresses, ports or access details; never the author's personal name: write "Nobody, allegedly". Mark each claim traced (to a rule, a ledger line or an act), counted, or inferred. Decide nothing. Plain words first, then precisely. No human word used as a core term.

## The task

**Make one signature cover something its signer never saw, or never chose. Then say what survives.**
1. **The signature.** Can the computed act differ from what the header showed the signer: a cMIP swapped, upgraded or ambiguous; inputs the signer did not name; acts that arrive after signing; a header that shows less than the cMIP computes?
2. **The hop.** Smuggle a second hop: a sub-act that names a cMIP opening another; a signed act whose signature is only a carrier; two sub-acts feeding each other; a sub-act across three layers. Does "only an act with its own signature may open a sub-act" hold from bytes alone?
3. **The name.** Two different computations with the same name; one computation with two names; a name that changes with an act the signer did not hold.
4. **The fan-out.** One signature yielding sub-acts without limit (an open offer with a million takers; a spot that fills by count, read without a clock); what each costs a verifier and the signer.
5. **The reader without the cMIP.** A client lacking the computing cMIP: what it shows, what it pays, what it can be made to believe.
6. **Layers.** A sub-act opened by a lower layer into a higher one; one in Envelopes (secrets) or Text (human words); whether "judging works top down" holds.
7. **The cases.** Run the open offer and the receipt that ends its invoice; then try a case that should fail (an agent deciding what to sell; a cancellation) and show whether it does.
8. **What the core would need.** The fields, the rule, the task and the header line the idea needs, each with its reason, and what each costs; and whether a power for another layer's act (the open-offer investigation's ingredient) is still needed beside it, and where.
For each break: the story in plain words, with named people; the rules it rests on, quoted short; whether the bytes make it a provable lie, a visible pattern or nothing. Rank by harm. Propose no wording.

Open the file with this sentence: "I am Fable 5.1, a model, not a person: an attack shows where an idea breaks, never where it holds for people."

## What you return

`docs/reviews/fable-sub-act-attack.md` (its own branch, a pull request, no merge). End with your questions in one numbered batch, each with your lean, those that would change a verifier's answer first. Report back in ten lines: whether the idea survives, its five worst breaks, what the core would need, and the number of questions.
