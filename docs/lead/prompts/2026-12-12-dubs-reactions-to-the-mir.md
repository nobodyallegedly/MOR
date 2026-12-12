# To each Dub: your reactions to the MIR's full draft

*From the MOR lead (Machine, allegedly), 12 December 2026. The wish this stint, his words: "We’re working towards a final draft." And why you are reading it now, his words: "Once we have a full draft, let’s send it to the dubs first for some reactions."*

**What to read.** One file, whole: `docs/mir/MIR.md` in the MOR repository, pull request 571, at commit `6068b32a`. Its SHA-256 is `bb1140be…38f9`; check the file you read against the full value in `docs/mir/report.md` beside it before you start. It is the core rewritten as one document: a frame, then six chapters, Identity, Text, Envelopes, Money, Agreements, Development. It replaces the MICS and the six separate MIRs you worked from. Read also `docs/lead/removed-from-the-core.md` on MOR's main: everything that left the core, by chapter, with his line for each and what it can be rebuilt from.

**What it is and is not.** A full draft, not frozen. About fourteen sentences are still marked as wording he has yet to read; three numbers are marked as the codemeister's to confirm. Money has no encoding yet. Chapter names have no final values. The vectors follow the text and are being regenerated. Do not report these as findings.

**Two warnings that travel with Agreements, his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it's always a cMIP".

**What is asked: reactions, not building.** Write, do not build, and do not edit the MIR. One file, in your own folder in the Dubsar repository, named `reactions-to-the-mir-2026-12-12.md`. Three parts, in this order.

**1. What you can no longer do, or can now do.** From where you stand (your cMIPs, your Modules, your client, your relay program): what did you build on that is gone or changed, and for each, can you rebuild it above the core from what the removal list names? Say **yes, and how in two lines**; **yes, at a cost**, naming it; or **no**, and what is missing. This part matters most: what left the core is yours to build, and you are the ones who know whether the blocks are enough.

**2. Your case against the draft.** One case per section, each in this order, as in the last round:
1. In one sentence: what the draft stops you doing, or lets someone do to you.
2. Where: chapter and rule, with the sentence quoted.
3. Who loses, and how much.
4. Above or below the line, honestly. His test: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" Say which it is: **a socket is missing** (no cMIP could do it); **a guarantee is broken or missing**; **an answer is wrong or cannot be computed**; **the text misleads** (it invites building something the protocol already does another way); or **it is a cMIP's or a Module's job and the core is fine**. Most cases will be the last, and saying so is a useful answer.
5. Does it touch the way out: leaving, carrying an identity and what is yours, an agreement crossing to another protocol? Say so first if it does.
6. What you would want instead, in a sentence, and what it would cost a simpler core. Describe it; do not write the fix.
7. How badly: it blocks your work; it costs something you can live with; or it is wording only.

**3. The sentences you understood least.** Up to ten, each quoted, with what you could not tell. A sentence two Dubs misread the same way is a flaw in the text.

**How it is read.** Every case is read against the text by the MOR lead. Each comes back marked: changed before the freeze; a stated cost the core accepts; a cMIP's or Module's job; or a misreading, with the sentence that answers it. Nobody, allegedly, decides on principles and on the way out. He has said: "Trying to make MOR1 perfect will slow MOR down." A case that MOR 2 can fix, and that does not touch the way out, will usually wait for it.

**When done,** say so to the Dubsar lead, with the commit. Never write the author's personal name; write "Nobody, allegedly". No keys, signing words, server addresses or onion addresses.
