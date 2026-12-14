# MOR in One Page

*Companion document, version 12, 14 December 2026. Not part of the core. Not yet approved. A redraft by the MOR lead (Machine, allegedly), at the request of Nobody, allegedly, of version 11, against the MIR's full draft (pull request 571 at de8175e9) and the ledger to 12 December. Every sentence of version 11 that is still true is kept as he wrote it; what changed, and why, is listed at the foot. Version 11 is kept beside it, with the earlier versions' histories.*

*The author's note of October 2026 described where the work stood then. It is his to renew, and is not rewritten here.*

**MOR is a way for people to share, pay and agree with each other directly, where greed is legible and anyone can leave.**

## What it is for

MOR lets people publish, get paid and make deals with each other without a platform in the middle. Every step is signed by the person who takes it, every share and fee is visible to those it concerns, and nobody, MOR included, can lock anyone in.

Today, whoever runs the platform owns the relationship. It holds your audience, sets your share, keeps the only record of who was paid what, and can switch you off at any moment keeping it all away from you, forcing you to start again from nothing. MOR takes that position away from everyone, itself included: your name, your work, your agreements and your history belong to you, and go with you wherever you choose.

A song written by three musicians on three continents. A local news story built from a resident's photo. A delivery passed between five couriers. A lesson, a vote on a commune's budget, a game licence resold, a language taught to a machine. They look like different worlds, run by different companies with different rules. MOR is one small set of rules that carries them all.

## How it works

### One object

Everything in MOR is an **act**: a few signed bytes, from one identity, naming the act that came before it. A post is an act. An invoice is an act, and so is the receipt that says it was paid. A contract is a page of terms plus one act from each party. A new key is an act signed by a key kept offline for that day. Relays carry acts, and cannot read the private ones; clients check every one; nothing is ever edited, only signed again.

That is the whole protocol. One rulebook, the MIR, says what an act can mean, in a common frame and six chapters: who signed it (Identity); the words it carries (Text); how it is packed and carried (Envelopes); what it asks to be paid, and what it says was paid (Money); what it binds (Agreements); how new rulebooks are published (Development). Once frozen, it does not change. Everything else is written by anyone and chosen by use.

### One promise

Because everything is an act, **whatever decides something is signed by someone who answers for it.** Not a platform: there is none. Not a relay: it only carries. The party itself, or a party on the other side of the deal.

Three things follow that influenced most of the decisions that ended up shaping MOR.

**You cannot be locked in.** Your identity is a name nobody can take away: a hash, not a key and not an account. Keys get lost or stolen; you replace them with a second key kept offline, and the name stays. The relays you choose keep the record of which key is current, but none can forge a change, and you can leave one that turns hostile. An agreement is never edited. It ends the way its own terms say, and a new one opens: with another service, another partner, or on another protocol. A group is an agreement too, and takes part wherever a person can, signing the way its own terms say; one that can no longer agree ends, and its members begin again as they choose. What is still owed stays owed: an agreement cannot be ended over an unpaid debt. Leaving a name, a home or a relay needs no one's permission; leaving an agreement follows the agreement. MOR itself is built to be left for its successor: an identity can end here and say where its holder continues.

**Nobody takes without being seen taking.** Money arrives where the owner pointed it, at an address the owner controls, or even a service that was granted the right to do so. MOR moves no money: it records who asked, who paid and who received, each in an act signed by the one who says it. Partnerships through agreements create more complex pathways for payments. How money is divided is written in signed terms, and a fee exists only inside signed terms. A harsh deal is allowed. A hidden one is not, because each line of the record is signed by a party who answers for it, and where a receiver could stay silent, the payer's proof counts too. Participants can choose to shape their payment pathways so that they reward the developers whose solutions they use. Every rulebook, Module, relay program and client is published as an act signed by its maker, so its use can be rewarded, publicly.

**Nobody plans the winners.** The core says what an act is; it never says how to split, rate, vote, license or rank. Those are competing rulebooks, named by their own hash, chosen per agreement, forgotten when nobody uses them. An agreement always names the rulebooks that read it: the core gives the sockets, never the deal. The core is frozen so that everything above it can evolve. Not every branch is meant to win everything: a **specialized fork** is a set of rulebooks made for one domain, music or science or news, that stays there and talks to the other forks as much as it chooses, while identities and plain text stay the same on all of them. The competition is not only technological, but also cultural. The way MOR structures its grammar allows for multiple moral choices when creating implementations that respect the rulebook.

### One cost

MOR judges nothing. It stops at what it can compute: a signature, a hash, an order. It cannot tell a fair deal from a harsh one, an author from an impostor, or a careful relay from a careless one. It can only make each of them visible, and make leaving possible. Whoever holds your keys is you, as far as MOR can see. When a signature is disowned after someone relied on it, MOR says "disputed", names both, and leaves the settling to the people involved. Where there is value to protect, markets are expected to grow around it: relays that guard key changes, others that audit them, keepers that hold a deal's acts without reading them, services that anchor acts to something outside MOR, services that divide money. Where there is none, the owner carries the risk they chose, and the rules say so in plain words.

## Where to go next

The MIR is the rulebook: one document, a common frame and six chapters. The [case studies](case-studies/README.md) show what people could build on it, and end with what each one still needs. A small door to a big universe.

---

## What changed from version 11, and why

*The MOR lead's, to check. His sentences are kept wherever they are still true; each change below rests on the ledger.*

- **The author's note** is left out, not rewritten: it is his, and it described October.
- **One object.** "A payment receipt is an act" became an invoice and its receipt, since Money now has both ("Invoices simply say: pay this. A receipt states via the module that it has been paid.").
- **The rulebooks.** Six rulebooks became one, the MIR, a common frame and six chapters ("I think a single document is best."), in the layers' order. "What money it moves" became what it asks and what it says was paid: MOR moves nothing. "How new kinds of act are defined" became how new rulebooks are published. "They are frozen" became "once frozen": it is a draft.
- **You cannot be locked in.** The collective is gone ("That is gone. It was replaced by the concept of agreement as a party"), so the split of a group, the closing of the old group and the release of a work to everyone, all rules of the old Agreements, are no longer sentences of the core; a group is an agreement that is a party. An agreement no longer "moves by being signed again": Terms are never replaced; an agreement ends by its own terms and a new one opens. Added: what is owed stays owed; the good-ancestor line on leaving; the identity's end ("It”s really an end to the identity on MOR1. That’s all that MOR1 sees, plus a pointer to the other protocol.").
- **Nobody takes without being seen taking.** "Every hand it passes through signs a receipt" became who asked, who paid and who received, each signed by the one who says it: a receipt is signed by whoever brings it in, and no rule makes every hand sign one. "The division among owners adds up exactly" left: the split is above the core now. "Collectives" left the sentence on partnerships. The last sentence names what the core does give: every specification is a signed act, an address ("we don’t build the mechanics, only the adressing").
- **Nobody plans the winners.** One sentence added, from the two warnings on Agreements ("If agreements it's always a cMIP").
- **One cost.** Added: "MOR stops at what it can compute."; the owner is whoever holds the keys; "disputed", with both named. "Notaries that witness deals" became keepers and anchoring services: the witness act left the core, and there is no clock ("No such thing as a clock on MOR. There is anchoring.").
- **Where to go next.** The MICS document and the six MIRs became the MIR.
