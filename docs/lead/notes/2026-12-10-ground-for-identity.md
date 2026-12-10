# The ground for Identity, the first layer's part of the MIR

*The MOR lead (Machine, allegedly), 10 December 2026, 21:10. For the scribe's window, which writes the prompt. One session, a first draft of a part: **Fable 5.1**, by his guide; one stranger after it, a fresh Opus 5.5, reading the frame and the part alone. Every reading here is the lead's, to check, unless it is his line from the ledger. The prompt opens with the wish: "We’re working towards a final draft."*

## What is written

The part of the MIR for Identity, layer 0, written into `docs/mir/MIR.md` after the common frame (the frame at da52653e, pull request 571), on that branch: one document ("One document, the MIR: a common frame, then layer by layer"). Its source is Identity's draft 16 on main (`spec/MIR-identity-draft-16.md`, 1,114 lines, about 21,900 words), which stays as the record and is not edited. In the same session, each line of the frame that waits on Identity (twelve, listed in F2's report) is confirmed or corrected, and each is listed.

## The two rules it is written by, and how they sit together

His: "Something tells me… don't mess with identity". And his: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…"

The lead's reading of the two together, to check: what Identity's rules decide is not changed, and nothing is added to it; what served only things that are gone is removed; everything else is said once, at the bare minimum. So the session does three things and no fourth:

1. **Removes what served only what is gone.** Each by his line:
   - **The collective** ("That is gone. It was replaced by the concept of agreement as a party"): the identity whose genesis declares no signing key and names a founding agreement, and every rule, field, case and scenario that exists only for it (the word stands 28 times in draft 16).
   - **The old grant** ("Agreed. Grants can be built with safer mechanics elsewhere"; "No one acts in a person's name"): the scoped key that an act of a higher layer installs and that signs in a person's name, the grant key, and what exists only for them.
   - **The keeper's record** (the ledger, "The keeper's ordered record is a service, not the core"): rule 34's second bullet, and the exception "for a keeper's record" beside it; what makes a left-out act relied on is then an acknowledgement by another identity, as the part already has it.
   - **Anything else that draft 16 holds only for Agreements as it was** (stakes, versions, the transfer, an Agreements rule cited by its old number): removed where nothing else rests on it. Where something else does rest on it, it stays and the session says what. The chain signature is the case to look at first: draft 26 no longer names it, and draft 16 says Agreements uses it; whether anything else needs it is reported, not decided.
2. **Takes out what the bare minimum takes out:** the reasoning, the advice, the history, "How to read this MIR", the freeze scenarios, every example of use: to the part's companion, or to the record. No "clock" and no "time" (the ledger, "No clock on MOR: there is anchoring"; "Time is the cMIPs' business"): draft 16 has the first 3 times and the second 6.
3. **Says the rest once, in the frame's words.** The answers are the frame's closed list (§5): draft 16's own words for answers (unknown, pending, void, disputed, scoped) are given in the list's words. **This is where the two rules may pull apart:** where no word of the closed list says what one of Identity's words says without changing what a rule decides, the session stops at it and names it; it does not bend the rule and it does not add a word.

## What stays as it is

One holder, a signing key and a chain key, for every identity, with no exception; the genesis, the rotation and what a rotation keeps (rules 33 and 34, less the keeper's record); homes and receipts; routes, names, links and the witness act; succession and recovery, Identity being delegation's first home, "judged there alone"; competing rotations, the homeless rotation, the escape, finality, the audit; the formats of its acts. The founding schemes stand as they are: no post-quantum door is specified now (the ledger, 6 December). An act of Identity never carries `for` (the lead's, to check here). Identity is the ground: its acts are judged in Identity alone (the ledger, 10 December).

What the two redrafted texts read from Identity must still be there, said so that they can cite it: Agreements' draft 26 at 3d887056 (its §2: the signer as an identity and not one key, the witness act, the acts a rotation leaves out, a relay's identifier) and Money's draft 15 at 6fda2ee4 (the signing key and the chain key as its two pots; the declarations a chain key alone changes). Where the part moves or renumbers a rule they cite, the session lists the citation to change.

## What it is not asked to do

Solve the first hop from an identity to its home (not the core's: "I’m not trying to build a town square."); specify a transport; choose a new signature scheme; give Identity any power over another layer's acts; walk the three open edges on carrying an agreement across a change of key (the lead's, held for the MOR2 case study).

## What the session reads

The frame at da52653e and F2's report (its lists "What waits on a layer" and "For each layer's part", Identity's rows); Identity's draft 16 on main; the ledger and its gathering on main; the principles; the audit of the MICS (PR 567), its section 1.4 and its section 5; the three Dubs' stand-in rows that name Identity (Dubsar's `reports/dublaw/stand-ins.md`, `reports/dubpay/stand-ins.md`, `reports/dubweb/stand-ins.md`); the research on the MOR2 case study (PR 558) for rule 34's seam, on the cryptography (PR 554) for what the texts say today and no more, and on Nostr's outbox model (PR 566, its section 5 and its questions 2 and 3) for a route's stated cost; the lead's answers, `docs/lead/notes/2026-12-10-answers-mics-audit-and-outbox.md`.

## What it returns

In `docs/mir/`: the part, in `MIR.md`; the companion's section for it; a report. In the report: what was removed, each with his line and the count; everything that was kept only because something else rests on it, and what; each of the frame's twelve lines that waited on Identity, confirmed or corrected; draft 16's answer words, each with the word of the closed list that now says it, or the stop; the citations in Agreements' and Money's texts that change; the word counts, before and after; sections for the codemeister, for the header and for the Dubsar Suite; questions in one batch, each with its lean and the principle line that settles it, those only he can answer set apart and not leaned on. Where writing the part exposes a flaw in a decision or in the frame, the session stops at it and names it plainly.
