# stand-in: fetching from a keeper, waits for the MICS

*Draft 26, 5.8.1: "it accepts the lodge, relays the act and lets clients fetch it (the MICS's three verbs, §2)"; §3.6 **Unchecked**: "the answer of a keeper the Terms name, which cannot be reached". The MICS's version 37 "was written for an earlier text of Agreements" (§2). What a fetch answers is the MICS's; not written for draft 26. Swapped when it is.*

Every K9 rule of this session turns on telling apart two answers the core names and does not define. The stand-in's three fetch answers, per keeper, per act id:

- **holds**: the keeper served bytes, and their fingerprint is the act id asked for.
- **does not hold**: the keeper answered, and served nothing under that id; or served bytes of another fingerprint (KN-R7).
- **cannot be reached**: no answer (refused connection, timeout, the keeper gone).

**Open for the MICS (INFERRED, friction F1):** whether "does not hold" is a signed answer of the keeper or only the absence of bytes; how long a verifier waits before "cannot be reached"; whether a keeper that answers "not yet" (lodged, not yet relayed) is "does not hold". A keeper that lies "not held" for an act it holds makes K9 answer **not valid** where cross verification is asked: the omission the sixth attack found, now at the fetch.
