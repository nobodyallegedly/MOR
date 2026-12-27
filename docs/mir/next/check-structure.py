#!/usr/bin/env python3
"""The guard of pass S1, the structure of the rewritten MIR: moves, not rewrites. Run from the repository root.

The base text is docs/mir/next/MIR.md as it stood on origin/main before the pass (its sha256 below); the working text is the file on
disk. Both are split into blocks, the base is normalized by the allowed edits (docs/mir/next/pass-1-edits.md), and every block of the
base must appear in the working text exactly once; every block of the working text must be a base block or one of the new blocks
listed here."""
import collections, hashlib, re, subprocess, sys

MIR = "docs/mir/next/MIR.md"
EDITS = "docs/mir/next/pass-1-edits.md"
BASE_SHA256 = "2a6d3bd5eb6fad713e033ce94ae1d87496aeee213acc63c32e5ea22e694b0b23"

# The new prose of the pass, by each new block's first line: the preface's blocks and the appendices' italic line.
NEW_FIRST_LINES = [
    "This document is read by three kinds of reader: someone implementing a verifier or a client; someone designing a cMIP, a Module or a market above the core; and someone reviewing the core. Each reads the frame first, then the parts for the layers they implement or build on. Every client implements Identity, Text and Envelopes (§2), so those three parts are read by whoever writes a client.",
    "The answers a verifier gives are a closed list (§5): one of those words, given with its ground, and no other. The words of that list are reserved for the verifier's answers: what a cMIP or a Module says in its own words, even the same words, is kept apart from them (§5).",
    "Three markings stand in the text. *Client conformance* marks a rule that only the signer's own client can honour: no verifier can check it, and the text says so (§2). *Stated cost* marks what a rule costs: a consequence the core accepts and does not mend, written down beside the rule. *Included commentary* marks a passage that makes no rule and that no verifier reads, kept so that the core is used properly (§1).",
    "Four conventions hold throughout:",
    "- **Key N.** In a format, \"key N\" is the number of an entry of a map: every map the shape of an act defines has small unsigned integers as keys (§3, Encoding, Keys).",
    "- **Counted from 1.** A position that the bytes count from 0 is shown to a person counted from 1 (Appendix B).",
    "- **Numbers are stable.** A rule, a type, a key and a task keep their numbers; a number not written is named where it falls, \"Not written\", and is never given again.",
    "Words a reader meets before their definition, each with where it is defined:",
    "- **Act**: any signed object; a few bytes signed by an identity, naming the act that came before it (§1; §3).",
    "- **Verifier**: whoever applies these rules (§1).",
    "- **Layer**: the core is six of them, counted from Identity, each with one part of this document (§2).",
    "- **Part**: the chapter of this document that holds one layer's acts, rules and sockets, called by its layer's name (§1; §2).",
    "- **Specification**: a text that defines kinds of act and the rules they are read by, named by fingerprint (§3).",
    "- **Fingerprint**: the identifier the core gives to fixed bytes, a tagged SHA-256 hash of 32 bytes (§3).",
    "- **cMIP**: a community specification that plugs into the core's sockets, filling one or more tasks (§1; §6).",
    "- **Module**: a specification a cMIP or a layer's part leans on and names by fingerprint, a signature scheme or a rail among them (§6).",
    "- **Socket**: a field of an act's format that names the cMIP answering a task (§6).",
    "- **Task**: one question the core hands to a cMIP, with what it accepts and what it produces (§6).",
    "- **Text act**: an act of Text, type 0, whose payload carries one canonical text, the human form of the acts that reach it (§4, `text`; Text).",
    "- **Chain act**: a genesis or a rotation, an act of an identity's chain (Identity, §2).",
    "- **Everyday act**: every act of an identity but its chain acts, signed with the signing key (Identity, §2).",
    "- **Sequence**: the line of one signer's acts outside its identity chain, each naming in `prev` the act before it (§3, Sequences).",
    "- **Chain**: a line of acts that begins at one act, its root, and is named by the root's act id (§3, Chains).",
    "- **Knot**: an act naming another act by its act id, in one of its fields; a trace of order (§3).",
    "- **Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time (§3).",
    "- **Home**: a relay in the role Identity's part gives it; it holds an identity's chain acts and the acts of its sequences, and serves them (Identity, §2).",
    "- **Relay**: a server running a relay program, operated by an identity (§7).",
    "- **Keeper**: a relay in the role Terms give it; the relay an agreement's acts are fetched from (Agreements, §2).",
    "*Client conformance. No verifier reads this appendix.*",
]

# Headings the pass renamed in place (base heading: working heading); blocks under them did not move.
RENAMED = {
    "### Encoding and conventions": "### Encoding",
    "## 7. The header, and the three verbs": "## 7. Relays, and the header's one rule",
    "### The audit, and the way out with both keys": "### The audit",
    "### The escape": "### The escape, and the way out with both keys",
}

# The skeleton: every `#` and `##` heading of the result, in order.
SKELETON = ["# MIR: MOR Inscribed Rules", "## How to read this document", "## 1. Purpose", "## 2. The six layers, and the direction",
    "## 3. The act", "## 4. The common fields", "## 5. The answers", "## 6. Sockets", "## 7. Relays, and the header's one rule",
    "## 9. Open technical parameters", "## Appendix A. Written for people", "## Appendix B. The header"]
for part, s5 in [("Identity", "## 5. The tasks"), ("Text", "## 5. The task"), ("Envelopes", "## 5. The task"), ("Money", "## 5. The tasks"),
                 ("Agreements", "## 5. The tasks"), ("Development", "## 5. No task handed")]:
    SKELETON += ["# " + part, "## 1. Purpose", "## 2. Definitions", "## 3. The data each act carries", "## 4. The validity rules", s5,
                 "## 6. Open technical parameters", "## 7. The answers of this part", "## 8. Header lines"]

ok = True
def report(name, good, detail=""):
    global ok
    ok = ok and good
    print(("PASS " if good else "FAIL ") + name + (": " + detail if detail else ""))

def sha256(text): return hashlib.sha256(text.encode("utf-8")).hexdigest()
def git(*args): return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout
def base_text():
    text = git("show", f"origin/main:{MIR}")
    if sha256(text) == BASE_SHA256: return text
    for commit in git("log", "--format=%H", "origin/main", "--", MIR).split():
        text = git("show", f"{commit}:{MIR}")
        if sha256(text) == BASE_SHA256: return text
    sys.exit(f"FAIL no version of {MIR} on origin/main has sha256 {BASE_SHA256}")

HEADING = re.compile(r"^#{1,4} ")
def split_blocks(text):
    """Blocks with their heading path. A heading line is a block of its own; a table, a fenced code block and a bullet (a line opening
    `- ` with the indented lines under it) are each one block; any other run of non-empty lines is one block."""
    lines = text.split("\n")
    blocks, path, cur = [], [None, None, None], None
    def flush():
        nonlocal cur
        if cur: blocks.append((cur[0], "\n".join(cur[1]), tuple(path))); cur = None
    i = 0
    while i < len(lines):
        l = lines[i]
        if l.startswith("```"):
            flush(); j = i + 1
            while not lines[j].startswith("```"): j += 1
            blocks.append(("fence", "\n".join(lines[i:j + 1]), tuple(path))); i = j + 1; continue
        if l == "": flush(); i += 1; continue
        if HEADING.match(l):
            flush(); level = len(l.split(" ")[0])
            if level <= 3:
                path[level - 1] = l
                for k in range(level, 3): path[k] = None
            blocks.append(("heading", l, tuple(path))); i += 1; continue
        if l.startswith("| "):
            if cur and cur[0] == "table": cur[1].append(l)
            else: flush(); cur = ("table", [l])
        elif l.startswith("- "): flush(); cur = ("bullet", [l])
        elif cur and cur[0] in ("bullet", "para"): cur[1].append(l)
        else: flush(); cur = ("para", [l])
        i += 1
    flush()
    return blocks

base, work = base_text(), open(MIR, encoding="utf-8").read()
edits = [tuple(l.split(" → ")) for l in open(EDITS, encoding="utf-8").read().split("\n") if " → " in l]
report("the base text is the one this pass started from", sha256(base) == BASE_SHA256)
report(f"every edit is one `old → new` line ({len(edits)} edits)", all(len(e) == 2 and e[0] and e[1] for e in edits))

def normalize(text):
    for old, new in edits: text = text.replace(old, new)
    return text
applied = [(old, base.count(old)) for old, new in edits]
report("every allowed edit applies to the base at least once", all(n for _, n in applied), str([o[:40] for o, n in applied if not n]))
pointers_changed = sum(n for (old, n) in applied[1:])

bblocks, wblocks = split_blocks(base), split_blocks(work)
bcontent = [(k, normalize(t), p) for k, t, p in bblocks if k != "heading"]
wcontent = [(k, t, p) for k, t, p in wblocks if k != "heading"]
wcount = collections.Counter(t for _, t, _ in wcontent)
bcount = collections.Counter(t for _, t, _ in bcontent)
# The base holds a few blocks word for word alike in several places ("Key 0 is required."), so the counts are compared: each
# block text must stand in the result as many times as in the base, no more and no fewer.
misses = [f"{t[:80]!r} ({bcount[t]} in the base, {wcount[t]} in the result)" for t in bcount if wcount[t] < bcount[t]]
dups = [f"{t[:80]!r} ({bcount[t]} in the base, {wcount[t]} in the result)" for t in bcount if wcount[t] > bcount[t]]
report(f"every block of the base appears in the result as often as it stood there ({len(bcontent)} blocks)", not misses, "; ".join(misses[:10]))
report("no block of the base appears in the result more often than it stood there", not dups, "; ".join(dups[:10]))
newset = set(NEW_FIRST_LINES)
unexpected = [t for _, t, _ in wcontent if bcount[t] == 0 and t.split("\n")[0] not in newset]
report("every block of the result is a base block or listed new prose", not unexpected, "; ".join(repr(t[:80]) for t in unexpected[:10]))
newblocks = [t for _, t, _ in wcontent if bcount[t] == 0]
present = collections.Counter(t.split("\n")[0] for t in newblocks)
report("every listed new block is in the result", all(present[f] for f in NEW_FIRST_LINES), str([f[:40] for f in NEW_FIRST_LINES if not present[f]]))
report("the appendices' italic line stands twice", present["*Client conformance. No verifier reads this appendix.*"] == 2)

bad = [i + 1 for i, l in enumerate(work.split("\n")) if l.endswith(" ") or l.endswith("\t")]
report("no line ends in a space", not bad, str(bad[:10]))
report("the file ends with one line break", work.endswith("\n") and not work.endswith("\n\n"))

wtexts = [t for _, t, _ in wblocks]
ia = wtexts.index("# Agreements")
report("the warning is the first block after `# Agreements`", wtexts[ia + 1].startswith("**Agreements is not to be used bare.**"))
ctexts = [t for _, t, _ in wcontent]
i6 = next(i for i, t in enumerate(ctexts) if t.startswith("5.12.6. "))
report("5.12.10. still follows 5.12.6.", ctexts[i6 + 1].startswith("5.12.10. "))

def rule_numbers(text):
    out = []
    for l in text.split("\n"):
        m = re.match(r"^(Rules? [\d, andto]+)\.", l)
        if m: out.append(m.group(1))
        m = re.match(r"^(5\.\d+\.\d+(?: and 5\.\d+\.\d+)?)\.", l)
        if m: out.append(m.group(1))
        m = re.match(r"^### (5\.\d+)\b", l)
        if m: out.append(m.group(1))
    return collections.Counter(out)
rb, rw = rule_numbers(base), rule_numbers(work)
report(f"every Rule N. and 5.x.y. line keeps its number ({sum(rb.values())} lines)", rb == rw, str((rb - rw) + (rw - rb)))

blines, wlines = normalize(base).split("\n"), work.split("\n")
his_base = blines[4:47]      # base lines 5 to 47: §1, §2 and the definitions that open §3
start = wlines.index("## 1. Purpose")
report("his sections 1 to 3 stand word for word, but the one approved sentence", wlines[start:start + len(his_base)] == his_base)
report("the heading skeleton is the one prescribed", [t for k, t, _ in wblocks if k == "heading" and not t.startswith("###")] == SKELETON)

# the counts
def rename(path): return tuple(RENAMED.get(h, h) if h else h for h in path)
bpaths, wpaths = collections.defaultdict(list), collections.defaultdict(list)
for k, t, p in bcontent: bpaths[t].append(rename(p))
for k, t, p in wcontent: wpaths[t].append(p)
moved = []
for t in bpaths:
    left, arrived = collections.Counter(bpaths[t]) - collections.Counter(wpaths[t]), collections.Counter(wpaths[t]) - collections.Counter(bpaths[t])
    for p, q in zip(sorted(left.elements()), sorted(arrived.elements())): moved.append((t, p, q))
words = lambda s: len(s.split())
new_words = sum(words(t) for t in newblocks)
heads_b = sum(words(t) for k, t, _ in bblocks if k == "heading")
heads_w = sum(words(t) for k, t, _ in wblocks if k == "heading")
edit_delta = words(normalize(base)) - words(base)
print(f"COUNT blocks in the base: {len(bblocks)} ({len(bcontent)} besides headings)")
print(f"COUNT blocks in the result: {len(wblocks)} ({len(wcontent)} besides headings)")
print(f"COUNT blocks moved, their heading changed: {len(moved)}")
print(f"COUNT new blocks: {len(newblocks)} ({new_words} words)")
print(f"COUNT pointers changed: {pointers_changed} occurrences, by {len(applied) - 1} edits; the §2 sentence: {applied[0][1]} occurrence")
print(f"COUNT words before: {words(base)}; after: {words(work)}; the difference {words(work) - words(base)} = new prose {new_words} + headings {heads_w - heads_b} + the edits {edit_delta}")
report("the words differ only by the new prose, the headings and the edits", words(work) - words(base) == new_words + (heads_w - heads_b) + edit_delta)
if "--map" in sys.argv:
    for t, p, q in moved: print("MOVED", " > ".join(h for h in p if h), "->", " > ".join(h for h in q if h), "|", t[:60].replace("\n", " "))
print("OK" if ok else "NOT OK")
sys.exit(0 if ok else 1)
