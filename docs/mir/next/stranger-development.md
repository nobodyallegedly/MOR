# The stranger's read of the whole new MIR

*A fresh session's answers, given the new MIR alone (docs/mir/next/MIR.md after the restore of Development) and nothing else. A record of work, no decision.*

**1. What a specification is, and how a verifier finds the one an act names.**
A specification is "a text that defines kinds of act and the rules they are read by": either a chapter of the MIR itself, or one published as Development's part says, such as a cMIP, a Module, a unit, a signature scheme, a relay program or a client (§3 of the frame; Development §2). A published specification is its specification act (Development type 0, whose field 9 names the Text act holding its words), and it is named by that act's act id and nothing else: not by the hash of its words, not by any word in it, not by where it is found (Development rule 1). The MIR is named by its root, and each chapter by a fingerprint computed from its own text; an act names its specification at inside key 0 (`spec`), and sockets and other fields name specifications the same way (frame §9; Development rules 1 and 26). The verifier must read the specification from the specification act it holds under that act id, or from the chapter text it ships whose name matches, and from no other copy, list or registry; two specification acts with identical words are still two specifications (rule 1, rule 17). If it holds neither, the specification is "not held" and every question it answers is unchecked; if the named act is not a specification at all, the act is unchecked to every verifier. How the verifier gets hold of the act over the network is not given: rule 11 says only that a client "MAY fetch a specification by its fingerprint", and transport is unspecified (frame §7).

**2. What a verifier does with an act under a cMIP it has not adopted.**
It first runs every check the frame and the parts can make from the bytes without the cMIP. If one of those shows the act invalid (a non-canonical text field, for example), that answer stands (Development rule 10; Envelopes rule 30). For every question that cMIP answers, and only those, it answers unchecked and names the cMIP. It must not answer not valid or invalid just because the cMIP is not adopted, and holding the specification act does not count as adopting it. A client never signs, pays or accepts anything under it (frame §2; rule 13). Two things in the text cut across this:
- Text rule 4 says a text format the verifier lacks "makes nothing unchecked".
- Identity tasks 1 and 3 are asked "by the cMIP the reader adopts": with none adopted, task 1 "is not asked", while task 3 answers unchecked.

The document also moves between "does not hold", "does not implement" and "has not adopted" for this situation (frame §5 and §6, Envelopes rule 30, Development rule 10). It does not say whether these mean the same thing.

**3. What "a rule names its machine" obliges, and of whom.**
Rule 22 lets a specification (it is a "MAY") publish any of its rules as a verification rule. The rule goes in an entry of field 6 that names the rule's bytes by their work hash and the machine they run on by fingerprint; the bytes are found through a bake carrying that work hash and checked against it (Envelopes rule 21). The obligation falls on the verifier:
- If it has adopted the machine and holds the bytes, it MUST run them on that machine, over what the machine's specification says a rule is given. It MUST take the output as the rule's answer, in the specification's own words, given as the ground of an answer in the frame's words.
- If it has not adopted the machine, or lacks the bytes, it answers unchecked for what the rule computes, naming what it lacks, and for nothing else.

Under rule 23 the published rule decides over the specification's words, and under rule 24 a mismatch between them is a bug, mended by a new specification. A machine is a Module, named as any Module is; the core fixes none, and the length of the bytes and their step budget are the machine's. The text does not say:
- how a verifier recognises that a named Module is a machine (no kind or field marks one);
- what happens if the fingerprint names something that is not a machine.

Also, the check rule 22 points to, Envelopes rule 21, is itself marked client conformance.

**4. How a chapter is named, and what a successor changes.**
There are seven chapters: the frame and the six parts. Each is named by the fingerprint of its own text under rule 26's recipe: the tagged hash, tag `MOR/spec`, of the deterministic CBOR map `{ 0 => 4, 9 => text }`, the text being canonical text cut from the document exactly. The frame starts at the first byte. Each part starts at its `# <Layer>` heading line. Each chapter ends before the line break that ends its last line, and the two line breaks between chapters belong to none. The root is the same recipe over the whole frozen text; the values are fixed at the freeze, and a verifier must compute them itself from the text it ships. A successor is another document with another root, seven names of its own and new specification names (rule 27). If it reuses MOR's formats it MUST use a different tag prefix in every tagged hash, so that no act is valid in both protocols. Nothing crosses over or is reinterpreted: an identity leaves by its end (the transfer), an agreement by dissolution here and new Terms there, and what is owed is settled here or stays owed here. A verifier of this document reads a successor's acts as naming a specification it does not hold, so they are unchecked. Rule 6 adds that a successor "may add tasks with new numbers", and §2 says what a successor keeps of MOR "is the successor's to say".

**5. The five sentences understood least.**
- Line 234: "The header names no act that comes after it: it states the lines that act will carry." Could not see how a header can state the lines of an act it does not name.
- Line 1040 (Money rule 9): "…the receipt counts for nothing, the answer word for it this part's least (open: the lead)". Could not work out which answer word is meant, or what "least" means here.
- Line 1398 (Agreements 5.12.3): "it is made after where the tip that competes with that signer's counted act is shown after acts enough for the ending condition". Could not follow the grammar well enough to tell which act must be shown after which.
- Line 1659 (Development rule 26): "Every act a client accepts names this document, a chapter of it, or a specification whose words rest on it." Could not tell what "words rest on it" means, or whether anyone checks it.
- Line 23 (frame §2): "Each stop lives where its act lives: what ends an act of a layer is that layer's part." "Stop" is never defined.

One more thing: the frame jumps from §7 (line 229) to §9 (line 252) and has no §8. The text never mentions the gap.
