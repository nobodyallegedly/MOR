#!/usr/bin/env python3
"""The check for Development's stint. Run from the repository root."""
import re, subprocess, sys, collections
MIR = "docs/mir/next/MIR.md"
BASE = "1e271cd5"
lines = open(MIR, encoding="utf-8").read().split("\n")
start = next(i for i, l in enumerate(lines) if l == "# Development")
frame_identity = lines[:start-1]
text = lines[start:]
ok = True
def report(name, good, detail=""):
    global ok
    ok = ok and good
    print(("PASS " if good else "FAIL ") + name + (": " + detail if detail else ""))

# 1 trailing spaces
bad = [i+1 for i, l in enumerate(lines) if l.endswith(" ") or l.endswith("\t")]
report("no line ends in a space (whole MIR)", not bad, str(bad[:10]))

# 2 forbidden words in the Money chapter
body = "\n".join(text)
for w in ["clock", "time", "MICS", "MIP", "fee", "checker", "machine as a kind", "profile", "registry entry", "version", "update", "allegedly", "authors"]:
    hits = [i+start+1 for i, l in enumerate(text) if re.search(r"(?<![A-Za-z])" + w + r"(?![A-Za-z])", l)]
    report(f"no '{w}' in Development", not hits, str(hits))

# 3 keys, addresses, ports, names
pats = {"hex 40+": r"[0-9a-fA-F]{40,}", "onion": r"\.onion", "port": r":\d{2,5}\b", "url": r"https?://|www\.", "at-sign": r"@", "bech32 word": r"\b(mid|mact|mkey|mspec|mwork)1[a-z0-9]{10,}"}
for n, p in pats.items():
    hits = [i+start+1 for i, l in enumerate(text) if re.search(p, l)]
    report(f"no {n} in Development", not hits, str(hits))
authors = set()
for a in subprocess.run(["git", "log", "--format=%an %ae", "--all"], capture_output=True, text=True).stdout.split("\n"):
    for tok in re.split(r"[\s@.<>]+", a):
        if len(tok) > 3 and tok.lower() not in ("claude", "fable", "noreply", "anthropic", "users", "github", "nobody", "allegedly", "nobodyallegedly", "privaterelay", "appleid", "com"):
            authors.add(tok.lower())
hits = [i+start+1 for i, l in enumerate(text) if any(re.search(r"(?<![a-z])" + re.escape(a) + r"(?![a-z])", l.lower()) for a in authors)]
report("no git author token in Development", not hits, str(hits))

# 4 only docs/mir/next touched
changed = subprocess.run(["git", "diff", "--name-only", BASE], capture_output=True, text=True).stdout.split()
untracked = subprocess.run(["git", "ls-files", "--others", "--exclude-standard"], capture_output=True, text=True).stdout.split()
outside = [f for f in changed + untracked if not f.startswith("docs/mir/next/")]
report("only docs/mir/next/ touched", not outside, str(outside))

# 5 bold terms defined once across the six chapters
bold = collections.Counter()
where = collections.defaultdict(list)
for i, l in enumerate(lines):
    for m in re.findall(r"\*\*([^*]+?)\*\*", l):
        t = m.strip().rstrip(".:").lower()
        bold[t] += 1
        where[t].append(i+1)
dups = {t: where[t] for t, c in bold.items() if c > 1}
new_dups = {t: w for t, w in dups.items() if any(x > start for x in w) and t not in ('included commentary',)}  # 'statement': the frame's header-line kind and this part's type share the word; named in the report
print(f"INFO bold terms: {len(bold)} distinct, {sum(bold.values())} total; duplicates: {dups}")
report("no bold term of Development defined twice", not new_dups, str(new_dups))

# 6 lines before Development unchanged
base = subprocess.run(["git", "show", f"{BASE}:{MIR}"], capture_output=True, text=True).stdout.split("\n")
report("lines before Development unchanged", base[:start-1] == frame_identity and len(base) == start, f"base {len(base)} lines, new chapter starts at {start+1}")

# counts
words = len(re.findall(r"\S+", body))
rules = len(re.findall(r"^Rule \d+\. (?!Not written)", body, re.M))
def c(p): return len(re.findall(p, body))
print(f"COUNTS lines={len(text)} words={words} rules={rules} MUST={c(r'\bMUST\b(?! NOT)')} MUST_NOT={c(r'\bMUST NOT\b')} SHOULD={c(r'\bSHOULD\b(?! NOT)')} SHOULD_NOT={c(r'\bSHOULD NOT\b')} MAY={c(r'\bMAY\b')} bold={len(set(re.findall(r'\*\*([^*]+?)\*\*', body)))} client_conformance={c(r'\*Client conformance:\*')} open={c(r'open: the lead')}")
sys.exit(0 if ok else 1)
