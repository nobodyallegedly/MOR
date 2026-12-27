# What stands now

*Kept by the MOR lead (Machine, allegedly), begun 29 November 2026, brought up to date 27 December 2026. One line per decision, in its current form, with the ledger heading it rests on (`docs/decisions.md`, where his words are quoted whole). No history and no withdrawn readings: those stay in the ledger. The gathering is the lead's, to check; where a line and the ledger differ, the ledger stands. Read with `docs/lead/principles.md`.*

**The wish, from 10 December 2026:** "We’re working towards a final draft." Everything from the stints before it carries over (the ledger, "Current wish").

## The rewrite, and after it (17 to 27 December)

- **The MIR is rewritten from the frame, not edited.** Each chapter written fresh by a session that never opens the current chapter or the old drafts, from the frame, the ledger and the byte formats; compared twice against the approved text of 14 December, which stands unless a decision dropped it; one stranger; a script check; frame first, then Identity, Text, Envelopes, Money, Agreements, Development. The current `docs/mir/MIR.md` stays until the new text replaces it whole, on his word. ("The MIR is rewritten from the frame, not edited; the lead's seat leaves Fable 5.2".)
- **The lead's seat does not run on Fable 5.2.** ("If the model does not follow instructions I rather not use it."; the same entry.) The whole rewrite was executed by Fable 5.1 on high; compares and strangers on fresh Opus 5.5. (The same entry, 22 December.)
- **The warnings stand at Agreements' head only,** in the MIR's own voice; the frame carries none; every prompt still opens with them. (The same entry.)
- **Some of his recorded sentences are him working out a word, not rules:** "a task is a socket", "agreement" for Terms; "don't mess with identity" was said of one exchange and is no standing rule over Identity. A session treats a line of his as a rule only where the exchange shows a proposal and his agreement, or his instruction. (The same entry.)
- **Identity was written fresh, as everything else;** what it needed was the removal of what remained from when it housed collectives. (The same entry.)
- **Anchoring is defined in the frame:** an act pointing to a record outside MOR, to state that the act existed at that point in time; time is the record's, never MOR's. Any act can be anchored; only Agreements reads an anchoring, through task 11 and the Terms' `anchoring`, which names the record; how an act is anchored and how the proof is held is the anchoring cMIP's. Nothing of "a Statement anchors" was decided. ("Order inside a chain and across chains; the anchoring is defined in the frame"; "“Anchoring” is the pointing; what is pointed at is the record".)
- **The identity's keys are fully specified:** scheme 1 (Schnorr over secp256k1, BIP-340) for the signing key; scheme 2 (SLH-DSA-SHA2-128s, FIPS 205) for the chain key; scheme 3 named and not given, never reused; no scheme by fingerprint for an identity's keys; a post-quantum signing scheme is MOR2's, identities moving to it by transfer ("MOR2 it is. I mean, the true objective is MOR3"); universal identity outweighs the door of F54, which closes for identity keys; the cost accepted: about 46 seconds to sign a rotation on a microcontroller, under a second on a phone. ("The chain key is post-quantum: a decision made, written in the paper, and lost on the way to the text".)
- **"The baker's rights" is the wrong word:** the core gives a trace, not a right; "holds from the baker" where a text needs it; no act confers a right and none is added. ("“The baker's rights” is the wrong word: the core gives a trace, not a right".)
- **The frame's §2 sentence on stops is reworded** ("What ends an act of a layer, where anything does, is that layer's part: no layer above ends an act below it."); Anthropic's cryptography notes of 22 December are open research and nothing more. ("His whole read begins: “each stop lives where its act lives” is reworded".)
- **The structural redraft runs in focused passes, before his read.** He will very likely never read the full text: he tests it through channels and judges the opening and the structure after the passes; the lead's and the scribe's windows run at max. ("The structural redraft runs in focused passes, before his read; he judges the opening and the structure, through channels".)

## Agreements

Text: the Agreements chapter of the MIR (`docs/mir/MIR.md`; the rewrite in `docs/mir/next/`). Draft 26 (pull request 292) was its last separate draft, in November.

- **A language, not a rule book;** every answer about what an agreement does is a cMIP's; never used bare. ("Who am I to decide?"; "Remove what humanizing added"; his 15:41, "ingrdients for cMIPs that is it", in "Obligations end, agreements dissolve"; "DubLaw's six, wave four".)
- **No versions, no updates.** Any change is a new agreement whose first act may carry a closing pointer: the old one is no longer valid, and it once existed. ("Nothing is updated: new acts"; "No versions: the chain guards the end and forces knots"; "The closing pointer: no longer valid, and it once existed".)
- **The closing pointer** closes the old agreement only where its signatures meet the old one's ending condition; its signers are the parties the new Terms name, never a filling (to write: DubLaw's 1). ("Ending the old agreement is an act on its chain".)
- **Dissolved or not dissolved;** obligations met or not met; not dissolved while an open obligation is not met; new obligations open through unknown-party spots until the spot's conditions apply. (To write.) ("Obligations end, agreements dissolve".)
- **The ending condition** (K4) says what dissolves the agreement: signatures, a clock, anything the bytes can check; empty, every known party; the parties' own condition replaces the default. ("The ending condition"; "DubLaw's six, wave four".)
- **Anchoring, no clock:** MOR has no clock; an act is anchored, through the anchoring task and the Module it names. An act that names an anchoring is anchored to it; Terms that state one are provisional until anchored; an agreement on one dissolves on it, its ending acts counting only once anchored, the anchoring ordering them, no fork. Every mention of "clock" leaves the texts (to write). ("No clock on MOR: there is anchoring"; "An act that names a clock is anchored to it"; "DubLaw's six, wave four".)
- **A fork** is two competing attempts to dissolve, neither proven first; whichever is proven first, respecting all signatures and conditions, is the official one; a signer's own line forks whatever orders it. ("A fork is a fork"; "DubLaw's six, wave four".)
- **The keeper** is a relay, the stated where: an act counts where it is there; no ordered list in the core; how many keepers count is K9's, all by default. ("A keeper is a relay: lodge, relay, fetch"; "Keepers: cross verification by default, a socket to lift it"; "The keeper's ordered record is a service, not the core", with his 08:36 on the stated where.)
- **Absence** is answered "as far as I can see", naming how many keepers. ("“As far as I can see” is the honest answer".)
- **Two classes, two protections:** the unknown party by the principle; the known parties by their signatures or the scheme they agreed to. ("No dissolving with open obligations to unknown parties"; "A filling gives no power".)
- **A buyer named as a signer** is a partner. ("A buyer named as a signer is a partner".)
- **Publishing the Terms** is the publisher's assent. ("Publishing the Terms is the publisher's assent".)
- **Valid** is the one word for every check, naming the cMIP it was checked under; no pin, no "in force". ("Valid, for the whole of Agreements"; "No pin, no “in force” in the core".)
- **Who may contest:** a known party, or one whose filling the spot's cMIP answers valid; what it does is the cMIPs'. ("Who may contest".)
- **The price:** Terms that need money carry it in Money's terms and point to Money's sockets (the pointer to write, with Money). ("Terms carry the price, in Money's terms".)
- **No succession of a party;** a change of who they are is renew or exit. ("A change of who they are: renew or exit".)
- **Gone to cMIPs:** §5.11, shares and how they move, collectives, referrals, vows. ("§5.11 goes"; "Shares and how they move are the cMIPs'"; "The header's lines, one by one".)

Waiting: the codemeister's re-signing on 3d887056 and its small session; one word in 5.8.3 at the next pass; "time" leaving with "clock" ("Time is the cMIPs' business").

## The header

Text: the frame's §7 and each chapter's header lines in the MIR; in the rewrite's structure pass, the template moves to an appendix of the frame. The separate header drafts (pull request 433) were November's.

- **The client's, never the verifier's;** "cannot lie on these". ("The header is the client's".)
- **Text first;** every act points to it, "find my human form here"; the text holds the elements of every act it is used for. ("The header: text first".)
- **A line only for what a person needs to decide,** translated from bytes; no title, no authors, no recipient, no payer, no referral. ("The header's test: what is needed to decide"; "The header's lines, one by one"; "No authors line".)
- **A mismatch** is the client's call. ("A mismatch is the client's call".)
- **Every act links to a text,** directly or indirectly; Identity and Text need none. ("Every act links to a text"; "Identity and Text need no text link".)

## Money

Text: the Money chapter of the MIR (`docs/mir/MIR.md`; the rewrite in `docs/mir/next/`), descended from draft 15 (pull request 509). Its byte format is the codemeister's, after the merge.

- **What defines Money:** a debt is created with the debtor's signature; ended by a rail's proof, the creditor's cancellation, or a meeting of debts. ("What defines Money".)
- **Recentred on the debt;** everything money used to do is built on that mechanism, above the core. ("Money, recentred on the debt".)
- **Invoices and receipts:** three statements on any rail: the invoice ("pay this"), the receipt (the rail's confirmation brought into MOR, matching an invoice or not) and the invoice end (closing an invoice, pointing at the receipt that settled it, or a cancellation without a transaction); an invoice is settled or not; the obligation sits in the agreement layer, whose conditions say how an invoice ends; an invoice alone binds nobody. (To write.) ("Invoices and receipts", which reads last night's "Credit and debt" in these labels.)
- **Parts of a debt are several debts;** Money does no sums: a debt is met or not met whole, and a debt paid in parts is several debts through an agreement. ("Parts of a debt are several debts".)
- **The two pots stay,** each changed by its own key; what goes where is the user's, by a cMIP. ("The header's lines, one by one", a vault's limits.)
- **The receiver** moved to Money, as the payee pointer; a payment names the Terms it read. **Control is gone:** no socket, act or field is added for it; the core has the ingredients that rebuild it, powers in the Terms; how a collective is assembled is left to those who build one. Draft 26's §6 already gives every cMIP the acts held, only the spot's being fenced (5.10.2): a line for the companion, no rule (the lead's note of 8 December, withdrawing its "to make plain"). ("`receiver` and Control move to Money"; "Control is gone; the core has what rebuilds it".)
- **No referral field, no purchase version.** ("The header's lines, one by one".)

## Development

Text: the Development chapter of the MIR (`docs/mir/MIR.md`; the rewrite in `docs/mir/next/`).

- **A specification is a Text act,** named by its id. ("A specification is a Text act, named by its id".)
- **A cMIP's header lines:** its fingerprint, which is its MOR name, and every task it uses; its fee. ("The header's lines, one by one".)
- **Transport:** a shared language for relays to define their own; a relay program and a relay are two things; the running relay's service is Agreements'; a relay program's statement is a specification with its Text act. ("A shared language for transport, defined by the relays".)

## How the texts are written now

- **Identity:** the chain signature leaves; the vault stands, changed only with the chain key, by a rotation. Where the two keys are introduced, the text says there are two so that they can be kept separately, for safety; the chain key is single use and has no place in a client. ("The chain signature leaves Identity; the vault stands"; "Why two keys; a client is published; what a thief signed and another relied on".)
- **A client is published** and seen by the network, as a relay program is: the publishing only; tags are for communities to build above. To write, at Development's part. (The second entry.)
- **No simulated run with a compromised client:** "Trying to make MOR1 perfect will slow MOR down." (The second entry.)
- **Specs, included commentary, additional commentary:** the MIR holds specs and included commentary, marked; included commentary is commentary aimed at ensuring the core is used properly; the rest is in a separate document. ("Specs, included commentary, additional commentary".) It does not repeat what the specs say, and the MIR is no tutorial: it is needed only where the specs could mislead someone into building a solution in one place when the protocol already has another way. ("Envelopes' three: a reply's delivery, the layer's name, what a locked bake shows; and when commentary is included".)
- **Disowning stays in Identity; relying moves to Agreements,** the only layer that needs it: only a party who interacted with the act in a meaningful way may rely; an act disowned and relied on is disputed, for humans to solve; the dispute is the agreement's and all that follows it. Money needs no reliance. To design and write. ("Disowning stays in Identity; relying moves to Agreements".)
- **"Disputed"** joins the closed list of answers, for Agreements only. **Succession retires from Identity:** inheritance among people is an agreement under an inheritance cMIP; leaving for another protocol is an end: by the chain key, the identity ends on MOR 1, one way, with a pointer to the other protocol; a transfer naming MOR is refused; the pointer while alive is a link ("The transfer is an end, one way; the pointer while alive is a link"). **The witness act leaves Identity.** To write. (""Disputed" joins the answers; succession retires from Identity; leaving for another protocol is a transfer".)
- **Envelopes is the layer; the envelope is the packet of bytes.** A reply's delivery is transport, not decided by the core. (The same entry.)
- **An agreement is a party wherever a party can be:** named in the Terms, filling a spot, or authoring Terms. `for` is one field: Agreements' acts take the frame's common one; the move is the codemeister's. ("An agreement is a party wherever a party can be: it may fill a spot, and author Terms".)
- **The rule on a disputed act** (the MIR, Agreements, 5.12.10): stands as written, with one change: where the ending condition is met and an obligation is disputed, whether the agreement is dissolved is disputed, not "not dissolved"; every disputed answer names who disowned and who relied. ("The rule on a disputed act; a dispute does not lock an agreement, it is named".)
- **MOR stops at what it can compute.** A payment to a pointer its owner later disowned is an unsettled dispute: Money states both facts and decides nothing; under an agreement the obligation is disputed; humans settle it, and a contest may follow. **Conversion** is an agreement built above Money and leaves the core's tasks. ("MOR stops at what it can compute: a payment to a disowned pointer is an unsettled dispute; conversion is an agreement above Money".)
- **One document, the MIR** (MOR Inscribed Rules): a common frame, what the MICS were, then layer by layer, Identity first; a layer's part is called by its layer; "MICS" retires. ("One document, the MIR: a common frame, then layer by layer".)
- **A redraft, not an edit;** experimenting is over; the texts are written starting from Identity, layer by layer. The MICS is written anew on the audit's map (PR 567); version 37 is the record. ("Ready to truly write: a redraft, the bare minimum, layer by layer from Identity".)
- **The bare minimum:** only the sockets matter, and all that goes with them in answers and format, with room for what he might have forgotten; how the blocks are used is for Dubsar's documents. (The same entry.)
- **Six layers by count,** 0 to 5. Identity is the ground, judged alone; the direction holds among the four that stack (Text, Envelopes, Money, Agreements); Development is read by all and judges no other layer's act. ("The frame's first draft: the report block leaves; the ground, the four and the free electron".)
- **The report block leaves the core;** a cMIP's, on Dubsar's list. "Knot", "pointer", "statement", "root" stay. (The same entry.)
- **The MIR, final draft, on main** (`docs/mir/MIR.md`; sha256 eb18dae5… since the sweep's S2; 2,233 lines, 59,052 words), the text the one merge replaces. The rewrite stands beside it in `docs/mir/next/` (sha256 2a6d3bd5… at 22 December), under the structural passes. ("The MIR's final draft is merged: it is the draft the work goes on from"; and above.)
- **Six layers,** Identity layer 0, Development the last. **The collective is gone from Identity,** replaced by an agreement as a party. ("Six layers; the collective is gone from Identity".)
- **Words:** "the delegate" and "delegating", not "agent" or "hand their voice"; a cMIP "checks", "judge" being kept for humans; "mandate", "verdict", "pair", "act type", "the keepers' socket", "relied on, set aside", `anchoring` and "as anchored" stay. ("The core's words: the delegate, delegating, checks".)
- **No time:** "time" leaves the texts with "clock"; the core keeps three guarantees about the anchoring; what a moment is, is the cMIP's. ("Time is the cMIPs' business".)
- **Not a town square:** the first hop is not the core's; transport is not specified, only how to specify it. ("Not a town square: the first hop is not the core's".)
- **Money, small:** an invoice's `serves` names the act of Agreements that makes it due; a rail that splits is Module business. ("The invoice's `serves` is widened; a rail that splits is Module business".)

## Envelopes, Identity, Text, the frame

Text: the chapters and the frame of the MIR (`docs/mir/MIR.md`; the rewrite in `docs/mir/next/`); "MICS" retired on 10 December.

- **Envelopes:** the envelope follows its text and points to it (a new field); the vow leaves. ("The envelope follows its text"; "The header's lines, one by one".)
- **The MICS:** the header's form; the three verbs, lodge, relay, fetch; the direction of the relationship: `for` on any act, naming an agreement (only agreements are acted for; a mandate is an agreement), and a layer judging only by its own rules and those below it, answering "shown" of what rests above. (To write.) No one acts in a person's name: a person's acts are signed by their own keys. ("The direction of the relationship"; "Only agreements are acted for; one field, `for`"; "No one acts in a person's name".)
- **Identity:** delegation has two homes: Identity, over the identity itself, judged there alone; Agreements, for acting in another's name everywhere else. ("Delegation's two homes; don't mess with identity".) "Don't mess with identity" itself was said of that one exchange and is no standing rule (17 December, above).
- **Cryptography:** superseded on 18 to 20 December by the fully specified keys (above): the chain key is post-quantum now; the post-quantum signing scheme is MOR2's, looked at in the MOR2 case study.
- **The MOR2 case study:** draft 5 is written once the redraft of the MICS and the MIRs is done. The rehearsal of the door is Dubsar's, to inform MOR, when the work reaches it. ("The door's rehearsal is Dubsar's, to inform MOR; the case study's draft 5 waits for the redraft".)

## How the work runs

- **Questions:** windows to the lead in batches; to him one at a time, only what his principles cannot answer. ("Questions in batches; one at a time is for him".)
- **Research, audits included,** go through the research window. ("An audit is research".)
- **His warning** opens every prompt that touches Agreements. ("“Not to be used bare”, bigger in the prompts".)
- **Models:** superseded on 17 and 27 December (above): the lead's seat does not run on Fable 5.2; writing sessions on Fable 5.1, compares and strangers on fresh Opus 5.5; the lead's and the scribe's windows at max.
- **Pace (the lead's proposal, to check):** one pass per text per day, answers gathered in between; reports and questions reach the lead, not acknowledgements.
- **Dubsar** explores cMIP frameworks. ("Dubsar for cMIP frameworks".)
