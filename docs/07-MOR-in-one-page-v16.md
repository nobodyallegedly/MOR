# MOR in one page

*Companion document, version 16, 17 December 2026. Not part of the core. Not yet approved. Version 15 (the MOR lead's four corrections included) with the five open points settled by Nobody, allegedly, one at a time, listed at the foot. No claim is new; one sentence is reworded. Versions 11 to 15 are kept beside it.*

**MOR is a modular social-economic substrate:** a small, frozen set of rules on which people publish, pay and agree with each other directly, and on which anyone can build.

Everything in MOR is an **act**: a few bytes signed by an identity, naming the act that came before it, its inside locked so that relays carry it without reading it. Acts that name each other leave a trace of order, and an act can be anchored to a record outside MOR. That is all there is. Relays carry acts; clients check every one; a verifier is anyone who applies the rules, and every verifier decides alike. The core decides only what bytes can prove, a signature, a hash, an order. What bytes cannot prove, MOR keeps as a signed record. It moves nothing and judges nothing.

## Six layers

- **Identity.** Who signs. A name that is a hash, not a key and not an account; two keys, one for every day and one kept offline that replaces the first when it is lost or stolen; homes that keep the record of which key is current, and can be left. An identity can end, and say where its holder continues.
- **Text.** The one native medium. The same words always give the same bytes, so every client reads them alike and a text can be named by its hash; a specification is itself a text.
- **Envelopes.** Public or private. How an act's key is made public or delivered to those chosen, how media is carried in and named, and how acts are routed to an inbox.
- **Money.** Who asked, who paid, who received: an invoice, a receipt brought in from any payment rail, and the end that closes the invoice. Two pots: the flow under the everyday key, the vault under the offline one.
- **Agreements.** What binds. Terms, and the acts made under them: assent, obligations met by receipts, an ending the terms themselves state. An agreement is a party wherever a person can be, so a group is an agreement. Never used bare: an agreement always names the rulebooks that read it.
- **Development.** How rulebooks are published: every specification, cMIP, Module, relay program and client is a signed act, named by its hash, unknown until adopted. For relays and clients MOR specifies only how they are released, so that they can be discovered, never how they are implemented. Nothing here judges another layer; every layer reads it.

## Above the core

The core gives sockets, never solutions. How to split, vote, rate, license or route is written by anyone, as competing rulebooks (cMIPs) and the Modules beneath them, each named by its own hash and chosen by use. The core is frozen so that everything above it can evolve.

## What follows from it

Nothing is updated, only signed again. Greed is legible: a harsh deal is allowed, a hidden one is not. MOR has no clock; an anchoring borrows time from a record outside it. Where bytes stop, MOR stops: it names what it holds and leaves the settling to people. Leaving a name, a home or a relay needs no one's permission, and MOR itself is built to be left for its successor. Leaving an agreement follows the agreement: what is owed under it stays owed until its terms say otherwise.

## Where to go next

The MIR is the rulebook: one document, a common frame and six chapters. The case studies show what people could build on it, and end with what each one still needs.

---

*Settled by Nobody, allegedly, 17 December, one at a time: "no clock" kept ("Feels right and succinct"); the "disputed" sentence replaced by the lighter one above, the case being a rule's detail ("It feels a bit too much in the details for a one pager"); "Where to go next" kept; "substrate" stays, his one line, unglossed ("That one is me trying to define what it is in one line. It’s the closest I got…"); "judges" stays on this page ("Fine for the one page, rule is more for the MIR document"). Left out on purpose, as in versions 14 and 15: the platform critique, the list of uses, "You cannot be locked in", "Nobody takes without being seen taking", "One cost". The MIR is not frozen; "frozen" here says what the core is meant to be. The MOR lead's four corrections of version 15 stand as made there. His words here are as the scribe reports them from their session; they are not in the ledger.*
