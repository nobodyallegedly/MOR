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

## From DubLaw (relayed 17:39)

### L1. 5.4.2(e), the default, against the way out

**The finding, as relayed.** The default is met "where every known party has signed, among the acts of (a), an act of its own that names this agreement". An assent to new Terms whose `closing_pointer` names the old agreement names the new Terms in its `terms`, not the old agreement's root; read strictly, the default is not met by the way out of 5.4.4, which is the thing that must be right. The final draft's (e) named the closing-pointer attempt. DubLaw's lean: "an act of its own among the acts of (a): a Statement that would dissolve it, or its assent to Terms whose closing pointer names it".

**The ground.** 5.4.2(e) (line 1439): "the condition is met where every known party has signed, among the acts of (a), an act of its own that names this agreement, each party by its own key or, for a party that is an agreement, by an act counting in its name". (a) gives the attempts: Statements that would dissolve it, "and the Terms of another agreement whose `closing_pointer` names this agreement's root, with the assents to those Terms (rule 5.4.4)". 5.4.4: the new Terms' signers "for the named agreement's ending, are the parties the new Terms name as signers or as agreements"; "a verifier MUST then put those Terms, with the assents to them, to the named agreement's ending condition (rule 5.4.2(a))". The final draft (`docs/mir/MIR.md`, line 1909): "met where every known party has signed an act that would dissolve the agreement (5.5.4; (a))", the closing-pointer rule cited.

**The lead's reading.** Real. The words "that names this agreement" were added in the rewrite to say which act of a party counts toward the default; an assent to the new Terms names those Terms, and only the Terms name the old root, so by the letter the way out never meets the default, while (a) and 5.4.4 both intend it to. A strict reader (DubLaw is one) is right to stop. **Proposed wording (the lead's):** "(e) Where the socket is empty, the default: the condition is met where every known party has signed, among the acts of (a), an act of its own: a Statement that would dissolve this agreement, or its assent to Terms whose `closing_pointer` names it (rule 5.4.4); each party by its own key or, for a party that is an agreement, by an act counting in its name (rules 5.12.2 and 5.5.1); …". DubLaw's lean, in the rule's own words. Agreements, under the warnings, and the way out: his word.

### L2. 5.13.1 against 5.7.7 and the frame's §5

**The finding, as relayed.** Standing for a filling's holder needs its own obligations "answered met"; a holder whose payment the payee's rotation disowned has a disputed obligation (5.7.7), so no standing, while the frame says of a dispute that a contest may follow, and his line of 29 November ("fulfilled its end") covers the holder. DubLaw's lean: standing where none of the holder's own obligations is answered not met, so that disputed does not bar it.

**The ground.** 5.13.1 (line 1540): standing for "a filling's holder whose filling counts and whose own obligations under it the body's cMIP answers met (task 18)". 5.7.7 (line 1477): "An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met." The frame's §5, disputed: "The core settles nothing of a dispute: it stays disputed until …" (a contest among what may follow). His word of 29 November ("Who may contest"): "an unknown party that has signed and fulfilled its end can, a partner can, but a nobody cannot."

**The lead's reading.** Real, and the case is exactly the one a contest is for: the holder paid, the payee's own rotation disowned the pointer the payment landed on, the obligation is disputed by 5.7.7, and by 5.13.1's letter the holder, who did what it owed, cannot contest. His "fulfilled its end" is the holder's doing, which the holder did; "answers met" measures the payee's standing of the pointer as much as the holder's act. DubLaw's lean keeps his line and lets disputed through: standing where none of the holder's own obligations is answered not met. **Proposed wording (the lead's):** "or a filling's holder whose filling counts and none of whose own obligations under it the body's cMIP answers not met (task 18)". Agreements, under the warnings; it widens who counts: his word.

### LQ. A holder with no obligation of its own, or none yet (a question of the letter)

**The question, as relayed.** A filling's holder with no obligation of its own, or none yet: has it standing under 5.13.1, and is its tie at an end under 5.11.5 from the start? DubLaw's lean: standing from the filling; the tie ends only where there was at least one obligation and all are met.

**The ground.** 5.11.5 (line 1526): "once every obligation to and from a filling is met, the filling's tie to the agreement is at an end: it counts for nothing new, and its holder's standing to contest ends with it (rule 5.13.1)." With no obligation at all, "every obligation … is met" is vacuously true by the letter, and the tie would be at an end from the filling's first moment, which cannot be the intent: a filling that owes nothing yet (the Terms owe it first, say) would be severed before anything happened. 5.13.1 under L2's wording gives such a holder standing (none of its obligations is answered not met).

**The lead's reading.** The letter is silent on the empty case and DubLaw's lean is the only reading under which 5.11.5 does not sever a filling at birth; the text should say it rather than leave a reader to the vacuous truth. **Proposed wording (the lead's):** in 5.11.5, "once there has been at least one obligation to or from a filling and every one of them is met, the filling's tie to the agreement is at an end". Agreements, under the warnings; his word, since it is a rule about the way a filling ends.

## From the Dubsar lead's own read (relayed 17:47)

### D1. A leftover of the counter signature, wording

**The finding, as relayed.** The Statement's CDDL comment reads "content: never for kind 0, 1 or 3", and the "Not an Agreements act" paragraph "content with kind 0, 1 or 3", while the kind's own line says "kind 1 is not written, and never reused". Harmless, since a kind-1 Statement is no Agreements act either way; two "1"s to drop.

**The ground.** Line 1364 (the CDDL): "content: never for kind 0, 1 or 3"; line 1387: "`content` with kind 0, 1 or 3, or `role` with a kind other than 0, is not an Agreements act."

**The lead's reading.** Right: two leftovers of the removal of 28 December, missed by the lead's own check ("counter" was searched, the bare digit was not). Mechanical; the lead's to fix after the conversation, no word of his needed: "kind 0 or 3" in both places. Listed here so the record of the removal is complete.

### D2. For the codemeister: Identity's answer and Agreements' answers apart on one act (code, not text)

**The finding, as relayed.** When its scope allows, that the checker give Identity's answer and Agreements' answers apart on one act. Under Identity rule 7 an act whose binding is not held is unchecked for Identity; Kišib checks a draft before it is signed with the identity's key, and can only do so if Agreements' rules are still run and reported when Identity's answer is unchecked. If the checker folds the two into one verdict, Kišib signs blind or signs twice. No change to the text; a line in the checker's contract, or a no.

**The ground.** The frame's §5 (line 193): a verifier's answer is one word "given with its ground: the rule it is given under, and the acts it rests on"; (line 223) "a verifier that stops before it has followed every act an answer rests on answers unchecked, and says how far it followed." 5.7.7 (line 1477) already has two answers side by side on one act: "Identity's answer, not valid, stands beside it, as Identity's." Identity's rule 7 (line 541): "where the `binding` is not held, the act is unchecked".

**The lead's reading.** The text already answers it in principle: every answer names the rule it is given under, so a verifier's output is answers per rule, each with its ground, and 5.7.7 shows the parts' answers standing beside one another on one act rather than folded. What Dubsar asks is that the code keep that shape: Identity's unchecked on the binding beside Agreements' answers on the Statement's own rules, never one merged verdict. That is the codemeister's, a line in the core library's contract, and it costs nothing in the text. Not the Money session's (its scope is Money's formats); the lead carries it into the first post-merge session's brief and the state file's code notes, and tells the Dubsar lead so. No word of his needed, unless he wants a sentence in the frame's §5 saying that answers are per part and never folded, which the lead would not add unasked: the ground above already says it.

## From DubLaw's wave-1 session B (relayed 19:01; Dubsar pull request 96, `reports/dublaw/wave-1/B/report.md`, §9; read on the text at f9875d9f, sha256 b863dcd4…)

*Gathered after the pow wow of 17:49–18:18, under his rule of 17:39; to be brought at the next one. Agreements, under the two warnings. The Dubsar lead: "the framing is mine"; two of the session's readings (F9, F10) DubLaw takes as the letter gives them and sent nothing.*

### B1. 5.4.2(c) ends "as shown" where 5.4.3 says "as shown, or as anchored"

**The finding, as relayed.** 5.4.2(c) ends "the agreement is not dissolved, as shown", with no "as anchored", while 5.4.3 gives every answer of absence under it as shown or as anchored where the Terms name a record, and the frame says as anchored takes the place of as shown where an answer rests on the record. One word.

**The ground.** 5.4.2(c) (line 1439): "Not valid: the acts given do not meet the condition; a verifier MUST answer not valid, with the cMIP's ground, and MUST name the condition's cMIP; the agreement is not dissolved, as shown." 5.4.3 (line 1442): "Every answer of absence under this rule, not dissolved among them, is given as shown, naming the acts it rests on and, where the Terms name keepers, how many and which (rule 5.9.3), or as anchored where the Terms name a record (rule 5.9.5)." The frame, §5 (line 211): "Where an answer rests on the anchoring the Terms name, as anchored takes the place of as shown." 5.9.5 (line 1505): "an answer that rests on the record is given as anchored, in place of as shown (the frame, §5)."

**The lead's reading.** Right, and small. The frame's sentence already covers (c): where the Terms name a record, the acts given to the condition are the anchored ones (5.4.2(a) leaves the unanchored out), so the answer rests on the record and is as anchored by the frame's general rule. But 5.4.3, beside it, restates the rule for its own answers, so a reader of (c) alone answers "as shown" where the record governs. One phrase makes the two rules read alike.

**Proposed wording (the lead's):** 5.4.2(c) ends "the agreement is not dissolved, as shown, or as anchored where the Terms name a record (rule 5.4.3)." No rule moves.

### B2. 5.3.2: a signer named in `parties` who also fills a spot

**The finding, as relayed.** 5.3.2 says both that an assent filling a spot makes its signer no known party and that an identity that signed as a party is a known party whatever the words call it; a signer named in `parties` who also fills a spot is then a known party in one clause and a holder in the other. DubLaw reads it as counted once, as known; the letter could say so.

**The ground.** 5.3.2 (line 1433): "The known parties of Terms are the parties `parties` names as signers or as agreements, the signer of the Terms among them, and no one else: an assent that fills a spot makes its signer no known party, whatever the words say, and is read as rule 5.11 says; an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it." 5.11.3 (line 1522): "Each signer or agreement that fills a spot is a party in it from then on, the unknown party, and filling it counts in no other party's name: the holder is no known party (rule 5.3.2) … The two are two classes … and nothing turns one into the other but a new agreement." 5.11.2: a spot is filled "where the spot's cMIP names a signer, or an agreement by its root, as filling it"; nothing in the text bars a known party from being named.

**The lead's reading.** The letter's fault is one verb. "Makes its signer no known party" was written to say that filling a spot does not confer the standing of a known party; read strictly, it unmakes a standing the signer already has by its own party assent. The two classes of 5.11.3 are classes of acts and standings, not of identities: an identity named as a signer is a known party once, by its party assent, and where the spot's cMIP admits it, its filling is a filling, with the filling's obligations (5.11.5) and nothing of the known party's powers (5.11.4). Whether a spot's cMIP admits a known party is the cMIP's (task 22), and the text need not decide it. DubLaw's "counted once, as known" is right for every count of known parties (5.4.2(e), 5.5.1); if it also means that such an identity's filling is no filling, that is a reading the text does not give and the lead would not propose.

**Proposed wording (the lead's), two changes in one sentence of 5.3.2:** "an assent that fills a spot does not, by itself, make its signer a known party, whatever the words say, and is read as rule 5.11 says; an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it, and is counted once as such where it also fills a spot." Agreements, under the warnings: his word, since it says a known party may hold a filling.

### B3. For the suite's rewrite: v38's scenario 3.9am

**The note, as relayed.** v38's 3.9am, an agreement whose only party is "we are" and whose Terms "we use", cannot be signed under 5.2.1 (the signer must be among the parties named as signers, or the Terms carry `for`); DubLaw's vectors write it with `for` under 5.12.1.

**The ground.** 5.2.1 (line 1427): "Terms carrying no `for` whose signer is not one of the parties they name as signers are invalid … Where Terms carry `for`, their author is the agreement they are made for (rule 5.12.1)". 5.12.1 (line 1530): "it authors Terms, by Terms that carry `for` naming it. An agreement signs nothing: every act of an agreement is an act made for it".

**The lead's reading.** No finding on the text: the rule is as intended (no Terms are nobody's, and an agreement acts only through acts made for it). It is a line for the freeze test suite's rewrite: the scenario is written with `for`, as DubLaw's vectors write it, or it is not a scenario of this text. Noted for the suite; nothing to bring to him beyond the information, unless he wants the scenario itself reconsidered.

## Settled

*29 December, 17:49–18:18, the conversation ("Let’s pow wow"): every item above was brought to him and settled on his word, in the order L1, L2, LQ, P1, then P2, W1, W2 and D1 together; the edits are in `docs/mir/next/decided-edits.md` and the exchanges in the ledger ("Dubsar's reads of the rewrite are gathered first, the conversation after", its Then lines). On P1 he took the exclusion alone, without the lead's second half. D2 is the codemeister's, noted in `docs/state-of-mor.md`. Reads from other Dubs, if any come, are added below and brought the same way.*

*19:01: three more from DubLaw's wave-1 session B (B1 to B3 above), gathered and checked; to be brought at the next pow wow, after the morning's Money items or when he says. B3 is a note for the suite's rewrite, not a change to the text.*
