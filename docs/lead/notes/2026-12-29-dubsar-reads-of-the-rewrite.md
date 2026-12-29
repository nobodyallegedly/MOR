# Dubsar's reads of the rewrite: the findings, checked against the ground (the lead's, 29 December)

*The lead's record of work; it decides nothing. The Dubsar Suite lead relayed, through Nobody, allegedly, findings from the Dubs' reads of `docs/mir/next/MIR.md` on main at 1fd7fd55 (sha256 1e887822…), each from a report in the Dubsar repository (`reports/<dub>/mir-next-read-2026-12-29.md`, §6). His word on them, 17:39: "Let us first finish gathering the feedback from the read, we will pow wow afterwards." So this file gathers; each finding is checked here against the text and given the lead's reading and, where it has one, a proposed wording, for the conversation after the gathering. Nothing enters the text from this file. Relayed words are the Dubsar lead's, labelled so, never his. The two warnings stand over every item that touches Agreements ("This version of agreements is not to be used bare. Big warning needs to be placed on it."; "If agreements it’s always a cMIP").*

## From DubPay (relayed 17:35)

### P1. The carrier of an anchoring, under 5.9.5

**The finding, as relayed.** Agreements' §6 says the proof's carrier is "the Statement kind … the anchoring cMIP's to define (task 23)", an act within the agreement. Rule 5.9.5 says a verifier MUST count an act under Terms that name a record only once that act is anchored. Read together, the carrier is an act under the Terms and would itself need anchoring before it counts, which needs another carrier: the record commits to the anchored act's id, not the carrier's. Task 11's row takes "what the cMIP holds as the act's anchoring" as an input, but 5.9.5 does not say the carrier is read by the task rather than counted under the rule. DubPay works around it with a labelled stand-in.

**The ground.** 5.9.5 (line 1505): "Where Terms name a record, a verifier MUST count an act under them only once that act is anchored to it, as the anchoring task answers (task 11). … Any act can be anchored (the frame, §3); only an act under Terms that name a record is read by this rule." Agreements §6 (line 1562): "The core defines no act for it: the Statement kind that carries it is the anchoring cMIP's to define (task 23), the proof standing beside the act as the frame's §3 says." Task 11's row (line 1548) accepts "what the cMIP holds as the act's anchoring (§6)". The frame's §3, his definition: "the proof stands beside the act, in an act that points to the record."

**The lead's reading.** Real, and the sharpest of the four. The carrier is a Statement within the agreement (`terms`, `previous`), so by 5.9.5's words it is "an act under them" and is counted only once anchored; nothing exempts it; the regress is as DubPay says. The text already has the shape of the exemption in task 11's row (the carrier is what the cMIP "holds as the act's anchoring", an input to the task) and the model of the sentence in 5.9.5's own last line ("only an act under Terms that name a record is read by this rule").

**Proposed wording (the lead's), one clause in 5.9.5, before its last sentence:** "A Statement that carries an act's anchoring is read by the anchoring task (task 11) and is not an act this rule counts; it is at the keepers as rule 5.9.2 says, or it is nothing." Agreements, under the warnings; it changes what the rule reaches: his word.

### P2. Task 17 after "no anchoring"

**The finding, as relayed.** Money reads no anchoring (rule 5; the frame, §3, Order), so a payment is ordered against a change of the chain key only by "the rail's proof, where it orders the payment against the change". On Dubsar's two rails the change is not on the rail: an on-chain proof has a height and a rotation none; a Lightning proof no time. So the custody cMIP orders a payment against the change only by what it reads from the rail itself (a payment proven to the new entry), and otherwise answers not shown, rule 2's stated cost and 5.7.7 taking the case. DubPay reads it as the cost his settlement of the 28th intends and rewrites custody on it; sent because task 17's row names an input that, on these rails, rarely exists.

**The ground.** Money's rule 5 (line 1111): "Where the acts held do not order the payment against a later payee pointer, or a rotation that changed the vault or left the pointer out, (b) is not shown, the order named as the reason; the rail's proof is what would show it: the rail Module's answer under task 6 (rule 9), and no anchoring (the frame, §3, Order)." Task 17's row (line 1149) accepts "the rail's proof, where it orders the payment against the change".

**The lead's reading.** Already in the text as DubPay reads it: the order comes from the rail's proof or not at all, and "not shown" is the answer where it does not. No rule moves. One wording slip is the lead's, from the custody passes: task 17's input is named as if it usually existed. **Proposed wording:** in task 17's row, "and the rail's proof, where it orders the payment against the change, or nothing where it does not". The lead's; no decision of his needed beyond a yes.

## From DubWeb (relayed 17:37)

### W1. Field 16 for a relay program

**The finding, as relayed.** Development §3, the statement of a relay program: `keep` asks "which kinds of act, on which layers (field 16)", and field 16 is "the layers whose acts it implements". A relay reads an act's outside (the frame, §7; Envelopes, rule 13) and the layer sits in the inside's `spec`: of a private act a relay cannot tell the layer, and of a public one it tells it by opening it, which implements nothing. Two readings of field 16 stand for a relay program: the layers whose acts it checks beyond the outside (for Dubsar's program, Identity as a home and Envelopes), or the layers whose acts it keeps (every layer for public acts, unknown for private ones). Dubsar's public program writes its statement with the first reading as a labelled stand-in.

**The ground.** Field 16 (line 1728): "`[+ uint]`: the layers whose acts it implements, numbered as the frame counts them (the frame, §2), ascending, without repeats"; the CDDL comment (line 1705) the same. The relay questions (line 1763): "`keep`: what do you keep: which kinds of act, on which layers (field 16), …". A client's statement (line 1768): "what it implements, the layers (field 16) and the specifications (field 4)". The frame's §7 (line 278): "A relay reads the outside of an act."

**The lead's reading.** Real, wording: "implements" fits a client and not a relay, which reads the outside only; of a private act a relay cannot tell the layer at all. The first of DubWeb's readings is the one the text supports (a home checks Identity's rotations by Identity's part; every relay keeps Envelopes' rules on the container). **Proposed wording (the lead's):** field 16's cell and the CDDL comment become "for a client, the layers whose acts it implements; for a relay program, the layers whose rules it checks beyond an act's outside, Envelopes' being every relay's"; the `keep` question's "on which layers (field 16)" stands under that reading. His yes, since it fixes what a relay program declares.

### W2. Identity rule 15's first clause

**The finding, as relayed.** "A client MUST hold the signing key and MUST NOT hold the chain key." Client conformance now covers a reader's client (the frame, §2, widened 28 December), and a reader's client may hold no key at all: Dub on a phone served by Kišib's runner holds none. Read literally, the clause fails every keyless client. "A client that signs holds the signing key" would do; the rest stands.

**The ground.** Rule 15 (line 564): "*Client conformance:* a client MUST hold the signing key and MUST NOT hold the chain key; the chain key is kept by a separate key Module, which signs a rotation and nothing else. …"

**The lead's reading.** Real, a consequence of the widening of 28 December (his word, "Yes to widen"). **Proposed wording (the lead's):** "a client that signs holds the signing key, and no client holds the chain key; the chain key is kept by a separate key Module, which signs a rotation and nothing else." The rest of the rule stands. His yes.

## Still to come

Reads from the other Dubs (DubLaw and the rest) are expected; each is added here as it arrives, checked the same way. The conversation on all of them follows the gathering, as he said.
