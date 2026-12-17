# MOR in one page

*Companion document, version 15, 17 December 2026. Not part of the core. Not yet approved. Worked from version 14 (the MOR lead's clay) by Nobody, allegedly, with the scribe: the layers given two lines each, his two additions (how relays and clients are specified; the way out and agreements), and three of the scribe's, marked at the foot for him to keep or cut. Checked against the MIR as it stands on main (`docs/mir/MIR.md`, sha256 39e1d9f9…81e6), then by the MOR lead, with four corrections listed at the foot. Versions 11 to 14 are kept beside it.*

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

Nothing is updated, only signed again. Greed is legible: a harsh deal is allowed, a hidden one is not. MOR has no clock; an anchoring borrows time from a record outside it. When a signature is disowned after someone relied on it under an agreement, MOR says "disputed", names both sides, and stops: people settle it. Leaving a name, a home or a relay needs no one's permission, and MOR itself is built to be left for its successor. Leaving an agreement follows the agreement: what is owed under it stays owed until its terms say otherwise.

## Where to go next

The MIR is the rulebook: one document, a common frame and six chapters. The case studies show what people could build on it, and end with what each one still needs.

---

*His, this version: the relays-and-clients sentence in Development, and the way out through an agreement (his choice among three wordings). The scribe's, to keep or cut: "no clock"; "disputed"; "Where to go next". The lead's two doubts stay open: whether "substrate" wants a plainer word beside it; the layers now have two lines each, for him to judge. Left out on purpose, as in version 14: the platform critique, the list of uses, "You cannot be locked in", "Nobody takes without being seen taking", "One cost". The MIR is not frozen; "frozen" here says what the core is meant to be.*

## The MOR lead's check, 17 December: four corrections

*Read against the MIR at 39e1d9f9…81e6 and the decisions of 14 to 17 December. Everything else holds.*

- **"a home that keeps the record… and can be left"** is in the plural, **"homes that keep the record…"**, as in version 13: the MIR counts on several homes of distinct operators and names a single one as a risk the owner carries.
- **The lock is every act's, not Envelopes'.** "How an act is locked so that relays carry it without reading it" stood under Envelopes; every act has a locked inside, a Text act and an act of Identity too, and the sweep is moving the lock's rules into the frame. The clause moved up into the paragraph on the act; Envelopes keeps what is its own, how the key is made public or delivered.
- **"Where bytes cannot decide, MOR says "disputed""** claimed too much: where bytes cannot decide, the usual answers are "not shown" or "unchecked". "Disputed" is one case, in Agreements: a signature disowned after someone relied on it. The sentence now says that case.
- **"MOR moves nothing"** stood twice, in the second paragraph and under Money; kept once, in the paragraph.

*Not changed, for him: "Nothing here judges another layer" uses "judges" of a layer, as "judges nothing" does of MOR; in the MIR the word is kept for people. In a page for outsiders it may be the right word all the same.*
