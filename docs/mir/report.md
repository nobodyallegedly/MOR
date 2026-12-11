# The MIR, Identity's part: report of session I2

*The scribe's, 11 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 1895b654 (I1's last commit). I1's report is in this file's history at 1895b654. One pass, placing answers already given: the answers to I1 and to the client audit (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, the MOR lead's, to check, but where it quotes him) and his words in the ledger's two entries of 11 December.*

## In plain words

Identity's first draft asked thirteen questions and set one apart; all are answered, and this pass writes the answers in. The chain signature stays out, because nothing needed it: the part no longer names it, and its format is kept in the companion. Where the part introduces the two keys, it now says why there are two: so that they can be kept separately, for safety, the chain key being single use and having no place in a client. An act a thief signed and another relied on stays valid, as rule 34 already says; nothing changes. The frame gains two sentences from the client audit: one in §3, that a client-conformance rule holds only in a client that is not taken; one in §7, whom the header's check protects. Its two markers that waited on Identity are changed. Nothing was stopped at: no answer, written, changes what a rule decides beyond its note.

## What I2 changed

| I2 | Item | In `MIR.md` | Written, listed or stopped |
| --- | --- | --- | --- |
| 1 | "Disputed" | §2, "Valid by reliance": its "to check" gone; "\"relied on, set aside\" stays Agreements' own (the frame, §5)" added | written |
| 2 | One "invalid", two words | §2's "Not valid" already says it, by the frame's gloss | written (as it stood) |
| 3 | Pending and unknown | unchecked with its reason, as it stood | written (as it stood) |
| 4 | Home receipt | §2: its "to check" gone; joins the words that are not his | written; listed for him |
| 5 | The chain signature | out: the type table's note, §4.6's last paragraph and §4.7's parenthesis no longer name it; format in the companion, 5.4 | written |
| 6 | "Nothing else MAY rest on it" | kept, as it stood | written (as it stood) |
| 7 | The cMIPs' words in tasks 1 and 3 | kept apart, as they stood | written (as it stood) |
| 8 | "Version" for the routes counter | kept; joins the words that are not his | listed for him |
| 9 | A route's stated cost | not in the part | listed for Envelopes' part |
| 10 | The tags | as written | written (as it stood) |
| 11 | "Reading and following the identity" | no definition added | written (as it stood) |
| 12 | The frame's two markers | §4: "(to check at Identity's part)" → "(Identity)"; §9, the identifier of a relay: "Identity's part names a home by its operator's identity (Identity); the rest is Envelopes' part (waits on Envelopes)" | written |
| 13 | "Recovery" | nothing | written (nothing) |
| b | Why two keys | §2, after **Chain key**: one sentence | written; set apart for him below |
| c | What a thief signed and another relied on | rule 34 as written | written (nothing changes); one line in the companion, 5.10 |
| d | F4 | the frame's §3, one sentence | written |
| e | F15 | the frame's §7, one sentence | written |
| f | The audit's rest | not written | listed below, where each waits |

By count: of the thirteen, 13 placed (5 with a change in the text, 7 standing as written, 1 nothing to write), of which 2 also listed for him (4, 8) and 1 listed for Envelopes (9); of the four beyond them, 4 written (b, d, e with a sentence each; c with none); stopped 0. The part's head now reads "second draft: the scribe's sessions I1 and I2, 10 and 11 December 2026" (mechanical).

Sizes (`wc -l`, `wc -w`): `MIR.md` 820 lines, 19,264 words (I1: 822, 19,231); the frame 163 lines, 5,515 words (I1: 163, 5,461; +54, its two markers and two sentences); the part 657 lines, 13,749 words (I1: 659, 13,768); `MIR-companion.md` 447 lines, 14,453 words (I1: 413, 13,060).

## For him to read

**The two-keys sentence**, set apart, as written in §2 after **Chain key**, from his two lines ("When we introduce the two keys, we need to make it clear that we came up with two keys SO they could be kept SEPARATELY for safety reasons." and "The chain key signature is single use, storing it in a client makes no sense."):

> There are two keys so that they can be kept separately, for safety: the chain key is single use, and storing it in a client makes no sense.

**The words that are not his** (the companion, 5.7): **home receipt** (draft 16's "receipt", qualified because the frame's receipt is Money's); **valid by reliance** (the scribe's wording for the frame's "valid" naming rule 34, draft 16's "disputed"); **version** (draft 16's word for the routes counter, kept though "version" left Agreements); **taken**, of a client (the audit's word, in the lead's two frame sentences, to check).

## Rule 32 against the sentence

Rule 32 still adds something: the sentence says why there are two keys; rule 32 is the client-conformance rule that acts on it (SHOULD keep them separate, from separate seeds and on separate devices where possible) and adds what the sentence does not say, that both seeds SHOULD be backed up. One tension, listed and not resolved: rule 32 addresses "Clients and key Modules" as keeping both keys, where the sentence says storing the chain key in a client makes no sense (question 1). Rule 32 is left as it is.

## Where the audit's rest waits

- **Development's part**: the client as its own kind of specification, published and seen by the network, the publishing only; Development rule 12's "cloning"; with Envelopes, a place on an act where a community could hang a link to a published client.
- **Agreements' part**: one sentence under the warning at its head, that how a theft is settled is in the cMIP the parties chose (the lead's, to check).
- **Money's part**: beside its rules 2 and 3, the window in which a taken signing key redirects the flow.
- **Envelopes' part**: a route's stated cost (I1's 9); with Development, the place for a community's link to a client.

## Flaws found

None stopped the session; each is listed, nothing written.

1. **When an acknowledgement must be made** (the stranger's second answer). Rule 34 keeps a left-out act valid by reliance where another identity acknowledged it, with no condition on when; only everyday check 2 says "before the escape". An acknowledgement signed after the owner's rotation, by an accomplice, would keep a thief's act valid by the rule as written. His "the vendor did everything right" speaks of one who relied before. Draft 16's rule, unchanged; question 2.
2. **Rule 32 and the sentence** (above; question 1).
3. **The stranger's five least understood**, all in lines this pass did not write: the frame's §2 binding line (I1's correction: "whose" unclear); "What stops a chain"'s "taken as valid and taken as absent"; its order naming "a fork" twice with two conditions; home receipt check 5's parenthesis and its "valid by reliance" with no acknowledgement; the frame's §7 matching, whose "(then, whose `for` is the act's)" names a field no common line carries. Rewording any of them could change what it decides: listed, not fixed (question 3).
4. **The part's head** still says how a line marked "to check" is read; no such line is left in the part (question 4).

## For the codemeister

1. No byte changed: no code, vector or key was touched; the hashes below are of a document.
2. The chain signature is out by his answer: type 16 and `chain-signature-payload` are not defined, the number never reused. Where `core/` or a vector encodes one, list it and change nothing until the part is read; its format is in the companion, 5.4.
3. `Spec::mir_file_hash` was run from a throwaway crate in the session's scratchpad depending on `core/` by path; it gives I1's tagged hash for I1's text at 1895b654 (`7b88cb7e…`), then the hash below for this one.

## For the header

The frame's §7 gains one sentence after "Client conformance: matching": the check protects the reader of a text another's tool wrote; where one taken client writes the text, its header and the act, they match, and the check sees nothing. No line is added; Identity's acts still carry none.

## For the Dubsar Suite

1. **The MOR2 case study**: the chain signature's format is kept in the companion, 5.4, as a record it may take up.
2. **A published client**: the publishing only is the core's, at Development's part; a link from an act to its client, and any tags, are for communities to build above.
3. **DubLaw I1**: unchanged by I2: a relied-on act is valid, naming rule 34; "relied on, set aside" is Agreements' own.
4. The incident and the audit's notes F12 and F19 go to Dubsar and the MOR2 case study (the answers to the audit), not to this part.

## What needs a choice

For the MOR lead, one batch, each with the scribe's lean and the principle line it rests on.

1. **Rule 32's addressee.** Rule 32 has "Clients and key Modules" keep both keys; the new sentence says the chain key has no place in a client. Keep rule 32 as it is, or say at a next pass that the chain key is kept by a key Module? Lean: keep it as it is; the sentence gives the purpose, rule 32 the conformance, and the air-gapped chain key Module of rule 29 already holds the chain key. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **An acknowledgement made after the rotation.** Rule 34 sets no time for the acknowledgement, save the escape's "before the escape". Lean: read draft 16's record (its reasoning, "reliance is a deliberate act") first; if it answers, nothing to write; if not, it goes to him, since it reads against his "the vendor did everything right". Principle: "Protect the unknown parties."
3. **The stranger's five.** Leave the five sentences as written. Lean: leave them, each being a rule's wording, and a rewording is a change. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
4. **The part's head sentence on "to check".** Lean: drop it at the next pass, none being left. Principle: "Yes, the core documents should only state the bare minimum."
5. **"Taken" in the frame's two sentences.** Lean: keep the audit's word, as the lead's sentences have it. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."

**Only Nobody, allegedly, can answer**, set apart, no lean: does the two-keys sentence above say what you meant?

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/` as pushed, 96 tests, all pass:

- the thirteen and the four beyond them each a row of the companion's 5.10;
- "chain signature" 0 in the part;
- I1's forbidden words, whole words, case ignored, 0 in the part: "collective", "grant key", "scoped key", "keeper's record", "keeper", "stake", "clock", "time", "MICS", "grant", "scoped", "void", "contested"; and as I1 left them: "version" 12 (the routes counter), "disputed" 1 (§2's quoted old word), "pending" 1 and "unknown" 2 (the cMIPs' words);
- no "to check" marker left in the part;
- every answer word of the part's §2 in the frame's §5 list, save "valid by reliance" (a qualified "valid", item 1) and "not an Identity act" (the frame's one wording);
- every quotation of him in the part, the companion and this report word for word in the ledger, typos and capitals kept (his "if" for "it" of 29 November; "SO", "SEPARATELY");
- nothing forbidden in `MIR.md`, the companion or this report: no onion, IP address, URL, at-sign, bech32 string or secret; no hash literal in the frame, the part or the companion; no line ends in a space; no tab;
- only `docs/mir/` touched since 1895b654; the frame 163 lines before and after, changed on four lines only: §3's and §7's (one sentence appended each) and the two markers (§4, §9).

**The standing check**, as I1 ran it: no bold term was added to or removed from the part (185 distinct); the human words new in the frame are "taken" (the lead's sentences) and "safety" in the part (his).

**The stranger**, a fresh Opus 5.5 given the frame and the part alone, that had seen neither the ledger nor the prompt:

1. Why two keys: the signing key signs everyday acts and never adds to the chain; the chain key, post-quantum, is committed in advance, revealed once and used once to sign a rotation; they are separate "so that they can be kept separately, for safety", so a stolen everyday key can be replaced by an owner holding a chain key the thief never had. As the part means it.
2. A stolen key's act another relied on: valid, naming rule 34, "valid by reliance", where the rotation left it out or disowned it and the acknowledgement counts (an act, signed with the acknowledger's signing key, kept by its signer's chain); unchecked where that acknowledgement is bound to a rotation not counting yet; passed over for latest values. It found that rule 34 sets no time for the acknowledgement (flaw 1).
3. Understood least: the five of flaw 3.

## The hashes

Of `docs/mir/MIR.md` at this pass's last edit of it (9964fac; no later commit changes it), computed last:

- tagged, by `Spec::mir_file_hash`: `988c5b31825a9d7a9264bb69070007575a0343979a2ee1443e014e99a3bf99bd`
- plain, by `sha256sum`: `eb9b020e73681b4d0adab86711fd53116afa60bd368fb8bb3c96173c8577533f`
