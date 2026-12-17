# A stranger's five answers on Identity

*I read only the new frame and the Identity chapter of `docs/mir/next/MIR.md`, at commit ca3eedc, and nothing else.*

## 1. What an identity is, and what its two keys do

An identity is the act id of its genesis act. It never changes, and every act it signs names it as signer (frame, §3, One signer; Identity, Definitions, Genesis). Behind it runs the identity chain: the genesis at position 0, then rotations, each naming the one before it. Those chain acts say which signing key is in force, where the homes are, and what of the identity's earlier acts is kept. The signing key signs all of the identity's everyday acts and never adds to the chain (rules 6 and 7). The chain key signs rotations and nothing else, and only once: each chain act commits the hash of the next chain key, and the rotation it signs reveals that key (Definitions, Chain key; rule 29).

## 2. A rotation that leaves an act out

The text itself gives a case (rule 13). A thief takes the signing key and signs a routes act that sends the identity's inbox route somewhere else. The owner then rotates with the chain key. The rotation's kept tip for that sequence names the owner's last genuine act, so the thief's later act lies outside the rotation's kept ancestry.

Rule 35 gives a second case. The owner forgets one sequence, for example one kept on another device, and the rotation names no kept tip for it. That sequence is "left out whole".

**What a verifier answers:** **not valid**, naming the rotation (rule 34: "A verifier MUST answer not valid for an act left out or disowned, naming the rotation"). The answer is not "invalid": the act's own bytes are fine (frame, §5). The text adds some limits:
- **Unchecked, not "not valid", until the lines are rebuilt.** The verifier may say "not valid" only after it has rebuilt the line of every kept tip of the rotation and found the act in none of them. Until then the answer is unchecked (rule 5, the paragraph of answers; Identity §6, A shorter proof that an act was kept).
- **No rotation yet.** Before any rotation has judged it, an act bound to the latest chain act is "valid as shown: it may yet be left out" (rule 34).
- **Acts resting on it.** Rule 34 says that what rests on a left-out act belongs to the resting act's own layer. The frame names one outcome: in Agreements, such an act is **disputed** where another party's act rests on it (frame, §5, disputed).
- **Rule 33.** If a kept tip does not fit, it keeps nothing, itself included. The rotation stays valid even so.

## 3. A successor named, and a recovery

The text answers this directly. Identity has **no succession**: "no act of this part makes an identity another's, and no one acts in an identity's name". Its only **recovery** is "the escape with both keys; there is no other" (Identity, Definitions, Succession and recovery; rule 53).

**Who may act:** only the owner, meaning whoever holds the current signing key and the last committed chain key (Definitions, Owner). Naming someone else gives them nothing:
- A link gives no authority (rule 16).
- An end that points elsewhere (the transfer) "gives no authority and moves nothing" (rule 31, The end).
- `for` lets an act be made only in an agreement's name, never in a person's name. "a person's acts are signed by that person's own keys", and an agent must be a mandate built as an agreement from the start (frame, §4, `for`, with its stated cost).

**What happens when a key is lost:**
- **Signing key lost, homes alive.** The chain key can still sign a normal rotation that binds a new signing key (rules 27 and 28).
- **Signing key lost, homes gone.** A homeless rotation without an endorsement can still move the identity (rules 46 to 49). Where no audit exists and the move rests only on the verifier's own failed attempt to reach a home, nothing binding may rest on it again (rule 52, stated cost; rule 55).
- **Both keys held, homes refusing.** The escape with both keys always gets out (rule 53).
- **Both keys lost.** The owner "has no act left in the core" (rule 32, stated cost).
- **Both keys stolen.** The thief is the owner (Definitions, Owner, stated cost).
- **A device-bound home policy and a lost device.** This can lose the identity (rule 24).
- **Chain key lost, signing key kept.** The text does not say this case outright. As I read it, no rotation is possible any more, but I am inferring that.

**What is judged:** only signatures, commitments, receipts, objections and the other evidence. A verifier "reads no reason into" a rotation (rule 26).

## 4. Two competing rotations at one position

Two rotations compete when they reveal one chain key, or name the same chain act at key 0 (rule 29). **The home rule in effect before that position decides** (rule 40; rule 42: a change of rule or homes made inside the fork waits). That rule is either the declared one (rule 2) or the default (rule 41). Each home receipts the first valid rotation it holds (rule 30).

What the verifier answers in each case the text gives:
- **One rotation meets the rule.** It is the chain act there, and the other is **not valid** (rule 40). A client shows the loser as not valid, naming the winner (A fork of the identity chain). Acts bound to the loser fail rule 7, which says "can no longer count" and so **not valid**. A home that receipted the loser is outvoted, not dishonest (rule 43).
- **Neither meets the rule yet.** Both are held, and the earlier chain act stays the tip. The answer is **fork**, naming both (rule 40). Acts bound to either are **unchecked**, naming the fork (rule 42).
- **One operator receipted both.** Neither receipt counts while the conflict stands, and both are shown (rule 44). If the other homes still meet the rule, their rotation counts. If they do not, the position is "a fork none resolves while the conflict stands". If the conflict survives the operator's own rotations, the home is **proven dishonest**, and the verifier must name the operator and the position (rule 45).
- **A self-hosted identity.** Two rotations at one position are "a fork nothing resolves". No rotation counts there (rule 4).
- **A normal rotation against a homeless one.** The old homes' rotation always wins, and the homeless one is **not valid**, naming it (rule 54). The exception is an escape endorsement that lists the old homes' rotation as abandoned (rule 53).
- **Two final homeless rotations.** These, and a fork under the home rule or of provisional homeless rotations, appear only as reasons a chain stops (What stops a chain).
- **The way out of a deadlock.** One endorsed homeless rotation with the same chain key, listing both as abandoned (rules 29 and 53). Abandoned rotations never count afterwards. Acts bound to them are answered as rule 34 answers a left-out act (rule 7; A fork of the identity chain).

Under either form of the home rule, "at most one of two competing rotations can ever count" (rules 2 and 40).

## 5. The five sentences I understood least

1. "For these four kinds one such entry is enough, and the act may carry more, each naming an act; two Identity acts naming one act so are a fork of that chain as Envelopes reads it, which Identity reads as normal and on which nothing of Identity turns."
   I could not tell whether a verifier must still answer "fork" here (the frame, §3, Chains, says it MUST), or what "reads as normal" means in the closed list of answers.

2. "A receipt is an everyday act of its operator, and the operator's later rotations apply to it as rule 34 says, save that no rotation of the operator makes not valid a receipt under a cosigned log summary, and that a receipt that counted toward the home rule at a position keeps counting there, and stays valid, whatever the operator's later rotation keeps, disowns or abandons; every other receipt outside the operator's later counting rotation's kept ancestry is not valid."
   I could not tell when "counted" is judged, or by which verifier's evidence. I also could not square it with rule 44, where a conflict ends because the operator's rotation makes one receipt not valid.

3. "It is also the way out of a fork of two rotations revealing one chain key (rule 4; rule 44; rule 40), the endorsement listing both as abandoned; an abandoned rotation never counts afterwards, and acts bound to it are checked by the everyday check of rule 7."
   Rule 7 sends these acts back to rule 34. I could not tell which rotation's kept ancestry decides whether they are left out: the homeless rotation's, presumably, but no sentence says so.

4. "An answer that rests on the verifier's own failed attempt to reach a home is given as shown, naming the attempt; reading and following the identity MAY rest on such an answer, and nothing else MAY: for every other purpose it is unchecked until it no longer rests on the verifier's own attempt."
   I could not tell what "reading and following" covers, or how one answer can be "as shown" and "unchecked" at once when a verifier must give one word.

5. "What a verifier fetched at those homes is an input like its own attempts: a link decides nothing binding, and its standing from one verifier's fetch is never needed for anything binding."
   "Binding" here seems to mean "legally committing", not the `binding` field. I could not tell which purposes count as binding, nor what a private link's "sealed form" is, since the chapter never defines it.
