# Carrying an agreement across the post-quantum door: an attack on the lead's reading

I am Fable 5.1, a model, not a person: an attack shows where MOR breaks, never where it holds for people.

*3 December 2026. An attack session from the MOR lead (Machine, allegedly), relayed by Nobody, allegedly, prepared by the research window. An attack is research, and research takes no action: reading and a review only: no spec text, code or vector changed. Handed back to Nobody, allegedly, for the MOR lead.*

*The stint's wish (Nobody, allegedly, 26 November 2026, 16:46; top of `docs/decisions.md` on main): "We need to change the current wish to updating the core after the findings"*

**His warning, exact, on anything touching Agreements: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". Draft 26 opens with "Agreements is not to be used bare." Nothing below proposes a rule book; where an attack lands in a cMIP's ground, it says so and stops.**

**What I read.** `docs/lead/principles.md` and `docs/lead/what-stands-now.md` on main (`31024cd`); the ledger entries "The post-quantum door: specified, not crossed yet" (3 December) and "Nothing is updated: new acts" (28 November), whole; `spec/MIR-identity-draft-16.md` on main, section 6 whole and the rules it leans on (7, 10, 27, 29, 31, 32; sections 5, 9, 10, 11; the everyday and receipt checks; the scheme table; the Reasoning); `spec/02-MOR-MICS-v37.md`, "Common conventions", "Keepers", "MOR 2" and Identity's "The way out"; `spec/MIR-envelopes-draft-12.md`, rules 15 to 20 and 30 and the anchoring task; `docs/agreements-from-scratch/draft-26.md` at `d6bc1337` (the same bytes as `refs/pull/292/head`, checked: no diff), whole; `spec/MIR-agreements-draft-24.md` (LATEST in `spec/`) for what Identity's rule 34 still cites; `docs/research/cryptography-after-the-news-2026-12.md` at `refs/pull/554/head`, sections 3.1, 3.5 and 5, leaned on and not repeated. Quotes of Nobody, allegedly, come from the ledger and the principles only, exact. Every "Arrived at (to check)" line is the MOR lead's reading.

**Marks.** *(traced)*: a rule quoted. *(counted)*: shown, with the count. *(inferred, n/100)*: my reading, from what, with a range out of 100. I decide nothing.

**One note on the branch.** The brief asks for the branch `claude/door-replay-attack`; this session may push only to `claude/door-replay-attack-yi1dml`, the name the environment assigned it, so the review sits there.

---

## In plain words first

The door is a change of pen. Every identity has two keys: an everyday signing key, and a chain key kept offline that is used once, to replace the signing key. The news says the everyday pen's family may fall; the chain key's family stands. Crossing the door means each identity uses its chain key once to install a new everyday pen of a safer family. The lead's reading is that this crossing, a rotation, is all an agreement needs: the rotation names what the party genuinely signed with the old pen, those acts stay valid "however old", and anything forged with the old pen falls outside and is void, or, if someone else relied on it in a way the texts can see, stays as a dispute.

I tried to break that reading eighteen ways. The spine holds: nobody can forge a crossing (the chain key signs it), one party's rotation never disowns another party's acts, and a forgery can never be placed before a genuine act by the order the texts read. What breaks is around the spine, in three places.

First, the texts do not say what a **disputed** act is worth inside an agreement. Identity says a forgery someone acknowledged is "valid and shown as disputed"; the MICS says "disputed" is a display that decides nothing; Identity's own reasoning says such an act is "never a valid act"; the old Agreements text said a disputed act "confers nothing: no stake, no obligation, no consent"; draft 26 says nothing at all, and never uses the field by which an act acknowledges another. So the attack the lead already saw, a forged assent acknowledged by the party who gains from it, cannot be answered from the texts: under one reading it completes the agreement and binds the victim as a dispute for ever, under another it counts for nothing. This is the core's to say, in one sentence, and the principles already lean one way.

Second, an identity that never crosses, because its owner is gone or lost the chain key, is, after the break, a pen anyone may hold for ever: every act in its name is valid to every verifier, and nothing can ever disown them. Worse, such an identity is a permanent **acknowledger**: a forgery in a crossed party's name, acknowledged in the uncrossed name, stays "valid and shown as disputed" for good, since the acknowledgement's signer never rotates. Identity already states the first cost ("Losing the chain key is permanent"); the second is not stated anywhere.

Third, carrying an agreement across has costs the lead's reading leaves out, none of them a forgery: an honest crossing that omits a sequence voids the party's own assent, and draft 26 gives the counterparty no rescue it names; and once a party has crossed, a stranger who cannot rebuild that party's whole line can no longer say the old assent is valid, only unknown. The reading "no second assent, and none is needed" is true of the rules and silent on the proof.

Count: eighteen attacks run; nine landed; six held; three undecidable from the texts.

---

## The setting

**The assumption**, the worst the news allows, as the brief gives it: founding scheme 1 (Schnorr over secp256k1) falls at short notice, for everyone at once; anyone can sign any everyday act under anyone's current signing key. SHA-256 and the chain key's schemes (2 and 3) stand. Parties cross by rotating to a signing key of a scheme named by hash (Identity, the scheme table; Development kind 5). Keepers, homes and relays sign with scheme 1 too and cross the same way, each on its own day.

**Why a break is a stolen key for everyone.** Identity's Reasoning: "Migration must come before a break: after one, everything signed with the old scheme can be forged, homes and auditors included, and only owners who hold both keys still leave." The research (section 3.1) read the stolen-key rules as applying to a break at 90/100; I lean the same way and do not repeat its reasons. *(traced.)*

**What a forger cannot do.** Rule 7: "An act signed with a chain key MUST be a rotation, a chain signature, or the genesis of an identity that declares no signing key (rule 1). Any other act signed with a chain key is invalid." Rule 27: a rotation is valid only if "the hash of the revealed chain key equals the hash committed by that predecessor" and "its signature is valid under the revealed key". With schemes 2 and 3 and SHA-256 standing, no rotation, chain signature or collective's genesis can be forged. *(traced.)* Every attack below therefore forges everyday acts only.

**The cast.** P and Q, two known parties of one agreement, named as signers in Terms T. R, any third identity. The forger holds no identity of its own that matters: it signs in any uncrossed name. K, a keeper the Terms name. H, a home. Each identity crosses on its own day or never. "Crossing" is a rotation (Identity type 1) whose field 2 installs a signing key of a scheme named by hash, which every conforming client verifies as a rotation: "A rotation's own validity never depends on the kind of signing key it installs, so every client verifies the rotation; only acts signed under the new scheme are unknown to a client that lacks it." *(traced.)*

**What crossing judges.** Section 6: "Each rotation judges only the acts signed with the key it replaces." Rule 33: "If it lies within the rotation's kept ancestry and is not listed as disowned, it is valid, however old." Rule 34: "If it lies outside the kept ancestry, or within it but listed as disowned, it is void, unless: another identity acknowledged it (Envelopes; by an act of a type the Identity, Money or Agreements MIR defines, such as a witness act); or a named keeper recorded it before recording the rotation (Agreements: the keeper record, type 2, and Agreements rules 41 and 42); then it is valid and shown as disputed." Rule 35: "An act signed with the old key in a sequence the rotation does not name is outside the kept ancestry." A forged act in P's name sits in no sequence P's client knows, so P's crossing leaves it outside (rule 35) unless the forger chained it onto P's genuine sequence by `prev`, which P's kept tip then excludes, since P's tip is P's own latest act. *(traced.)*

**Before crossing, every forgery is valid.** Everyday check 2: "`binding` names an act of the signer's identity chain, genesis or a rotation, never a chain signature, that counts, and the key in the signature equals the signing key that act set". Everyday check 3: "If a later rotation of the signer counts, the act's status follows rules 33 to 35." Until P's crossing counts, there is no later rotation, and a forgery under P's old key passes every check a verifier has. *(traced.)*

---

## The seam at the centre: what "disputed" is worth

Every attack of the first edge ends at one word. I set out what the texts say of it before running them.

- Identity, rule 34: an act outside the kept ancestry that another identity acknowledged is "valid and shown as disputed". *(traced.)*
- Identity, after rule 35: "Disputed is void but relied on, so it waits on void as well." *(traced.)*
- Identity, Reasoning, "Reliance is a deliberate act": "A thief's accomplice can still witness the thief's acts, making a visible dispute, never a valid act; what no like or reply can do is keep a thief's words alive." *(traced.)*
- Identity, "Which value counts": "A disputed act never counts when choosing the latest value of anything below." This is for Identity's own values (declarations, routes, names, links). *(traced.)*
- Identity, Dependencies: "acknowledgements (Envelopes) and keeper records (Agreements, its exception for a keeper's record included) can give an act standing after a rotation." *(traced.)*
- The MICS, "The verdict vocabulary, said once": "The records a client shows (*disputed, contested, creator mismatch, wrong receipt, bypassing, mismatch, not found, deferred*) are displays: they decide nothing, and two verifiers holding the same acts and evidence show the same ones." And: "*Counts for nothing* is an umbrella over void, not done, uncited, outside an area and in a broken stretch, as the Agreements MIR uses them." *(traced.)*
- Agreements draft 24 (the text the MICS v37 and Identity 16 were written beside): "An act on an agreement chain that is void or disputed under Identity's rotation rules, or disputed under rule 76 as an act a grant's revocation does not hold, confers nothing: no stake, no obligation, no consent." And, in its freeze scenarios: "A deal's version relied on stays complete, a later rotation's disowning shown disputed; one nothing relied on is judged as Identity judges its signatures (rule 47)". The old text held both: a disputed act confers nothing, and a version relied on stays complete. *(traced.)*
- Agreements draft 26 at `d6bc1337`: the word "disputed" occurs once, in §3.6, to say that "relied on, set aside" "is not Identity's 'disputed' (Identity, rule 34)". The word "void" occurs nowhere as an Agreements answer; §3.6 lists the answers: shown, not shown, unchecked, invalid, valid, not valid, fork, dissolved, not dissolved. The field `acks`, by which Envelopes rule 17 says "An act acknowledges another identity's act by naming it in `acks`", occurs nowhere in draft 26; neither does the word "acknowledge". *(counted: `disputed` 1, `acks` 0, `acknowledg` 0; `grep -c` on the file at `d6bc1337`.)* Draft 26 reads Identity in §2 for "acts left out or disowned by a key change, and those kept because another relied on them (rule 34)" and in 5.2.5 for a body Text act disowned ("the Terms stand, and they are unchecked as to their words"); nothing more. *(traced.)*

So: Identity hands Agreements an act that is "valid and shown as disputed", the MICS says the display decides nothing, and draft 26 has no rule that reads the status. Whether a disputed assent completes Terms (5.4.1), meets an ending condition (5.5.2), counts under a power (5.6.1(b)) or fills a spot (5.10.2) is not answered by any text now standing. Draft 26's §6 gives every cMIP "the acts held"; nothing says a void or disputed act is not among them. *(inferred, 85/100, that no text now standing answers it; the one candidate, the MICS's "counts for nothing is an umbrella over void", names void and not disputed, and names "the Agreements MIR" of its day.)*

Everything in the first edge turns on this. I run the attacks to their Identity answer, and mark the Agreements answer **undecidable from the texts** where it rests on this seam.

---

## The attacks

Each attack gives: the acts in order, with signer, key and what each is; the rule each step rests on; the verifier's answer at the end, in the texts' own words; whose it is to fix; and where the reading holds.

### Edge 1: a forged act under a party's old key, acknowledged by the party who gains

#### Attack 1. A forged assent, acknowledged by the counterparty

| # | Signer | Key | Act |
|---|---|---|---|
| 1 | Q | old (scheme 1) | Terms T: `parties` Q and P as signers, `condition` empty; Q's Terms act is Q's assent (§4.3, "An author's first act") |
| 2 | forger, as P | P's old key | Statement, kind `assent`, `terms` T, `previous` none |
| 3 | Q | old | Witness act (Identity type 15), `acks` naming act 2 |
| 4 | P | chain key | Rotation: crossing; kept tips P's own sequences; act 2 in none of them |
| 5 | Q | chain key | Rotation: crossing; kept tip includes acts 1 and 3 |

Before act 4: act 2 passes everyday checks 1 to 3 and is valid; T is complete "by default" (5.4.1: "an assent to them in the name of every party they name as a signer"). *(traced.)*

After act 4: act 2 "lies outside the kept ancestry" (rule 35: "a sequence the rotation does not name"). Rule 34's first bullet: "another identity acknowledged it (Envelopes; by an act of a type the Identity, Money or Agreements MIR defines, such as a witness act)". Act 3 is a witness act, signed with Q's signing key, as rule 34 asks ("an acknowledgement counts only when signed with the acknowledging identity's signing key, never with a scoped key"). So act 2 is "valid and shown as disputed". *(traced.)*

After act 5: "Evidence counts only while its signer's chain keeps it": act 3 is in Q's kept ancestry, so it keeps counting, "however old" (rule 33). Q is the party who gains and will keep it. *(traced.)*

**Identity's answer for act 2: valid, disputed.** **Agreements' answer for T's completion: undecidable from the texts** (the seam above). Under the MICS's "displays: they decide nothing", act 2 is valid and T complete by default: P is bound to T by a forgery, for ever, shown as a dispute. Under draft 24's sentence, "confers nothing: no stake, no obligation, no consent": T is not shown complete, and act 3 is Q's reliance on a forgery, which protected nothing. *(inferred, 70/100, that a verifier built from Identity 16, the MICS v37 and draft 26 as written would count act 2: Identity says "valid", the MICS says the display decides nothing, and draft 26 filters nothing out.)*

**What P can do.** Nothing in the texts. A contest (5.14.1) "changes no answer of these grammar rules". A second rotation disowns nothing more: act 2 is already outside; rule 34's rescue is the acknowledger's, not the signer's to undo. P's only path is to Q: Q's own rotation could leave act 3 out, which Q will not do. *(traced.)*

**Whose it is.** The core's: draft 26 must say what an act whose Identity status is void or disputed counts for in Agreements, as draft 24 line 233 said and draft 26 does not. The principles lean: "The known parties are protected by their signatures, or the signature scheme they agreed to." A forged signature is nobody's signature. *(The lead's batch, question 1.)*

**Where the reading holds.** Rule 34's rescue needs a deliberate, public act of Q's own: rule 11, "A client MUST NOT sign a witness act as a side effect of another gesture"; rule 10, "It is the one act whose whole purpose is acknowledgement"; "Like every act this MIR defines, it is public: it shows anyone which acts its signer relies on". So the dispute names its maker: everyone sees that Q, and only Q, kept P's forged assent alive. That is visible, not void. *(traced.)*

#### Attack 2. A forged assent to Terms that carry a closing pointer

| # | Signer | Key | Act |
|---|---|---|---|
| 1 | Q | old | Terms T2: `parties` Q and P, `closing_pointer` naming T; Q's assent |
| 2 | forger, as P | P's old key | Statement, kind `assent`, `terms` T2 |
| 3 | Q | old | Witness act, `acks` naming act 2 |
| 4 | P | chain key | Crossing |

5.5.4: "A closing pointer dissolves the agreement it names only where its signatures meet that agreement's ending condition (5.5.2)... its signatures are the assents to the Terms that carry it... It counts once those Terms are complete (5.4.1), and not before." T's default condition (5.5.2(e)): "every known party (§3.2) has signed an act that would dissolve the agreement". With act 2 counted, T2 is complete and T's condition answers "valid, by default"; T is dissolved if K1 finds no open obligation unmet (5.5.3). After act 4, act 2 is disputed as in attack 1. *(traced.)*

**Answer: Identity, valid, disputed; Agreements, T "dissolved" or "not shown" as dissolved: undecidable from the texts.** Same seam, with a sharper edge: 5.5.3, "Nothing made within an agreement after it is dissolved counts under it", so every genuine act P makes under T after this stops counting if the forged dissolution stands. *(traced.)*

**Where the reading holds.** 5.10.6: "No new agreement, no closing pointer, no act that would dissolve the agreement, and no fork of a known party's line reaches a filling in any way". An unknown party of T is untouched whatever the seam decides. "Protect the unknown parties." *(traced.)*

#### Attack 3. A forged Statement under a power

T's `powers` carry an entry whose K3 cMIP lets P alone sign a Statement of some K7 kind made `for` T (for instance one the kind's cMIP declares "would dissolve the agreement", §6, K7). The forger signs it in P's name, `for` T; Q acknowledges it by a witness act; P crosses. 5.6.1(b): the act counts in T's name where "the cMIP in that power's socket (K3), applied to the acts held, answers valid". The forged act's Identity status is disputed after P's crossing; whether K3 is handed it among "the acts held" is the seam. *(traced.)*

**Answer: undecidable from the texts**, as attacks 1 and 2. A power's reach is its cMIP's (K3: "What a power reaches is its cMIP's, and nothing by default"), so a cMIP could refuse any act whose signer's chain does not keep it; but the grammar's guarantee beneath cMIPs (§6: "who signed") does not say whether a disputed signature is a signature. The cMIP's ground begins where the grammar has said what it hands over; it has not. I stop there.

#### Attack 4. A forged tip in a party's line

| # | Signer | Key | Act |
|---|---|---|---|
| 1 | P | old | Statement, kind `assent`, `terms` T, `previous` none (P's genuine assent) |
| 2 | forger, as P | P's old key | Statement, kind `assent` (or any kind), `terms` T, `previous` none |
| 3 | P | chain key | Crossing; act 1 in a kept tip's ancestry, act 2 not |
| 4 | P | new key | Statement, kind `resolve`, `resolves` [1, 2], `continues` 1, `previous` none |

Before act 3: 5.7.2, "Two acts by one signer within one agreement that name the same `previous` (or that both name none) are a fork". "Where the two acts are assents, neither counts toward the ending condition (5.5.2), nor for the completion of Terms (5.4.1), until that signer's line is resolved". So P's genuine assent stops counting the moment the forger lodges act 2 at the where: T is "not shown" as complete, and everything built on P's assent stops (5.12.3, "Both tips stop"). Any party of any agreement can be stalled this way, until they cross. *(traced.)*

After act 3: act 2 is void (nobody acknowledged it). Is a void act a tip? Draft 26 says only that an act "not at the stated where is no tip" (5.12.2). The MICS's "counts for nothing is an umbrella over void" says a void act counts for nothing. *(inferred, 80/100, that a void act is no tip and the fork is gone with P's crossing.)* Where the forger had R, uncrossed, acknowledge act 2, it is disputed, the seam returns, and P resolves by act 4: 5.12.4, "For a fork of one signer's line, it is an act of that line whose `previous` names the shared act, and it resolves the fork only when that signer signs it". P signs with the new key, which counts: the resolve is P's. *(traced.)*

Then 5.12.6, "What others relied on stands": "An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch (it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that branch), stands: it has the effect these grammar rules gave it, or would have given it had that tip stood alone." Q's acts that name the forged tip in `relies_on`, or were made for an agreement of that branch, keep the effect the forged tip would have had alone, labelled "relied on, set aside". This is draft 26's twin of rule 34, written for honest forks; it carries a forgery's effect for whoever built on it. A witness act does not reach it (it names the act in `acks`, which 5.12.6 does not list), so Q must have built an Agreements act on the forgery. *(traced; inferred, 75/100, that 5.12.6 was not written with a forged tip in mind, from its reasoning in the ledger, "A fork is a fork": "strangers who relied on one side keep it, disputed".)*

**Answer: before crossing, fork, T not shown complete; after crossing and the resolve, shown (5.12.4) for P's genuine line; Q's acts built on the forged tip, relied on, set aside.** **Landed, as a cost:** every uncrossed party can be stalled by one lodged act until they cross and resolve; and 5.12.6 keeps a forgery's effect alive for whoever built on it, by design. A cost to state in draft 26 beside 5.12.6; what the known parties do about a stall is their cMIP's (K2, K9). *(The lead's batch, question 5.)*

**Where the reading holds.** The resolve is the signer's own and needs no one's leave; the forged tip never counts as P's act once set aside ("It never counted", §3.3, "Set aside"). *(traced.)*

#### Attack 5. A forged counter signature, with no knot to the completion

| # | Signer | Key | Act |
|---|---|---|---|
| 1 | P | old | Genuine assent to T, `previous` none |
| 2 | Q | old | Genuine assent to T (or Q's Terms act), completing T |
| 3 | forger, as P | P's old key | Statement, kind `counter_signature`, `terms` T, `previous` act 1, `relies_on` none |

5.4.5: a counter signature "cancels only where it is not shown after the assents that complete the Terms (5.4.1): one shown after them comes after the completion, and cancels nothing." 5.13.3: "Act B is shown after act A when the verifier holds acts, each naming the one before by fingerprint, that lead from B back to A." Act 3 names act 1 and nothing of Q's; act 2 does not name act 3. No order between act 3 and act 2 is shown either way (5.13.4: "Between two acts of which neither so names the other, no order is shown"). Act 3 is therefore "not shown after" the completing assents, and under 5.4.5 as written it cancels: "Where it cancels, the Terms are **not shown** as complete until a new assent." *(traced.)*

The forger needs no acknowledgement and no placement: absence of order is enough, because 5.4.5's default favours the cancellation. After P's crossing, act 3 is void and the cancellation falls (nobody acknowledged it); where R, uncrossed, acknowledged it, the seam returns. *(traced.)*

**Answer: before crossing, T not shown complete; after, complete by default (act 3 void) or undecidable (act 3 disputed).** **Landed**, and not only under the break: an honest P who forgot the order could do the same by accident, and a thief of one key before the break the same on purpose. The core's, as a form question: whether 5.4.5 means "not shown after" (absence favours the cancellation) or "shown before" (absence favours the completion; a completing assent that names the counter signatures it saw). *(The lead's batch, question 3; inferred, 80/100, that the text means what it says and that this was not weighed against a forger.)*

**Where the reading holds.** A counter signature "sets nothing aside: the assent stays an act, readable, shown as cancelled" (5.4.5); P's genuine assent is never erased, and a new assent restores completion. Under 5.4.3 an assent counts "only while the Terms it names are complete", so the window of a forged cancellation is bounded by the next genuine act. *(traced.)*

### Edge 2: a party who never crosses

#### Attack 6. The never-crossing party as a pen for ever

P never crosses: absent, or "Losing the chain key is permanent" (Identity, Reasoning: "An owner who loses the chain key, and its seed, can never rotate, change homes or leave. The identity keeps working with its signing key until that is lost too."). *(traced.)*

Every act the forger signs in P's name passes everyday checks 1 to 3 for ever: there is no "later rotation of the signer" (check 3). So, for every agreement P is in, whatever T lets P do alone is the forger's: an assent to Terms Q publishes (5.4.1); P's signature on an act that would dissolve, where T's K4 condition lets P alone end it, or together with a forged Q before Q crosses; a Statement under any power T gives P (5.6.1(b)); a resolve of P's own forks (5.12.4); a contest in P's name (5.14.1); a filling of any spot by P (5.10.2). Where T's default condition needs every known party, the forger needs Q too, and Q's crossing ends that half. *(traced.)*

**Answer: valid, to every verifier, for ever.** **Landed, as a cost already half stated.** Identity states the owner's loss; neither Identity nor draft 26 states the counterparties': an agreement with a party who never crosses is an agreement whose acts in that name can never again be told from forgery, and whose default ending needs that name. The texts' answer to an absent party is the parties' own condition (5.5.2(e): "The parties' own ending condition, where they signed one, replaces this default") and a new agreement; the texts' answer to a dead keeper was the same ("A dead keeper: an update every needed signer signs needs no keeper"). A cost to state, in draft 26 or Identity; what a cMIP's condition does with an absent party is the cMIP's. *(The lead's batch, question 6.)*

**Where the reading holds.** Nothing in P's name can touch Q's own acts, P's chain, or any filling (5.10.6). A party who never crosses was, before the break, a party whose signing key could be stolen for ever; the break only makes the thief everyone. Rule 32: "back up both seeds." *(traced.)*

#### Attack 7. The never-crossing acknowledger

| # | Signer | Key | Act |
|---|---|---|---|
| 1 | forger, as Q | Q's old key | Statement, kind `assent`, `terms` T (any forgery in Q's name) |
| 2 | forger, as R | R's old key | Witness act, `acks` naming act 1; R never crosses |
| 3 | Q | chain key | Crossing; act 1 outside the kept ancestry |

Rule 34: act 1 is "void, unless: another identity acknowledged it... then it is valid and shown as disputed." R is another identity; act 2 is a witness act signed with R's signing key. "Evidence counts only while its signer's chain keeps it valid": R's chain never changes, so it keeps act 2 for ever. Rule 34 puts no time condition on the acknowledgement; the keeper bullet alone says "before recording the rotation". So act 2 may be signed before or after act 3; it rescues act 1 either way. *(traced.)*

**Answer: Identity, act 1 valid, disputed, for ever; Agreements, the seam.** **Landed.** After the break, every uncrossed identity is a forgeable acknowledger for the time it stays uncrossed, and every identity that never crosses is one for good. Q's crossing, which the reading says disowns Q's forgeries, leaves every one of them that the forger had R witness "valid and shown as disputed" until R crosses and leaves act 2 out; where R never crosses, never. The Identity reasoning foresaw an accomplice ("A thief's accomplice can still witness the thief's acts, making a visible dispute, never a valid act") and not an accomplice nobody can disown. *(traced; inferred, 85/100, that this is a new cost rather than one the texts state: the stated cost at rotation check 7, "others' reliance survives by acknowledgement and keepers", is written for honest reliance.)*

**Whose it is.** Two parts. The Identity part is a cost to state beside "Losing the chain key is permanent": an identity that cannot rotate cannot withdraw what is signed in its name, acknowledgements included. The Agreements part is the seam of attack 1: what a disputed act is worth. If the answer is "confers nothing", attack 7 does to agreements only what attack 6 does: noise in R's name, visible, deciding nothing. If it is "valid", it is the sharpest attack in this review: one lost chain key anywhere in MOR keeps every forgery it witnesses binding for ever. *(The lead's batch, questions 1 and 6.)*

**Where the reading holds.** A dispute names its witness; a reader sees that R, an identity whose chain stopped, is the only thing holding act 1 up. "Unknown when the picture is partial" is Identity's own habit; a client may say "kept alive by an identity that has not crossed" from the bytes alone. That is a display, not a rule. *(traced for the bytes; inferred, 70/100, for the display.)*

#### Attack 8. A forged filling in an uncrossed name

T names a role whose K5 cMIP fills the spot by an assent carrying `role` (5.10.2: "A filling rests on an act of its holder's own, the spot's cMIP naming which"). The forger signs such an assent in R's name, R uncrossed or never crossing, and lodges it at the where. K5, "applied to the acts held", names R; the filling is "valid, naming that cMIP". 5.10.6: "those Terms... count in the known parties' names toward the holder, by their words... What they owe toward the holder are obligations under the agreement: while they are not met, it cannot be dissolved (5.5.3)." 5.5.3: "If open obligations are not met, the agreement cannot be dissolved, whatever its ending condition says". *(traced.)*

**Answer: the filling valid under K5; T not dissolved, "an open obligation is not met", until the known parties meet what they owe a name nobody holds.** **Landed, in a cMIP's ground.** Whether a spot still takes new identities, and on what proof, is K5's ("Whether a spot still takes new identities is its cMIP's, by the spot's conditions"); what is owed and whether it is met is K1's. His words: "new obligations can be opened via uknown party spots, until the conditions for it applly", and "obligations are either met or not met, if openobligations are not met, agreement cannot be disolved." The grammar does what he said; the spot's conditions are where a cMIP meets this. I stop there. *(traced.)*

**Where the reading holds.** R's crossing, if it comes, voids the forged filling (rule 35), and 5.10.6 forbids no rotation of the holder's own. Nothing in the filling reaches the known parties' own acts. *(traced.)*

### Edge 3: the time between the break and each crossing, and the order of crossings

#### Attack 9. Honest reliance on a forgery, lost at the crossing

| # | Signer | Key | Act |
|---|---|---|---|
| 1 | forger, as P | P's old key | Assent to Q's Terms T |
| 2 | Q | old | Statement made `for` T under a power T gives Q, `relies_on` naming act 1 |
| 3 | P | chain key | Crossing; act 1 outside |

Q is honest and relied on act 1 the way draft 26 tells a party to: 5.13.2, "An act that relied on an act... names it: a Statement in `relies_on`". After act 3, rule 34 asks whether "another identity acknowledged it (Envelopes...)". Envelopes rule 17: "An act acknowledges another identity's act by naming it in `acks`." `relies_on` is not `acks`. Act 2 acknowledges nothing under Identity; act 1 is void; T was never complete; act 2 fails 5.6.1(b) ("those Terms were complete (5.4.1) and not dissolved when the act was made"): "not valid". *(traced.)*

**Answer: act 1 void; act 2 not valid; T not shown complete.** **Landed, as a cost and a missing line.** Draft 26's reliance and Identity's reliance are two different fields, and only the second rescues anything at a rotation. A party who wants rule 34's protection must sign a witness act (rule 10) or carry `acks` on an Agreements act (Envelopes rule 18 allows it), and draft 26 names neither; it names the witness act once, in §2, as what Identity gives. Whether this is the texts' intent (reliance by `acks` is "deliberate", rule 11, and a verifier should not read `relies_on` as it) or an omission is the lead's: a line in 5.13.2 saying that `relies_on` is no acknowledgement, and that an identity that wishes to keep the act it relied on visible after its signer's rotation signs a witness act, would say it either way. *(The lead's batch, question 2; inferred, 80/100, that it is intended and unstated: rule 11's reason, "A gesture as light as a like must never carry that weight by accident", applies to a field a client fills in silently.)*

Note what this does to the reading "a forgery under the old key lies outside it and is void": true, and the honest counterparty who built on it loses everything built, with no rescue draft 26 names. Before the break, this was the stolen-key case for one victim at a time; in the gap, every assent of every uncrossed party is such a case. The research (section 3.5) named anchoring as the one thing that tells a forgery made after the break from an act made before it; draft 26 asks for anchoring only where Terms name a clock (5.8.5). *(traced.)*

**Where the reading holds.** "Nothing relied on is silently erased" is kept for reliance the texts can see; the texts can see `acks` and a witness act, and say which. "Whatever the verifier can do alone is always best": a verifier reads `acks` from the act and needs no keeper. *(traced.)*

#### Attack 10. An acknowledgement made after the rotation, in the uncrossed window

P crosses on day p; Q has not. Between p and q the forger signs, in Q's name, a witness act acknowledging a forgery in P's name that P's crossing had just voided. Rule 34's first bullet has no "before": the forgery becomes "valid and shown as disputed". On day q, Q crosses and leaves the witness act out: "One voided by its signer's rotation... is shown, as a dispute, and decides nothing, acknowledged or not"; the forgery is void again. *(traced.)*

**Answer: disputed between p and q; void after q.** **Held.** The reading holds once every acknowledger has crossed, and the order of crossings among an agreement's parties does not matter to the end state, only to how long the window lasts. The forger can keep a dead forgery disputed only through an uncrossed name, and only until it crosses: attack 7 is the limit case, where it never does. No act of P's can shorten the window; P's crossing is done. *(traced; inferred, 85/100, that the absence of "before" on acknowledgements is deliberate: a witness act is "for as long as its own signer's chain keeps it", rule 10's commentary, and an acknowledgement after the rotation that names the rotation would be a reliance made in full knowledge, which rule 34 lets stand.)*

#### Attack 11. The keeper's day

**What K holds.** 5.8.1: "A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (§5.13)." 5.8.2: "an act counts for the agreement where it is at the where they state". K "accepts the lodge, relays the act and lets clients fetch it" (§2). On the day, K holds forged and genuine acts alike, and nothing in draft 26 asks K to tell them apart; Identity rule 23 says "Keepers MUST" consult the homes, which tells K whether the signer's chain has a rotation, not whether an act under the old key is forged. A verifier fetching from K judges each act under Identity's checks: before the signer crosses, valid; after, as rules 33 to 35 say. *(traced.)*

**K's own crossing.** Under draft 26, K signs nothing the grammar reads: the keepers are named "each by its identifier as a relay" and the fetch answer is "the MICS's fetch answer (§2)", a transport matter. K's rotation keeps or disowns K's operator's everyday acts; none of them is an act draft 26 reads for the agreement. So K's crossing changes no answer about any agreement's act. "Agreements' exception for a keeper's record" (Identity, after rule 34) reads to no act of draft 26's (below). *(traced; counted: draft 26 defines no act type signed by a keeper.)*

**A verifier's answer for an agreement's act while K has not crossed.** The same as on any other day: at the where, the act counts (5.8.2); K unreachable, "whether the act is at the where is **unchecked**" (5.8.3). K's signing key is not among what the answer rests on. *(traced.)*

**What a forged keeper could do under the texts Identity 16 still cites.** Agreements draft 24, rule 37: "one keeper record (type 2) per act, signed by its operator", in "the keeper's sequence"; rule 41: "A record counts against a rotation only if it sits before the keeper's own record of that rotation". After the break, a forger holding K's old key could sign a whole forged sequence of keeper records: a record of a forged act, then a record of P's rotation. Then Identity's exception: "A keeper's record that an Agreements rule reads to place an act... keeps the effect that rule gave it, whatever the keeper's later rotation disowned, shown as a dispute (Agreements rule 42)." K's own crossing, under that sentence, would not undo the forged placement. *(traced; inferred, 75/100, that the exception as written would carry a forged record past K's crossing: it was written so that "A witness chosen in advance cannot un-witness", against an honest keeper's regret, not a forger's record.)*

**Answer: held under draft 26; the exception is a forgery-keeper only under the text it was written for.** **Held**, with a note: no attack on draft 26 rests on the keeper bullet or the keeper exception, because draft 26 gives them nothing to read. Should a cMIP's keeper service bring signed records back (the companion to draft 26 names such a service: "A keeper that keeps an ordered, signed record of an agreement's acts is a **keeper service**: a cMIP's, named in that socket, and not the core's (§5.8)"), it must not inherit Identity's exception, or it inherits this attack. *(The lead's batch, question 4.)*

#### Attack 12. Homes and receipts on the day

H's receipts are "the operator's signing key"'s (Identity, types table) and forgeable. Receipt check 1: "The receipt names a real act. The verifier holds the identity-chain act the receipt names; that act passes the checks for its type... A receipt that fails this check is neither support nor conflict: it is ignored for every purpose below." Receipt check 5's stated cost: "a forged receipt supports only an act that passes receipt check 1, which needs the identity's own chain key". So a forged receipt can support only a genuine rotation, which helps it count and harms nobody; a forged conflict (rule 44) needs two genuine rotations at one position, which needs the chain key. P's crossing counts on genuine receipts, forged receipts for it included. *(traced.)*

Forged objections (rule 49's stated cost: "until the operator notices and rotates, an objection signed with a stolen operator key still voids the owner's homeless rotation") and forged escape endorsements (rule 53) touch only homeless rotations, which need the chain key to exist; the research, section 3.1, states that cost and I do not repeat it. For an agreement, no answer draft 26 gives rests on a receipt. *(traced.)*

**Answer: a party's crossing by a normal rotation counts as on any day. Held.**

#### Attack 13. Two parties whose rotations each keep what the other's disowns

Cannot happen as stated. Section 6: "Each rotation judges only the acts signed with the key it replaces". P's rotation judges P's acts; Q's judges Q's. Neither keeps or disowns an act of the other. The only cross-effect is the one attacks 1 and 7 run: P disowns P's act, Q keeps Q's acknowledgement of it, and rule 34 makes the act disputed. Conversely, P keeps a genuine act that Q's rotation disowns Q's acknowledgement of: the act stays valid, since "Kept acts stay valid" rests on P's rotation alone, and Q's disowned acknowledgement "decides nothing". *(traced.)*

**Answer: P's kept act valid; Q's disowned acknowledgement shown, deciding nothing. Held.**

#### Attack 14. A forged crossing

Rule 7 and rule 27, above: a rotation needs the chain key committed by hash in the act before it, revealed in the signature; schemes 2 and 3 and SHA-256 stand. The forger cannot make P cross, cannot make P's crossing keep a forgery (field 4 is the rotation's, signed by the chain key), and cannot stop P's crossing (receipts are support, not permission: rule 28, "Receipts are proof, not permission"). *(traced.)*

**Answer: no act. Held.** This is the spine of the reading, and it holds.

#### Attack 15. An honest crossing that drops the sequence

Not a forgery: the reading's own path, walked badly. P's client, on the day, rotates and names kept tips for the sequences it knows; P's assent to T sits in a sequence on a lost device, or the running summary of a tip does not fit (rotation check 7: "A tip that does not fit keeps nothing, itself included"). Rule 35: the assent is "outside the kept ancestry": void, unless Q acknowledged it by `acks` or a witness act (attack 9 says why `relies_on` is not that). *(traced.)*

**Answer: P's own genuine assent void; T not shown complete; every act of Q's built on T's completion not valid.** **Landed, as a cost the texts half state.** Rotation check 7: "Stated cost: an owner's broken client voids its own line at a change of keys; others' reliance survives by acknowledgement and keepers, and the owner rotates again with the next chain key." For an agreement, "others' reliance survives by acknowledgement" only where the other signed one, which draft 26 never asks; "keepers" reads to nothing under draft 26; "the owner rotates again" cannot bring a voided act back (rule 34 is the acknowledger's rescue, not the signer's). What the owner can do is a new act: a fresh assent to T with the new key, `previous` naming the old one. 5.4.3 counts any assent in its signer's name; "Nothing is ever updated, it’s new acts." Whether a new assent whose `previous` names a void act is "invalid" under 5.7.1 ("anything that is not an act of the same signer within the same agreement") or counts with the line "unchecked before it" is not said: a void act is still "an act of the same signer" in form. *(inferred, 65/100, that it counts: 5.7.1's invalid cases are a list, and a void act of the same signer is not on it.)*

The reading "Draft 26 gives no second assent and none is needed" is true of the rules and false of the day: on a day when every identity rotates at once, the omitted sequence is the common case, not the rare one. A cost to state in draft 26 (the parties' assents are kept across a crossing only by the party's own rotation; a counterparty keeps them by `acks` or a witness act; a new assent is always open). *(The lead's batch, questions 2 and 7.)*

#### Attack 16. The carried assent, to a stranger, after the crossing

Not a forgery either. After P's crossing, a verifier that holds P's rotation and P's kept tip but not every act of that sequence meets rotation check 7: "where the verifier does not hold the sequence, the tip itself is kept by its name, and what lies below it is unknown to the verifier (section 6)." And: "One that does not (an act below a kept tip whose line it cannot rebuild...) answers unknown, never valid, void or invalid". "Void needs the line of every kept tip of the rotation rebuilt". Before the crossing the same verifier answered valid for P's assent (no rotation to judge). So a crossing turns every old act of P's into **unknown** for every verifier that cannot rebuild P's line, and P's line may hold private acts a stranger cannot open. *(traced.)*

For draft 26, an assent whose Identity status is unknown is, at best, "unchecked" (§3.6: "the verifier lacks something it needs to apply a grammar rule"); the text does not say so, since it does not read Identity's statuses (the seam). T, complete to everyone on the day before, is complete to nobody who lacks P's whole sequence on the day after, until P's line arrives. Identity states the cost in general ("Not in MOR 1: a shorter proof that an act lies within a kept ancestry than rebuilding the line") and not for agreements. *(traced.)*

**Answer: unknown (Identity); unchecked (Agreements, inferred).** **Landed, as a cost to state**, and a client habit the texts could name: an agreement's acts in a sequence of their own, public, so the line a stranger needs is short and open. "What is needed in order to decide must have the human translation of the bytes": a client that says "complete until the crossing; unknown since, pending the line" says what happened. *(The lead's batch, question 7; inferred, 80/100, that a sequence of one's own is the texts' intended habit: "Sequences, not one history... the owner may keep acts in any number of lines, per layer or per device", Identity, Reasoning.)*

#### Attack 17. A forgery knotted into a genuine line by the party's own client

The forger lodges act X in P's name at K, `previous` naming P's latest act in T. P's client, building P's next act, asks K for P's latest act in the agreement, is shown X, and names X in `previous`. P's genuine act G now names a forgery. After P's crossing, X is void; G's `previous` names a void act: 5.7.1's list of invalid cases does not name it, and "Where `previous` names nothing the verifier holds, the act counts" is for an act not held, not an act held and void. The line is at best "unchecked before" G, at worst G is set beside X as attack 15 says. Kept ancestry is untouched: `prev`, the Envelopes sequence, is the client's own, and the kept tip follows `prev`, not `previous`. *(traced; inferred, 70/100, that G counts with the line unchecked before it.)*

**Answer: G counts, line unchecked before it (inferred); X void.** **Landed, as client conformance:** a client builds `previous` from the acts it signed, never from what a keeper shows as the signer's latest. This holds against any theft, not only the break. "Whatever the verifier can do alone is always best." *(The lead's batch, question 7.)*

#### Attack 18. Placing a forgery before a genuine act by knots

5.13.3: "It proves that B came after A, and nothing more: never that an act came before one that does not name it, and never that an act does not exist." 5.13.4: "An act that names another, directly or through acts that name it, came after it." A genuine act G that exists cannot be made to name a forgery made later; a forgery can name G and so come after it, or name nothing of G's and be unordered. So no forgery is ever shown before a genuine act that does not name it. Envelopes rule 16: "Every 'before' in the core is judged inside one named chain, by reference to a specific act." *(traced.)*

**Answer: no order shown, or the forgery shown after. Held.** The one way absence of order bites is attack 5, where a grammar rule lets "not shown after" win; that is the rule's default, not the knots'.

---

## Rule 34's second bullet under draft 26

Identity rule 34, second bullet: "or a named keeper recorded it before recording the rotation (Agreements: the keeper record, type 2, and Agreements rules 41 and 42)". Identity's Dependencies: "keeper records (Agreements, its exception for a keeper's record included) can give an act standing after a rotation." The exception: "A keeper's record that an Agreements rule reads to place an act, or that a relied-on version's completeness rests on, keeps the effect that rule gave it, whatever the keeper's later rotation disowned, shown as a dispute (Agreements rule 42)." The MICS v37, "Keepers": "one keeper record (type 2, `{ 0 => [act, signer] }`) per act, in one sequence of its operator's... (Agreements rules 36 to 44, 'Keeper record')". *(traced.)*

Under draft 26 at `d6bc1337`: rules are numbered by section, and there is no rule 41 or 42; §5.8 is the keeper; no act type is signed by a keeper; the keeper "gives no order and vouches for nothing" (5.8.1); what a keeper holds is "the MICS's fetch answer (§2)", not an act. The companion (not part of the text) names what a signed, ordered record would be: "a **keeper service**: a cMIP's, named in that socket, and not the core's (§5.8)". *(traced; counted: draft 26 defines two act kinds, Terms and Statement, and four Statement kinds, none a keeper's.)*

**It reads to nothing.** Under draft 26, rule 34's second bullet names an act type and two rules that do not exist, and the exception for a keeper's record protects no act. The first bullet, acknowledgement, is the only rescue left. No attack above rests on the second bullet; attack 11 shows that, had it read to the old text's records, it would have carried a forged record past the keeper's own crossing. Its removal closes one path for a forger and one protection for an honest party (a genuine act recorded by a keeper before its signer's broken client omitted it: attack 15). Whether the Identity pass retargets the bullet, drops it, or leaves it as a pointer to what a cMIP's keeper service may define is the lead's, in form. *(The lead's batch, question 4.)*

---

## Where the reading holds, said plainly

- **Crossing cannot be forged, forced, blocked or bent.** Rules 7, 27 and 28; the chain key's schemes and the hash stand. *(traced.)* This is the reading's spine.
- **Genuine kept acts stay valid, however old** (rule 33), to every verifier that holds the line (attack 16 says what the others answer). *(traced.)*
- **An unacknowledged forgery is void at the crossing**, and no act of the forger's can undo that from the signer's side; only an acknowledger's chain can, and only while it stands. *(traced.)*
- **One party's rotation never touches another's acts** (attack 13). *(traced.)*
- **A forgery is never shown before a genuine act** that does not name it (attack 18). *(traced.)*
- **The unknown party is untouched** by any forged dissolution, closing pointer or fork (5.10.6; attack 2). *(traced.)*
- **Homes and receipts bound the forger to supporting genuine chain acts** (attack 12). *(traced.)*
- **The keeper's crossing changes no answer** under draft 26 (attack 11). *(traced.)*
- **Every dispute names its maker.** A forgery kept alive is kept alive by a public act of a named identity's signing key (rules 10, 11, 34); what that is worth is the seam, but who did it is never hidden. *(traced.)*

---

## What is the core's, a cost, or a cMIP's

- **The core's to say** (one sentence each, no new rule): what an act whose Identity status is void or disputed counts for in draft 26 (attacks 1, 2, 3, 7); that `relies_on` is no acknowledgement, and what is (attack 9); which way 5.4.5's default on absence of order faces (attack 5); what rule 34's second bullet and the keeper exception point to now (attack 11, the seam of the brief).
- **Costs to state**, in the texts, as the door's own entry states "not crossed for size": a party who never crosses is a pen anyone holds for ever and a witness nobody can disown (attacks 6, 7); in the gap, every uncrossed party's acts are valid to every verifier, and honest reliance on them is lost at the crossing unless it was an acknowledgement (attack 9); an honest crossing that omits a sequence voids the party's own assent, with a new act as the way on (attack 15); after a crossing, a party's old acts are unknown to a stranger who cannot rebuild the line (attack 16); a lodged forgery stalls an uncrossed party's line until they cross and resolve, and 5.12.6 carries a forged tip's effect for whoever built on it (attack 4).
- **A cMIP's**: who fills a spot and on what proof, and whether a filling in a name nobody can tell from a forgery opens an obligation (attack 8, K5 and K1); what a power reaches once the grammar says what it hands over (attack 3, K3); an ending condition that does not wait on a party who never crosses (attack 6, K4); how many keepers an act must be at (K9). Nothing here proposes a rule book.
- **Client conformance**: `previous` from one's own acts, never from a keeper's view (attack 17); a witness act, explained, where a party means to rely across a rotation (attack 9); an agreement's acts in a sequence of their own, public (attack 16).

## Count

| | Attacks |
|---|---|
| Run | 18 |
| Landed | 9: attacks 4, 5, 6, 7, 8, 9, 15, 16, 17 |
| Held | 6: attacks 10, 11, 12, 13, 14, 18 |
| Undecidable from the texts | 3: attacks 1, 2, 3 (the worth of "disputed" in Agreements) |

Of the nine landed: one is the core's as a form question (5), one is a cost half stated in Identity (6), one is both a cost and the seam (7), one is a cMIP's (8), five are costs to state or client conformance (4, 9, 15, 16, 17). Attack 7's Agreements effect rests on the same seam as the three undecidable ones.

---

## His principles, applied

The gate, from `docs/lead/principles.md`: a question reaches him only if the principles cannot answer it, and it names the line it fails on. Each question below was run through the lines.

### Questions for the MOR lead (form, where a rule sits; everything the principles settle, with the line), largest first, each with my lean

1. **What an act whose Identity status is void or disputed counts for in draft 26** (attacks 1, 2, 3, 7). Form: one sentence in §3.6 or 5.4.3, reading Identity's status as draft 24 line 233 did. Settled by "The known parties are protected by their signatures, or the signature scheme they agreed to": a forged signature is nobody's signature, and a dispute is not a signature; and by "an agreement either exists or not. dissolved, not dissolved": no third state for an agreement held up by a dispute. *My lean:* a void or disputed act counts for nothing under the grammar rules (not toward completion, an ending condition, a power or a filling) and is shown; a known party who wants reliance to count agrees a scheme (K2, K4) that reads anchoring or acknowledgement, which is a cMIP's. Said once, the three undecidable attacks fall to "not shown" and attack 7 becomes noise in a dead name.
2. **Whether `relies_on` is an acknowledgement, and what is** (attacks 9, 15). Form: a line in 5.13.2. Settled by "Whatever the verifier can do alone is always best" (a verifier reads `acks` from the act) and by Identity's own rule 11, which the lead may read as deciding form. *My lean:* `relies_on` is not; an Agreements act may carry `acks` (Envelopes rule 18), and a witness act is the deliberate way; one sentence saying so, with the cost that an unacknowledged counterparty's reliance does not survive the signer's omission.
3. **Which way 5.4.5's default faces when no order is shown** (attack 5). Form: "not shown after" (absence favours cancellation, as written) or "shown before" (absence favours completion). Settled by "Nothing is ever updated, it's new acts" read with "an agreement either exists or not": a completion that stands is undone only by an act shown to come before it. *My lean:* "shown before", so that a cancellation nobody can order against the completion cancels nothing; and the completing assents name, in `relies_on`, the counter signatures they saw. I say this as a reading, not a rule to add.
4. **What rule 34's second bullet and "Agreements' exception for a keeper's record" point to now** (attack 11). Form: retarget, drop, or leave as a pointer to a cMIP's keeper service, at the Identity pass. Settled by "Nothing is ever updated, it's new acts" (the Identity text is a new text when it changes) and "simple rulebook becomes complicated if cMIP ends up in it" (a keeper service is a cMIP's; its records must not inherit a core exception). *My lean:* drop the bullet and the exception; where a cMIP's keeper service defines records, Identity's general rule applies to them ("Evidence counts only while its signer's chain keeps it"), so a forged record dies with the keeper's crossing.
5. **Whether 5.12.6 says plainly that it carries a tip's effect for whoever built on it, forged or not, and whether a lodged tip stalling a line until the signer resolves is a cost to state** (attack 4). Form: a stated cost beside 5.12.6 and 5.7.2. Settled by "A fork is a fork" (the ledger, 27 November: "strangers who relied on one side keep it, disputed") and "Are you creating rules for exceptions that are covered by logic?" (the resolve is the way out; no rule). *My lean:* a stated cost, no rule.
6. **Where the never-crossing party's cost is stated** (attacks 6, 7). Form: beside Identity's "Losing the chain key is permanent", one sentence that an identity which cannot rotate cannot withdraw what is signed in its name, acknowledgements included, and that after a break of its signing scheme that is anyone's pen; and in draft 26, that the default ending condition waits on every known party, an absent one included, and the parties' own condition is where they say otherwise. Settled by "Are you creating rules for exceptions that are covered by logic?" (the logic covers; the cost is unstated) and "It”s often my reply “use the core differently then." (a condition that does not wait is a cMIP's). *My lean:* two stated costs, no rule.
7. **Three client-conformance lines** (attacks 15, 16, 17): `previous` from one's own acts; a warning before a crossing that omits a sequence holding an agreement's acts (rule 35's warning already exists in Identity; draft 26 could point to it); an agreement's acts in a sequence of their own, public. Settled by "Should every relay… is rarely a yes" (these are clients' duties, not relays') and "What is needed in order to decide must have the human translation of the bytes". *My lean:* the first two in draft 26 as client conformance, the third as a note, none as a grammar rule.
8. **Whether the gap's cost for agreements is stated in Identity, in draft 26, or in the door's own entry** (attack 9; the research's lead question 8 states the Identity side). Form only. Settled by "Yes, let’s specify the door, admit that we don’t cross its threshold yet due to size": the admission is the place. *My lean:* one sentence in the door's text: until a party crosses, every act in its name is as good as a stolen key's, and an agreement carried across is carried by each party's own rotation and nothing else.
9. **Whether a Statement whose `previous` names a void act of the same signer counts, with the line unchecked before it** (attacks 15, 17). Form: 5.7.1's list. Settled by "Nothing is ever updated, it's new acts": the new act is the way on after a crossing, and it must be able to name what it follows. *My lean:* it counts, the line unchecked before it; one word in 5.7.1.

### Questions for Nobody, allegedly (only what the principles cannot answer, each naming the line it fails on), one at a time, the largest first

1. **Whether reliance is a third protection of a known party, beside signatures and the scheme they agreed to.** Identity keeps a disowned act alive as a dispute when another identity relied on it, so that "Nothing relied on is silently erased" (Identity, Reasoning); the old Agreements text said in one place that such an act "confers nothing: no stake, no obligation, no consent" and in another that "A deal's version relied on stays complete"; draft 26 says neither. Under the break, every uncrossed identity can be made to rely on anything, and a never-crossing one for ever (attack 7), so the answer decides whether a forged assent that the gaining party acknowledged binds the victim as a dispute, or counts for nothing. His line, "The known parties are protected by their signatures, or the signature scheme they agreed to", names two protections and is silent on a third; it answers the lead's question 1 one way (a forged signature protects nobody) and leaves the honest counterparty of attacks 9 and 15, who relied on a genuine assent the signer's crossing omitted, with no protection the line names. Fails on: that line, which names what protects and does not say whether reliance, which Identity sees and draft 24 once counted, is among it for agreements. *My lean, not to take:* it is not; the known parties' protection is their own signatures and the scheme they agreed to, and a party who wants its reliance to count writes that into the scheme (a cMIP); the dispute stays visible, and decides nothing. If he reads it so, the lead's question 1 is answered and no attack in this review binds anyone to a forgery.

No second question reaches him: everything else above is settled by a line or is the lead's in form.

---

## What I could not do

I could not run any attack to a verifier's answer under draft 26 where the act's Identity status is disputed or void, because draft 26 reads neither status; those three attacks are marked undecidable, not landed or held. I did not touch Money except where an Agreements rule names it, as the brief asks; attacks on a receipt or an invoice under a forged assent are not run. I did not read the freeze test suite beyond its lines on schemes, and no suite step rehearses a party's crossing with an agreement's acts in its kept ancestry; the research's section 7 lists what a founded scheme would change in the suite and I do not repeat it. I changed no text, code or vector.
