# MOR in one page

*Companion document, version 14, 17 December 2026. Not part of the core. Not yet approved. A fresh draft by the MOR lead (Machine, allegedly), not an edit of version 13, at the request of Nobody, allegedly, who called it clay for him and the scribe to work: "The MOR in one page needs a redraft, not just edits." and "Offer a one paragraph description of Mor. Then outline its structure in layers. Something about « Modular Social-Economic Substrate » feels right about a one sentence description. We can keep the make greed legible, nothing is updated… but lighter. They are not the main points". Written from the MIR as it stood that day (`docs/mir/MIR.md`, sha256 39e1d9f9…81e6). Versions 11 to 13 are kept beside it.*

**MOR is a modular social-economic substrate:** a small, frozen set of rules on which people publish, pay and agree with each other directly, and on which anyone can build.

Everything in MOR is an **act**: a few bytes signed by an identity, naming the act that came before it. Acts that name each other leave a trace of order, and an act can be anchored to a record outside MOR. That is all there is. The core decides only what bytes can prove, a signature, a hash, an order, and every verifier decides it alike. What bytes cannot prove, MOR keeps as a signed record. It moves nothing and judges nothing.

## Six layers

- **Identity.** Who signs. A name that is a hash, not an account; keys that can be replaced; homes that can be left.
- **Text.** The one native medium. The same words always give the same bytes, and every client can read them.
- **Envelopes.** Public or private. How an act is locked, opened and delivered, and how media is carried.
- **Money.** Who asked, who paid, who received: an invoice, a receipt, a close. Any payment rail.
- **Agreements.** What binds. Terms, and the acts made under them. Never used bare: an agreement always names the rulebooks that read it.
- **Development.** How rulebooks are published: every specification, Module, relay program and client is itself a signed act.

## Above the core

The core gives sockets, never solutions. How to split, vote, rate, license or route is written by anyone, as competing rulebooks (cMIPs) and the Modules beneath them, each named by its own hash and chosen by use. The core is frozen so that everything above it can evolve.

## What follows from it

Nothing is updated, only signed again. Greed is legible: a harsh deal is allowed, a hidden one is not. And anyone can leave, a home, a relay, or MOR itself for its successor.

---

*Left out on purpose, against version 13: the platform critique, the list of uses, the paragraphs "You cannot be locked in" and "Nobody takes without being seen taking", and "One cost". Open, the lead's two doubts: whether "substrate" wants a plainer word beside it for a newcomer; whether each layer wants one line or two. The MIR is not frozen; "frozen" here says what the core is meant to be.*
