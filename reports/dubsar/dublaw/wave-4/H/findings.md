# Lines 1 to 6: tasks, sockets, and the finding pages

*DubLaw, wave 4, session H, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing chosen. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. Agreements is not to be used bare (§0).*

## The map

The thirteen questions are draft 26's report, "For the Dubsar Suite", P11's list under "Before the header pass"; the items are quoted in the companion, "What left the core on 29 November, and where it went" (TRACED).

| Line | What it asks | Task and socket under draft 26 | Built as | Finding |
|---|---|---|---|---|
| 1. Legs and sequences (5.11.1; 42, 44, 45) | how what one agreement gives or owes reaches another; doer and receiving side | **K1**, `body`, a part | `legs-calls-part-draft-1.md` (one agreement, one level) | F1: beyond one level |
| 2. The call for reports (5.11.2) | which Terms hold a passing-on task; who is called | **K1**, `body` (the same part); the report answering it, **K7** | the legs part; `leg-report-draft-1.md` | — |
| 3. Before paying (5.11.4) | which agreements of a sequence report, to whom, from Terms alone | **K1** for each agreement; **none** for the sequence | the legs part, LC-8 | F3: no socket for the walk |
| 4. A data path beyond one leg (5.11.6) | whose consent; an outvoted member | **K3** (main) and **K7**, a power of a kind; **none** for reading | `disclosure-draft-1.md` | F4: no socket for the gate |
| 5. The buyer's leg (5.11.7; 39, 40) | payment, confirmation by default, access | **K1** (the default leg), **K7** (the confirmation); the payment, Money's | the legs part, LC-7; the leg report, LR-8 | F5: no socket for access |
| 6. The leg report's lines (17, Money's K6) | received, passed on, kept, still owed | **K7**, the lines in `content` | the leg report; its amounts DubPay's | — |

Three cMIPs, then; lines 1, 2, 3 and 5 share the legs part (one task, one socket), lines 2, 5 and 6 share the leg report (one kind). INFERRED.

## F1. Line 1 beyond one level: the receiver for an act

**What a cMIP would need.** To say who receives when what is owed reaches an agreement that names another agreement as its receiver, and so on, "until one of an agreement's own parties is reached" (the companion's item 119, 5.1.4, as it left).

**What stops it.** 5.1.4 left for Money (item 119), with `receiver` (item 91). Draft 26 still lets a party be an agreement (5.1.1) and signs it "one level" (5.1.2), but no rule says who receives in it. A K1 part reads its own Terms; reading another agreement's receiver is reading another agreement's K1 parameters, which "only that cMIP reads" (§4). TRACED.

**Lean** (INFERRED): one level, by DubPay's S7 (the legs part's LC-4); the walk is Money's payee pointer cMIP, when its redraft says "Money's payee pointer may name an agreement's root" (the ledger's *Arrived at*, 01:03–01:04).

## F3. Line 3: the walk across a sequence has no socket

**What a cMIP would need.** One answer for a sequence: from the agreement a buyer is about to pay, every agreement it reaches, each one's calls and from whom (the companion's item 163: "found from the agreement asked about by following `receiver` from agreement to agreement").

**What stops it.** "Its one question" of every task is about one act or one agreement (§6); "Nothing in one agreement's choice of cMIPs binds another agreement, and nothing is chosen for a sequence as a whole" (item 160, as it left). `receiver`, which the walk followed, left (item 91). No field of a Terms act names a cMIP for a sequence. TRACED.

**Lean** (INFERRED): no socket; a client composes. It asks LC-8 of the agreement to be paid, follows each receiving side that is an agreement (LC-4, one level), asks LC-8 of it, and so on, giving each agreement's answer apart, **as shown**, and **unchecked** where Terms are not held. That is how 5.11.4 read too ("one agreement at a time"). Not a question: draft 26 needs nothing for it, once Money's payee pointer gives the walk.

## F4. Line 4: reading beyond the leg has no socket

**What a cMIP would need.** K8's one question: "May this reader read this report, or what it states, beyond its own leg?" (item 191).

**What stops it.** K8 left (item 191: "If it is truly the same thing twice, it is not required."), to the MICS's block, which is not written. Reading leaves no act, so no grammar rule of draft 26 can answer it; consent can be (it is signed). TRACED.

**Lean** (INFERRED): consent by `disclosure-draft-1.md` (a power of a kind); the gate the MICS's (`stand-ins/data-path-gate.md`), keeping DS-5: a buyer's data goes beyond her leg only by her own act.

## F5. Line 5: what access follows

**What a cMIP would need.** After the confirmation, "access to what was bought. What that is, and who gives it, is said by the Terms the payment names and their cMIPs" (item 166).

**What stops it.** Nothing in Agreements reads access: a key delivery is Envelopes' (V5), what was bought is K1's words (`stand-in: words of sale`, DubPay's S14), and whether it was given is the open-obligation part's `delivery` entry (wave one, E). No task of §6 is "access". TRACED.

**Lean** (INFERRED): no new cMIP: the K1 cMIP carrying the words of sale and the open-obligation part answers it; this wave writes only the confirmation (LR-8) that comes before.

## Not built, and why

- **A sequence-wide cMIP** (F3) and **a data-reading cMIP** (F4): no socket.
- **The receiver**: Money's (DubPay's S6, S7).
- **The payment and its settlement**: Money's (DubPay's S4, S5): the leg report reads a settlement by its `fulfils` and nothing more.
