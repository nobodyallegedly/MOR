# The rewrite: the frame. Report

*A record of work, the writing session's, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. The frame is `docs/mir/next/MIR.md`; its companion `docs/mir/next/MIR-companion.md`.*

## In plain words

The frame was written again from the ground up, by a session that did not open the current frame. His §1 to §3 stand at its head, word for word. From there the frame says, in the code's own byte formats, what an act is made of and how it is checked; how acts follow one another in a signer's sequence and on a chain; how order is read from knots; which six fields every layer reads the same way; the closed list of words a verifier may answer with, and what each means; what a socket is and what no cMIP may break; what the header is for and who reads it; what the three verbs name; and which technical parameters are still open. It carries no reasons, no history, no examples and no warnings; those are the companion's, and the warning on Agreements is at Agreements' head.

Two fresh sessions then read it: one with the current frame beside it, to find every rule of the current frame in the new one or list it as dropped or missing; one with the new frame alone, as a stranger. What the compare returned as data (the task table's rows, the header's six common lines) was copied into the frame as data, changing nothing else. Everything else that the compare or the stranger found is in this report, not in the frame.

## What the frame holds

- **§1 and §2**: his, word for word.
- **§3, his definitions**: his, word for word. Then, mine: Encoding and conventions (deterministic CBOR, keys, tagged hashes, canonical text); The shape of an act (the array, the outside's seven keys, the locked bytes, the inside's twelve keys, the signature, the act id, the opening order, the payload, fresh values); Sequences (the three checks, the running summary); Chains (root, predecessor, order inside and across chains, fork); Order (knots, shown after, anchoring read only by Agreements, the stated cost on absence); Public and private.
- **§4**: the six common fields, `prev`, `objects`, `acks`, `refs`, `for`, `text`, with their keys and how each is read.
- **§5**: the closed list: valid, not valid, not an act, not an act of that layer, unchecked, not shown, shown, fork, disputed; the two qualifiers as shown and as anchored, never both; four rules on every answer.
- **§6**: task, socket, cMIP, Module; answers with their ground; declared tasks only; what no cMIP may break; the default; a specification by fingerprint; one included commentary (no registry); the one numbering and the task table.
- **§7**: header, template, text first, two client conformance rules, the six common lines by name, one included commentary; relay program and relay; the three verbs; six rules on transport.
- **§9**: the seven fingerprints; the founding schemes; the lock; how an act is anchored (open); the nesting depth.
- No §8. The number is not reused.

## Where the ledger wins over his §1 to §3

No definition of his was overwritten: his file of 17 December already carries the knot, the anchoring and the hint as the ledger has them. Three things stand beside his §3, from later entries, and are listed here because they change what a reader takes from it:

1. **"not an act"** (14 December) joins the answers beside his "not an act of that layer". His Closed formats definition points only to the second; §5 holds both.
2. **Any act can be anchored; only Agreements reads an anchoring** (17 December, 14:58). His Anchoring definition says what an anchoring is; §3 Order adds those two sentences and no more.
3. **Order inside a chain and across chains** (17 December, 08:17). His Knot definition says knots order acts; §3 Chains carries the lead's rewording of Envelopes' rule 16, which the ledger records as arrived at.

Two things in his §3 the frame leaves as they are and reports: the word "time" stands twice in his Anchoring definition (the ledger's own wording of 08:20), nowhere else in the frame; and his definitions cite "rules 7 and 8", "rule 4" and "Identity, rules 1, 5 and 27", which are the current chapters' numbers, not this frame's.

## What the ledger does not say

Each "(open: the lead)" in the frame, with where it stands:

1. **§3, Opening.** The answer's word for an act whose locked bytes, key and commitment do not agree: the frame says not valid. The ledger gives the words of the list and says nothing of this case. (The current frame, the compare reports, says "invalid", a word the ledger does not have.)
2. **§4, `acks`.** The ground note lists it among the common fields and the code has it at key 7; the ledger's record of Envelopes' part (11 December, a record of work) says it was removed from that part; the compare reports that the current frame marks key 7 as not written. Whether the field stands, and what a layer reads from it beyond order, is not in a decision.
3. **§6, the task table, tasks 1, 2, 3, 4, 5, 6, 16, 17: the socket column.** The current table, the compare reports, has no socket column and says tasks 1, 3, 6 and 11 are "asked another way"; the ledger says a task is a socket and every field that names a cMIP is a task. Which field carries each of these tasks, or whether some have none, is not in a decision.
4. **§9, the founding schemes.** Whether a post-quantum scheme is specified in this version: the ledger of 6 December says not yet, and names where it is looked at.
5. **§9, how an act is anchored.** Where the proof that an act was pointed at a record is held, and by which act: the ledger of 17 December withdraws the lead's account and records that nothing of his said it.

Not marked open, because the frame says nothing where the ledger says nothing: the human-readable forms of a hash (the compare reports a whole subsection of the current frame on them, "Written for people"); the header's least form (its first and last lines, the block per act, the separators); the running summary's test vectors; a bound on an act's length.

## The compare

The compare was made by a fresh session given the current frame (lines 1 to 335) and this one, and the ledger to name a decision for a dropped rule. Its tallies, as it gave them, and its list, are in `docs/mir/next/compare.md`, copied from its report without change.

- **Found**: 132 of the current frame's rules, whole or in part (99 whole, 33 in part: the rule is there, a piece of its wording or a case is not).
- **Dropped, with the decision**: 3. The frame's §8 warning ("A sweep for what is out of place: each agent in its own chapter; the frame's warning goes", 14 December). How an anchoring is named being Envelopes' ("'Anchoring' is the pointing; what is pointed at is the record", 17 December). The core asking of a relay only the lodge, the relay and the fetch, replaced by "no rule requires a relay to answer or accept" ("A shared language for transport, defined by the relays", 29 November, its fourth question).
- **Missing, no decision found**: 69. The largest groups: the subsection "Written for people" (seven items: the bech32m form, the label table, the reader's refusals, no form for a secret, the where-it-lives form, bare hex, a cMIP's own label); the header's least form and the block matching (the first and last lines, `act` N, the separators, "shown, not compared", matching and not matching, the block criteria, positions shown from 1, `prev` and `refs` never a stand-on line); §5's words and rules the ledger does not carry (invalid, and "not valid is not invalid"; dissolved and not dissolved, met and not met, settled and not settled as answers; per anchoring; relied on, set aside; the rail's four words kept apart; a reader that stops answers unchecked and says how far; who stated an answer about the world; value moved only on a receipt; two layers' answers shown each as its layer's); §6's guarantees the ledger does not carry (a status or money record counts only with something the beneficiary could not produce alone; a protection over a party needs that party's signature to change; a Module signs nothing, holds nothing, is paid nothing; many cMIPs may compete and the signer chooses; a task's parameters); encoding details (floats in half, single or double with NaN payloads; how levels are counted; a two-byte simple value; tags and simple values carried and never read; CDDL as the notation; null never written for an absent field; the uint range; a signature inside a payload; no length bound; a tag is a fixed string; plain SHA-256 only where a text says so); a verifier holding two copies of one act id that differ in signature; a chain may branch and merge; `prev` required on an everyday act; position and summary checked at a kept tip, not act by act; an encryption key needs no text; the client conformance on `refs` (hold a public act referenced, name its signer); a relay operated by an identity, homes and keepers as relays in roles; nothing a relay says is trusted unless signed; a relay's identifier is its operator's. None of these was dropped by a choice of this draft: the ledger entries named by the ground note do not carry them, and the draft was to write from the ledger and the code and nothing else.
- **Added**: 47 rules or definitions with no counterpart in the current frame, each from the ledger or the code; the compare's list names them by line.
- **Definitions, word for word**: his §1 to §3 are byte-identical in both. The title differed ("MIR: MOR Inscribed Rules") and was copied as data. Later definitions the current frame words differently (chain, root, Text act, reference, task, socket, cMIP, Module, header, template, relay) are listed in the compare; the frame keeps its own, written from the ledger, and the differences are for the lead.
- **The task table as data**: the current table's numbers, layers and names were copied into the frame; task 11 is Agreements' (17 December). One name differs: the current table calls task 3 "Outside link proofs"; the first draft had "link to another protocol" from the ledger of 11 December; the current name was kept as data.
- **The common fields as data**: `prev` 2, `objects` 3, `refs` 8, `for` 11 and `text` agree; `acks` 7 is the conflict listed above.
- **The header's common lines as data**: the current frame's five lines (the act's own id, the signer, the kind, the text, the chain) and the `for` line were copied in the current order; the first draft lacked the act's id and the text lines. The cMIP line (fingerprint, with its tasks) is the ledger's ("The header's lines, one by one" and "No authors line", 29 November) and has no common line in the current frame, which gives a cMIP's fingerprint only inside the kind line of cMIP-defined types.

## The stranger's five answers

A fresh session given the frame alone.

1. **An act**: any signed object, a few bytes signed by exactly one identity; three parts, an outside a relay can read, a locked inside, a signature; one deterministic CBOR array; the inside names its specification and type and, in a sequence, the act before it; named by its act id, the tagged hash of the encoded outside only, never by a place. Right.
2. **The answers**: every word read as the frame means it, the qualifiers included; it found "not an act of that layer" and "fork" unbolded in §5 (they are his §3 definitions, bolded there) and "valid: the core can verify it" vague beside its longer sentence.
3. **A socket**: a task is one question left to a cMIP, a socket the field naming the cMIP; at most one cMIP; an empty socket takes the layer's named default; a missing cMIP gives unchecked; a cMIP may add rules and not relax the core's; the seven things no cMIP may break, listed right.
4. **The header**: lines at the head of a Text act, each the human translation of one field, written from the bytes; read by the client and through it the person; no verifier reads it; the client writes and checks every line; a mismatch is the client's call. Right.
5. **Least understood**: "stop" in his §2 ("Each stop lives where its act lives"), undefined; the opening-failure answer and its open mark; "rotation" and "disowned" in disputed, undefined in the frame (they are Identity's and Agreements'); which fields the stand-on line's two pointers are; "A task is a socket" read as contradicting the definitions above it. It also noted: no §8; "rules 7 and 8" and "rule 4" name no part; §1's "six parts" against §9's "seven chapters"; the `prev` row not marked required against the signer's-line rule; the mandate stated cost only half followed.

## The check

By script, on the frame as pushed: no line ends in a space; "clock", "MICS" and "MIP" appear nowhere; "time" appears on one line, his Anchoring definition, and nowhere in the new text; no hexadecimal string of 40 or more characters, no onion address, no port, no URL, no address, no personal name or nickname; only files under `docs/mir/next/` differ from main; 87 bold terms, of which 82 are bolded once. Bolded more than once, five: "act" (his §1 and his §3, both his); "shown" and "unchecked" (his §3 bolds them as pointers, §5 defines them); "Included commentary" (his §1 defines the label; the two commentaries of §6 and §7 carry it as their label); "fork" (twice on his one line). None of the five is in the new text alone.

## Questions for the MOR lead

Each with my lean and the principle line that settles it. Nothing here is decided.

1. **The opening-failure word.** Locked bytes, key and commitment that do not agree: not valid (held fully, fails a check the core makes) or a word of its own, as the current frame's "invalid"? Lean: not valid; the ledger gives one word for every check the core makes ("Valid: the core can verify this"). Line: "Agreed. Whatever the verifier can do alone is always best."
2. **`acks`.** Keep it as a common field at key 7 (ground note, code) or drop it (the record of Envelopes' part, the current frame's "not written")? Lean: keep, since the code carries it and the ground note lists it; its reading beyond order stays each layer's. Line: "Nothing is ever updated, it's new acts."
3. **Tasks without a socket.** The current frame says tasks 1, 3, 6 and 11 are asked another way; the ledger says a task is a socket. Lean: every task names its socket in its layer's part, or is not a task; the table's socket column fills from the parts. Line: "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"
4. **"Written for people."** The human-readable forms of a hash: a subsection of the frame, or a client's matter, or a cMIP's? Lean: not the frame's; no verifier reads a bech32m string, and the frame says a verifier reads fields. Line: "Whatever the verifier can do alone is always best."
5. **The header's least form and the block matching.** Rules of the frame, or the client's conformance text in Dubsar? Lean: the one rule the frame needs is written (each act's lines found in the header as the fields state them); the form of the lines is client conformance and can stay in the frame as such if he wants it checked by eye. Line: "It's 'I need to know this to decide' so 'what is needed in order to decide must have the human translation of the bytes'"
6. **Three word pairs as answers.** Dissolved and not dissolved, met and not met, settled and not settled: words of the closed list, or the ground of valid and not valid? Lean: the ground, as the frame has it; the ledger makes valid the one word for every check in Agreements. His line that cuts the other way is noted: "an agreement either exists or not. dissolved, not dissolved. obligations are met or not met." Line applied: "Agreed. Whatever the verifier can do alone is always best."
7. **Guarantees in "What no cMIP may break."** The current frame lists two the ledger entries do not carry (a status or money record counts only with something the beneficiary could not produce alone; a protection over a party needs that party's signature to change). Lean: write them back, as they protect the unknown party and the known parties' signatures. Line: "Protect the unknown parties." and "The known parties are protected by their signatures, or the signature scheme they agreed to."
8. **`prev` required on every act outside the identity chain.** The code allows an empty array; the current frame makes a missing `prev` not valid act by act. Lean: the shape stays the code's; the sequence rule makes a missing `prev` not valid where the sequence is held. Line: "Nothing is ever updated, it's new acts."
9. **Two copies of one act id differing in signature.** The current frame keeps the one with a valid signature. Lean: the act id is the outside's; the signature is checked; the rule follows from the two without a sentence of its own. Line: "Are you creating rules for exceptions that are covered by logic?"
10. **A relay operated by an identity; homes and keepers as relays in roles.** Lean: "a relay is a server running a relay program" is enough for the frame; its identity and services are Agreements' (29 November). Line: "Should every relay… is rarely a yes."
11. **His pointer bolds.** "shown" and "unchecked" bolded in his §3 and defined in §5. Lean: leave his text; the check reports it. Line: "please, use my language, it was precise for a reason, to avoid falling in traps..."
12. **The encoding details the current frame carries** (float forms, tags and simple values, null, the uint range, no length bound). Lean: the code is the rule and the frame states what the code checks; the rest is Development's conformance vectors. Line: "Agreed. Whatever the verifier can do alone is always best."

**Only he can answer**, no lean:

13. The word "time", twice, in his Anchoring definition of 17 December.
14. Whether the frame carries a task that has no socket at all, and if so under what word (§6, "A task is a socket").
15. Where the proof of an anchoring is held, and by which act (§9).
16. Whether a post-quantum signing scheme is named in this version (§9).
17. Whether task 3 keeps the current name "Outside link proofs" or takes one from the entry of 11 December on the link.

## The counts

| what | count |
| --- | --- |
| lines | 221 |
| words | 5,832 |
| MUST (his 2, mine 22) | 24 |
| MUST NOT (his 4, mine 2) | 6 |
| SHOULD | 0 |
| MAY (his 0, mine 8) | 8 |
| stated costs | 2 |
| included commentaries | 3 (his §1 defines the label; two are mine) |
| bold terms | 87 |
| open marks | 12 |

## The hash

`sha256sum docs/mir/next/MIR.md`, computed last:

`41832b71b8a646f81d89efa6e044f9876de57ba774911c1c9f65973257214547`
