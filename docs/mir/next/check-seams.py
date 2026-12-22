#!/usr/bin/env python3
"""The check for the cross-reading pass on the seams. Run from the repository root."""
import re, subprocess, sys, collections
MIR = "docs/mir/next/MIR.md"
BASE = "13dbc004"
lines = open(MIR, encoding="utf-8").read().split("\n")
ok = True
def report(name, good, detail=""):
    global ok
    ok = ok and good
    print(("PASS " if good else "FAIL ") + name + (": " + detail if detail else ""))

names = ["frame", "Identity", "Text", "Envelopes", "Money", "Agreements", "Development"]
starts = {}
for i, l in enumerate(lines, start=1):
    if l == "# MIR: MOR Inscribed Rules": starts["frame"] = i
    for n in names[1:]:
        if l == "# " + n: starts[n] = i
order = sorted(starts.items(), key=lambda kv: kv[1])
def chapter_of(ln):
    cur = None
    for n, s in order:
        if ln >= s: cur = n
    return cur

# 1 the line count, and no line ends in a space
report("1,686 lines", len(lines) == 1687 and lines[-1] == "", str(len(lines) - 1))
bad = [i + 1 for i, l in enumerate(lines) if l.endswith(" ") or l.endswith("\t")]
report("no line ends in a space", not bad, str(bad[:10]))

# 2 forbidden words: a git author's name tokens, anywhere in the MIR; the author's name is written nowhere
authors = set()
for a in subprocess.run(["git", "log", "--format=%an %ae", "--all"], capture_output=True, text=True).stdout.split("\n"):
    for tok in re.split(r"[\s@.<>]+", a):
        if len(tok) > 3 and tok.lower() not in ("claude", "fable", "noreply", "anthropic", "users", "github", "nobody", "allegedly", "nobodyallegedly", "privaterelay", "appleid", "com"):
            authors.add(tok.lower())
hits = [i + 1 for i, l in enumerate(lines) if any(re.search(r"(?<![a-z])" + re.escape(a) + r"(?![a-z])", l.lower()) for a in authors)]
report("no git author token in the MIR", not hits, str(hits))
pats = {"hex 40+": r"[0-9a-fA-F]{40,}", "onion": r"\.onion", "port": r":\d{2,5}\b", "url": r"https?://|www\.", "at-sign": r"@", "bech32 word": r"\b(mid|mact|mkey|mspec|mwork)1[a-z0-9]{10,}"}
for n, p in pats.items():
    hits = [i + 1 for i, l in enumerate(lines) if re.search(p, l)]
    report(f"no {n} in the MIR", not hits, str(hits))

# 3 only docs/mir/next/ touched
changed = subprocess.run(["git", "diff", "--name-only", BASE], capture_output=True, text=True).stdout.split()
untracked = subprocess.run(["git", "ls-files", "--others", "--exclude-standard"], capture_output=True, text=True).stdout.split()
outside = [f for f in changed + untracked if not f.startswith("docs/mir/next/")]
report("only docs/mir/next/ touched", not outside, str(outside))

# 4 his sections untouched but the two pointers
base = subprocess.run(["git", "show", f"{BASE}:{MIR}"], capture_output=True, text=True).stdout.split("\n")
his_end = next(i for i, l in enumerate(lines) if l == "## 4. The common fields")
diff_his = [i + 1 for i in range(his_end) if lines[i] != base[i]]
report("the frame's sections 1 to 3 unchanged but lines 41 and 42", diff_his == [41, 42], str(diff_his))
report("no old pointer left", not any("(rules 7 and 8)" in l or "(Identity; rule 4)" in l for l in lines))

# 5 every citation from one chapter into another resolves
inv = {n: {"sections": set(), "subheads": set(), "rules": set(), "types": set(), "hlines": set(), "tasks": set(), "bold": set()} for n in names}
for i, l in enumerate(lines, start=1):
    ch = chapter_of(i)
    m = re.match(r"^## (\d+)\. ", l)
    if m: inv[ch]["sections"].add(m.group(1))
    m = re.match(r"^### (.+)$", l)
    if m:
        inv[ch]["subheads"].add(m.group(1))
        m2 = re.match(r"Type (\d+), ", m.group(1))
        if m2: inv[ch]["types"].add(m2.group(1))
        m2 = re.match(r"(5\.\d+)\b", m.group(1))
        if m2: inv[ch]["rules"].add(m2.group(1))
    for m in re.finditer(r"^Rules? ([\d, andto]+)\.", l):
        nums = re.findall(r"\d+", m.group(1))
        if " to " in m.group(1): nums = [str(k) for k in range(int(nums[0]), int(nums[1]) + 1)]
        inv[ch]["rules"].update(nums)
    m = re.match(r"^(5\.\d+\.\d+)(?: and (5\.\d+\.\d+))?\.", l)
    if m:
        inv[ch]["rules"].add(m.group(1))
        if m.group(2): inv[ch]["rules"].add(m.group(2))
    m = re.match(r"^\| ([VMAD]\d) \| ", l)
    if m: inv[ch]["hlines"].add(m.group(1))
    m = re.match(r"^\| (\d+), \w+ \|", l)
    if m and ch == "Agreements": inv[ch]["tasks"].add(m.group(1))
    m = re.match(r"^- \*\*Task (\d+), ", l)
    if m: inv[ch]["tasks"].add(m.group(1))
    for m in re.finditer(r"\*\*([^*]+)\*\*", l): inv[ch]["bold"].add(m.group(1).strip().rstrip(".:"))
    if ch == "frame":
        m = re.match(r"^\| (\d+) \| \w+ \| ", l)
        if m: inv["frame"]["tasks"].add(m.group(1))
targets = {"the frame": "frame", "Identity": "Identity", "Text": "Text", "Envelopes": "Envelopes", "Money": "Money", "Agreements": "Agreements", "Development": "Development"}
cite_pat = re.compile(r"\((?:[^()]|\([^()]*\))*\)")
def is_heading(tgt, part):
    heads = {h.strip("`") for h in inv[tgt]["subheads"] | inv[tgt]["bold"]}
    forms = {m.group(1) for l in lines[starts[tgt]:] for m in re.finditer(r"`([a-z-]+) ?= ", l)}
    return part.strip("`") in heads or part.strip("`") in forms or part in ("Identity", "Money", "Text", "Envelopes", "Agreements", "Development")
def check_place(tgt, rest):
    rest = rest.strip()
    if not rest: return True
    if is_heading(tgt, rest): return True
    m = re.match(r"^§(\d+), (.+)$", rest)
    if m and m.group(1) in inv[tgt]["sections"] and is_heading(tgt, m.group(2)): return True
    bad = []
    for part in re.split(r",? and |, |; ", rest):
        part = part.strip()
        if not part or part in ("by name", "its stated cost"): continue
        m = re.match(r"^§(\d+)$", part)
        if m:
            if m.group(1) not in inv[tgt]["sections"]: bad.append(part)
            continue
        m = re.match(r"^rules? (\d+)(?: to (\d+))?$", part)
        if m:
            nums = [m.group(1)] if not m.group(2) else [str(k) for k in range(int(m.group(1)), int(m.group(2)) + 1)]
            bad += [n for n in nums if n not in inv[tgt]["rules"]]
            continue
        m = re.match(r"^(\d+)$", part)  # a bare number after "rules a, b"
        if m:
            if part not in inv[tgt]["rules"]: bad.append(part)
            continue
        m = re.match(r"^(5\.\d+(?:\.\d+)?)$", part)
        if m:
            if part not in inv[tgt]["rules"]: bad.append(part)
            continue
        m = re.match(r"^task (\d+)$", part)
        if m:
            if m.group(1) not in inv[tgt]["tasks"]: bad.append(part)
            continue
        m = re.match(r"^type (\d+)$", part)
        if m:
            if m.group(1) not in inv[tgt]["types"]: bad.append(part)
            continue
        m = re.match(r"^([VMAD]\d)$", part)
        if m:
            if part not in inv[tgt]["hlines"]: bad.append(part)
            continue
        m = re.match(r"^field (\d+)$", part)
        if m:
            if not any(re.match(rf"^\| {m.group(1)}, ", l) for l in lines[starts['Development']:]): bad.append(part)
            continue
        m = re.match(r"^(?:inside )?key (\d+)$", part)
        if m: continue
        # a heading or a bold term in the cited chapter
        heads = inv[tgt]["subheads"] | inv[tgt]["bold"]
        if part.strip("`") not in {h.strip("`") for h in heads} and part not in heads: bad.append(part)
    return not bad
unresolved = []
count = 0
for i, l in enumerate(lines, start=1):
    ch = chapter_of(i)
    for m in cite_pat.finditer(l):
        for part in m.group(0)[1:-1].split(";"):
            part = part.strip()
            for k, v in sorted(targets.items(), key=lambda kv: -len(kv[0])):
                if part == k or part.startswith(k + ",") or part.startswith(k + " ") or part.startswith(k + "'"):
                    rest = part[len(k):].lstrip("'s").lstrip(", ").strip()
                    if v != ch:
                        count += 1
                        if not check_place(v, rest): unresolved.append((i, part))
                    break
    for m in re.finditer(r"(Identity|Text|Envelopes|Money|Agreements|Development|the frame)(?:'s)?,? (rules? [\d, andto]+?|§\d+|task \d+|5\.\d+(?:\.\d+)?|type \d+|field \d+|[VMAD]\d)(?=[ ,.;:)])", l):
        v = targets[m.group(1)]
        if v != ch and not any(mm.start() <= m.start() < mm.end() for mm in cite_pat.finditer(l)):
            count += 1
            if not check_place(v, m.group(2)): unresolved.append((i, m.group(0)))
report(f"every cross-chapter citation resolves ({count} read)", not unresolved, str(unresolved[:20]))
print("OK" if ok else "NOT OK")
sys.exit(0 if ok else 1)
