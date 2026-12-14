# MOR in One Page

*Companion document, version 13, 14 December 2026. Not part of the core. Not yet approved. An editor's pass by the scribe, at the request of Nobody, allegedly, over version 12 (the MOR lead's redraft of version 11 against the MIR's full draft, pull request 571 at de8175e9, and the ledger to 12 December), then checked by the MOR lead against the MIR, with two corrections. No claim is new: two sentences are brought in line with the MIR, eight are reworded, two paragraphs are reshaped. Each change is listed at the foot, the lead's two corrections last. Version 12 is kept beside it, with its own list of what changed from version 11.*

*The author's note of October 2026 described where the work stood then. It is his to renew, and is not rewritten here.*

**MOR is a way for people to share, pay and agree with each other directly, where greed is legible and anyone can leave.**

## What it is for

MOR lets people publish, get paid and make deals with each other without a platform in the middle. Every step is signed by the person who takes it, every share and fee is visible to those it concerns, and nobody, MOR included, can lock anyone in.

Today, whoever runs the platform owns the relationship. It holds your audience, sets your share, keeps the only record of who was paid what, and can switch you off at any moment, keep all of it, and leave you to start again from nothing. MOR takes that position away from everyone, itself included: your name, your work, your agreements and your history belong to you, and go with you wherever you choose.

A song written by three musicians on three continents. A local news story built from a resident's photo. A delivery passed between five couriers. A lesson, a vote on a commune's budget, a game licence resold, a language taught to a machine. They look like different worlds, run by different companies with different rules. MOR is one small set of rules that carries them all.

## How it works

### One object

Everything in MOR is an **act**: a few signed bytes, from one identity, naming the act that came before it. A post is an act. An invoice is an act, and so is the receipt that says it was paid. A contract is a page of terms plus one act from each party. A new key is an act signed by a key kept offline for that day. Relays carry acts, and cannot read the private ones; clients check every one; nothing is ever edited, only signed again.

That is the whole protocol. One rulebook, the MIR, says what an act can mean, in a common frame and six chapters: who signed it (Identity); the words it carries (Text); how it is packed and carried (Envelopes); what it asks to be paid, and what it says was paid (Money); what it binds (Agreements); how new rulebooks are published (Development). Once frozen, it does not change. Everything else is written by anyone and chosen by use.

### One promise

Because everything is an act, **whatever decides something is signed by someone who answers for it.** Not a platform: there is none. Not a relay: it only carries. The party itself, or a party on the other side of the deal.

Three things follow from it, and they shaped most of MOR's decisions.

**You cannot be locked in.** Your identity is a name nobody can take away: a hash, not a key and not an account. Keys get lost or stolen; you replace them with a second key kept offline, and the name stays. The homes you choose keep the record of which key is current, but none can forge a change, and you can leave one that turns hostile.

An agreement ends the way its own terms say, and a new one opens: with another service, another partner, or on another protocol. A group is an agreement too, and takes part wherever a person can, signing the way its own terms say; one that can no longer agree ends, and its members begin again as they choose. What is still owed stays owed: an agreement cannot be ended over an unpaid debt. Leaving a name, a home or a relay needs no one's permission; leaving an agreement follows the agreement. MOR itself is built to be left for its successor: an identity can end here and say where its holder continues.

**Nobody takes without being seen taking.** MOR moves no money: it records who asked, who paid and who received, each in an act signed by the one who says it. How money is divided, between partners too, is written in signed terms, and a fee exists only inside signed terms. A harsh deal is allowed. A hidden one is not, because each line of the record is signed by a party who answers for it, and where a receiver could stay silent, the payer's proof counts too. Money arrives where the owner pointed it: at an address the owner controls, or wherever the owner's own signed declaration sends it. People can route their payments so that the developers whose work they use are paid. Every rulebook, Module, relay program and client is published as an act signed by its maker, so its use can be rewarded, publicly.

**Nobody plans the winners.** The core says what an act is; it never says how to split, rate, vote, license or rank. Those are competing rulebooks, named by their own hash, chosen per agreement, forgotten when nobody uses them. An agreement always names the rulebooks that read it: the core gives the sockets, never the deal. The core is frozen so that everything above it can evolve. Not every branch is meant to win everything: a **specialized fork** is a set of rulebooks made for one domain, music or science or news, that stays there and talks to the other forks as much as it chooses, while identities and plain text stay the same on all of them. The competition is cultural as much as technical: one grammar leaves room for different moral choices among those who build by the rulebook.

### One cost

MOR judges nothing, and that is its one cost. It stops at what it can compute: a signature, a hash, an order. It cannot tell a fair deal from a harsh one, an author from an impostor, or a careful relay from a careless one. It can only make each of them visible, and make leaving possible. Whoever holds your keys is you, as far as MOR can see. When a signature is disowned after someone relied on it, MOR says "disputed", names both, and leaves the settling to the people involved. Where there is value to protect, markets are expected to grow around it: relays that guard key changes, others that audit them, keepers that hold a deal's acts without reading them, services that anchor acts to something outside MOR, services that divide money. Where there is none, the owner carries the risk they chose, and the rules say so in plain words.

## Where to go next

The MIR is the rulebook: one document, a common frame and six chapters. The [case studies](case-studies/README.md) show what people could build on it, and end with what each one still needs. A small door to a big universe.

---

## What changed from version 12, and why

*The scribe's editor's pass, to check. No claim is added; the MOR lead's list of what changed from version 11 stands beside version 12 and is not repeated here.*

**Brought in line with the MIR (two)**

- **"The relays you choose keep the record of which key is current"** became **"The homes you choose keep the record…"** (the scribe wrote "the home", the lead's check made it plural; see below). In the MIR the record of the chain is the home's (home receipts); a relay that is not a home keeps none.
- **"…or even a service that was granted the right to do so"** became **"or wherever the owner's own signed declaration sends it"**. The grant left the core; what sends money elsewhere is the owner's own routing declaration, changed only by the owner.

**Reworded (eight), sense unchanged**

- "can switch you off at any moment keeping it all away from you, forcing you to start again from nothing" → "can switch you off at any moment, keep all of it, and leave you to start again from nothing".
- "Three things follow that influenced most of the decisions that ended up shaping MOR." → "Three things follow from it, and they shaped most of MOR's decisions."
- "An agreement is never edited. It ends the way its own terms say, and a new one opens" → "An agreement ends the way its own terms say, and a new one opens": "never edited" is already said of every act under One object.
- "Partnerships through agreements create more complex pathways for payments." cut; its sense folded into the next sentence: "How money is divided, between partners too, is written in signed terms".
- "Participants can choose to shape their payment pathways so that they reward the developers whose solutions they use." → "People can route their payments so that the developers whose work they use are paid."
- "The competition is not only technological, but also cultural. The way MOR structures its grammar allows for multiple moral choices when creating implementations that respect the rulebook." → one sentence (its ending corrected by the lead's check; see below).
- "MOR judges nothing." → "MOR judges nothing, and that is its one cost.", so the heading's word is carried into the text.
- In version 12's change list, the quotation "If agreements it’s always a cMIP" had a straight apostrophe against the ledger's; corrected in version 12 by the lead.

**Reshaped (two paragraphs), sentences kept**

- **You cannot be locked in** is split in two under the one bold lead: the identity and its homes; then agreements, groups and leaving MOR. No sentence changed but as listed above.
- **Nobody takes without being seen taking** is reordered: what MOR records; how division and fees are written; harsh allowed, hidden not; where money lands; rewarding makers. No sentence changed but as listed above.

**Not touched**: the tagline; "A small door to a big universe"; the three paragraphs of "What it is for" beyond the one sentence above; "One object"; "Nobody plans the winners" beyond its last sentence; the author's note's standing.

## The MOR lead's check, 14 December: two corrections

*Read against the MIR at de8175e9. Everything else in the scribe's pass holds.*

- **"The home you choose keeps the record… it cannot forge a change"** is written in the plural: **"The homes you choose keep the record of which key is current, but none can forge a change"**. The MIR counts on several homes of distinct operators (Identity, rule 2), and names a single home as a risk the owner carries (rule 3); the singular would teach the risky habit, and "you can leave one that turns hostile" reads true only of several.
- **"…and the rulebook admits them all"** became **"…among those who build by the rulebook"**. Version 11 limited the room for moral choices to "implementations that respect the rulebook"; "admits them all" dropped that limit and claimed more than the text can defend.
