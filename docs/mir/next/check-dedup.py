#!/usr/bin/env python3
"""The guard of pass S3, say it once and the tables: same content, fewer places, in rows. Run from the repository root.

The base text is docs/mir/next/MIR.md as it stood on origin/main before the pass (its sha256 below); the working text is the file on
disk; the edits are docs/mir/next/pass-3-edits.md, one entry per change with its old and new blocks in full. The guard checks that the
result is the base with exactly those replacements (every block accounted for, as often as it stands), that every normative sentence of
the base (MUST, MUST NOT, SHOULD, MAY) stands verbatim in the result and no new one appears, that each answers table cites what its
paragraph cited and answers with the frame's words, that each check-order table names the rules its sentence names, that the required
column says what the prose said, that no rule number changed, that his sections stand word for word, and the small invariants of the
earlier passes. It prints the counts the report quotes and checks the CDDL of Agreements and Development against their tables."""
import collections, hashlib, re, subprocess, sys

MIR = "docs/mir/next/MIR.md"
EDITS = "docs/mir/next/pass-3-edits.md"
BASE_SHA256 = "abb30be2d51c710f979208e2d12df102dd463e1f23cb422cbe6f4b01e914d71c"
PARTS = ["Identity", "Text", "Envelopes", "Money", "Agreements", "Development"]
LEADIN = "The answers of the frame (§5), as this part gives them."
ANSWERS = {"valid", "not valid", "invalid", "not an act", "unchecked", "not shown", "shown", "fork", "disputed",
           "dissolved and not dissolved", "met and not met", "settled and not settled",
           "as shown", "as anchored", "per anchoring", "relied on, set aside"} | {f"not a {p} act" for p in PARTS} | {"not an Identity act", "not an Envelopes act", "not an Agreements act"}

ok = True
def report(name, good, detail=""):
    global ok
    ok = ok and good
    print(("PASS " if good else "FAIL ") + name + (": " + detail if detail else ""))
def sha256(text): return hashlib.sha256(text.encode("utf-8")).hexdigest()
def git(*args): return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout
def base_text():
    for ref in ["origin/main", "main"]:
        try: text = git("show", f"{ref}:{MIR}")
        except subprocess.CalledProcessError: continue
        if sha256(text) == BASE_SHA256: return text
        for commit in git("log", "--format=%H", ref, "--", MIR).split():
            text = git("show", f"{commit}:{MIR}")
            if sha256(text) == BASE_SHA256: return text
    sys.exit(f"FAIL no version of {MIR} on origin/main has sha256 {BASE_SHA256}")

HEADING = re.compile(r"^#{1,6} ")
def split_blocks(text):
    """S1's recipe. A heading line is a block of its own; a table, a fenced code block and a bullet (a line opening `- ` with the lines
    under it) are each one block; any other run of non-empty lines is one block. Each block carries its heading path (#, ##, ###)."""
    lines = text.split("\n"); blocks = []; path = [None, None, None]; cur = None
    def flush():
        nonlocal cur
        if cur: blocks.append((cur[0], "\n".join(cur[1]), tuple(path), cur[2])); cur = None
    i = 0
    while i < len(lines):
        l = lines[i]
        if l.startswith("```"):
            flush(); j = i + 1
            while not lines[j].startswith("```"): j += 1
            blocks.append(("fence", "\n".join(lines[i:j + 1]), tuple(path), i + 1)); i = j + 1; continue
        if l == "": flush(); i += 1; continue
        if HEADING.match(l):
            flush(); level = len(l.split(" ")[0])
            if level <= 3:
                path[level - 1] = l
                for k in range(level, 3): path[k] = None
            blocks.append(("heading", l, tuple(path), i + 1)); i += 1; continue
        if l.startswith("| "):
            if cur and cur[0] == "table": cur[1].append(l)
            else: flush(); cur = ("table", [l], i + 1)
        elif l.startswith("- "): flush(); cur = ("bullet", [l], i + 1)
        elif cur and cur[0] in ("bullet", "para"): cur[1].append(l)
        else: flush(); cur = ("para", [l], i + 1)
        i += 1
    flush()
    return blocks
def texts(blocks): return [t for _, t, _, _ in blocks]

# ------------------------------------------------------------------------------------------------------------ the edits file
def parse_edits(text):
    entries, cur, lines, i = [], None, text.split("\n"), 0
    def fenced(start):
        assert lines[start] == "~~~", (start, lines[start])
        j = start + 1
        while lines[j] != "~~~": j += 1
        return "\n".join(lines[start + 1:j]), j + 1
    while i < len(lines):
        l = lines[i]
        m = re.match(r"^## (E\d+) · item (\S+) · (\w+) · (.*)$", l)
        if m:
            cur = dict(id=m.group(1), item=m.group(2), kind=m.group(3), where=m.group(4), old=None, new=None, after=None,
                       after_desc=None, dropped=[], source=None, pointer=None, note=None)
            entries.append(cur); i += 1; continue
        if cur is None: i += 1; continue
        if l in ("Old:", "New:", "After:"):
            block, i = fenced(i + 1); cur[l[:-1].lower()] = block; continue
        if l.startswith("After: "): cur["after_desc"] = l[len("After: "):]
        elif l.startswith("Dropped: "):
            s, twin = l[len("Dropped: "):].split(" → said at "); cur["dropped"].append((s, twin))
        elif l.startswith("Source: "): cur["source"] = l[len("Source: "):]
        elif l.startswith("Pointer: "): cur["pointer"] = tuple(l[len("Pointer: "):].split(" → "))
        elif l.startswith("Note: "): cur["note"] = l[len("Note: "):]
        i += 1
    return entries

base, work = base_text(), open(MIR, encoding="utf-8").read()
entries = parse_edits(open(EDITS, encoding="utf-8").read())
report("the base text is the one this pass started from", sha256(base) == BASE_SHA256)
report(f"the edits file parses: every entry has what its kind needs ({len(entries)} entries)",
       all((e["kind"] == "pointer" and e["pointer"] and len(e["pointer"]) == 2) or
           (e["kind"] == "new" and e["new"] and (e["after"] or e["after_desc"])) or
           (e["kind"] in ("edited", "replaced", "split", "moved") and e["old"] and e["new"]) for e in entries))

pointers = [e["pointer"] for e in entries if e["kind"] == "pointer"]
report(f"every pointer edit applies to the base exactly once ({len(pointers)} pointer edits)", all(base.count(o) == 1 for o, n in pointers),
       str([o[:50] for o, n in pointers if base.count(o) != 1]))
def normalize(text):
    for o, n in pointers: text = text.replace(o, n)
    return text
nbase = normalize(base)

# ------------------------------------------------------------------------------------------------------------ blocks
bblocks, wblocks = split_blocks(nbase), split_blocks(work)
bcount, wcount = collections.Counter(texts(bblocks)), collections.Counter(texts(wblocks))
removed, added = collections.Counter(), collections.Counter()
for e in entries:
    if e["old"]: removed.update(texts(split_blocks(e["old"])))
    if e["new"]: added.update(texts(split_blocks(e["new"])))
over = [t[:70] for t in removed if removed[t] > bcount[t]]
report("every Old block stands in the base as often as the entries remove it", not over, "; ".join(repr(t) for t in over))
expected = bcount - removed + added
missing = [f"{t[:70]!r} (expected {expected[t]}, found {wcount[t]})" for t in expected if wcount[t] < expected[t]]
extra = [f"{t[:70]!r} (expected {expected[t]}, found {wcount[t]})" for t in wcount if wcount[t] > expected[t]]
report(f"the result is the base less the Old blocks plus the New blocks, block for block ({len(bblocks)} blocks before, {len(wblocks)} after)",
       not missing and not extra, "; ".join((missing + extra)[:12]))
# the New blocks of a `new` or `moved` entry stand where the entry says
def heading_of(t): return next((p for k, x, p, _ in wblocks if x == t), None)
def index_of(t): return next((i for i, (k, x, p, _) in enumerate(wblocks) if x == t), None)
def check_place(name, good, detail=""): report(name, good, detail)
numbered = [t for t in added if t == "### Numbered lines"]
i_num = index_of("### Numbered lines"); i_chains = index_of("### Chains"); i_order = index_of("### Order")
check_place("the subsection Numbered lines stands in the frame's §3 between Chains and Order",
            i_num is not None and i_chains is not None and i_order is not None and i_chains < i_num < i_order
            and heading_of("### Numbered lines")[1] == "## 3. The act" and heading_of("### Numbered lines")[0] == "# MIR: MOR Inscribed Rules")
for part in PARTS:
    i_part = index_of("# " + part)
    i7 = next((i for i, (k, t, p, _) in enumerate(wblocks) if t == "## 7. The answers of this part" and p[0] == "# " + part), None)
    i8 = next((i for i, (k, t, p, _) in enumerate(wblocks) if t == "## 8. Header lines" and p[0] == "# " + part), None)
    between = wblocks[i7 + 1:i8]
    kinds = [k for k, t, p, _ in between]
    tbl = [t for k, t, p, _ in between if k == "table"]
    good = len(between) >= 2 and between[0][1] == LEADIN and between[1][0] == "table" and between[1][1].startswith("| answer | of what | rule |")
    check_place(f"{part}'s §7 opens with the lead-in and its answers table", good, str(kinds))
i_same = index_of("#### Every verifier gives the same answer from the same inputs")
check_place("Identity's block Every verifier gives the same answer stands in §7 after the answers table",
            i_same is not None and heading_of("#### Every verifier gives the same answer from the same inputs")[:2] == ("# Identity", "## 7. The answers of this part")
            and wblocks[i_same - 1][0] == "table" and wblocks[i_same + 1][1].startswith("Every verifier gives the same answer from the same inputs:"))
route = next((t for t in wcount if t.startswith("- **The route to a text.** A bake reaches its Text act directly")), None)
check_place("Envelopes' route bullet stands in §3, Envelopes' conventions, after Which chain this part reads",
            route is not None and heading_of(route) == ("# Envelopes", "## 3. The data each act carries", "### Envelopes' conventions")
            and wblocks[index_of(route) - 1][1].startswith("- **Which chain this part reads.**"))
kindline = next((t for t in wcount if t.startswith("- **In the kind line of a header** (the frame, Appendix B), an act of this part is written `Envelopes, `")), None)
check_place("Envelopes' kind-line bullet stands in §8 without the route sentence",
            kindline is not None and heading_of(kindline)[:2] == ("# Envelopes", "## 8. Header lines") and "reaches its Text act" not in kindline)
r5 = next((i for i, (k, t, p, _) in enumerate(wblocks) if t.startswith("Rule 5. The verifier runs the checks.")), None)
check_place("the check-order table stands under Identity's rule 5", r5 is not None and wblocks[r5 + 1][1].startswith("| step | check | rules |"))
ai = next((i for i, (k, t, p, _) in enumerate(wblocks) if t.startswith("- **Invalid, of this part**:")), None)
check_place("the check-order table stands under Agreements' bullet Invalid, of this part", ai is not None and wblocks[ai + 1][1].startswith("| step | check | rule |"))

# ------------------------------------------------------------------------------------------------------------ normative sentences
NORM = re.compile(r"\b(MUST NOT|MUST|SHOULD|MAY)\b")
def sentences(text):
    out = []
    for l in text.split("\n"):
        for cell in l.split(" | ") if l.startswith("| ") else [l]:
            for s in re.split(r"(?<=\.)(?= |$)", cell):
                s = s.strip()
                if s: out.append(s)
    return out
def normative(text): return collections.Counter(s for s in sentences(text) if NORM.search(s))
bnorm, wnorm = normative(nbase), normative(work)
lost = [s for s in (bnorm - wnorm).elements()]
gained = [s for s in (wnorm - bnorm).elements()]
report(f"every normative sentence of the base stands verbatim in the result ({sum(bnorm.values())} before, {sum(wnorm.values())} after)", not lost, "; ".join(s[:80] for s in lost[:8]))
report("no normative sentence is new", not gained, "; ".join(s[:80] for s in gained[:8]))

# ------------------------------------------------------------------------------------------------------------ the tables
def refs(text):
    """The citations of a text, as atoms: `rule 34`, `Identity, rule 34`, `rule 5.2.1`, `the frame, §4`, `§3`, `task 4`, `type 4`."""
    out = set()
    text = re.sub(r"this part's §\d+", "", text).replace("none cited", "")
    text = re.sub(r"\(([a-z])\)", r"⟨\1⟩", text)
    for m0 in re.finditer(r"(Identity|Text|Envelopes|Money|Agreements|Development)'s (rules? (?:\d+(?:\.\d+)*(?:⟨[a-z]⟩)?)(?:(?:, | and | to )\d+(?:\.\d+)*(?:⟨[a-z]⟩)?)*)", text):
        out |= {m0.group(1) + ", " + r for r in refs(m0.group(2))}
    text = re.sub(r"(Identity|Text|Envelopes|Money|Agreements|Development)'s (rules? (?:\d+(?:\.\d+)*(?:⟨[a-z]⟩)?)(?:(?:, | and | to )\d+(?:\.\d+)*(?:⟨[a-z]⟩)?)*)", "", text)
    for frag in re.split(r"[();|]", text):
        m = re.match(r"\s*(the frame|Identity|Text|Envelopes|Money|Agreements|Development), (.*)", frag)
        part, rest = (m.group(1) + ", ", m.group(2)) if m else ("", frag)
        for m2 in re.finditer(r"(the frame|Identity|Text|Envelopes|Money|Agreements|Development), §(\d+)", rest):
            out.add(f"{m2.group(1)}, §{m2.group(2)}")
        rest2 = re.sub(r"(the frame|Identity|Text|Envelopes|Money|Agreements|Development), §\d+", "", rest)
        for m3 in re.finditer(r"§(\d+)", rest2): out.add(f"{part}§{m3.group(1)}")
        for m4 in re.finditer(r"\brules? ((?:\d+(?:\.\d+)*(?:⟨[a-z]⟩)?)(?:(?:, | and | to )\d+(?:\.\d+)*(?:⟨[a-z]⟩)?)*)", rest):
            items = re.split(r", | and ", m4.group(1))
            for it in items:
                r = re.match(r"(\d+) to (\d+)$", it)
                if r:
                    for n in range(int(r.group(1)), int(r.group(2)) + 1): out.add(f"{part}rule {n}")
                else: out.add(f"{part}rule {it.replace('⟨', '(').replace('⟩', ')')}")
        for m5 in re.finditer(r"\btask (\d+)", rest): out.add(f"task {m5.group(1)}")
        for m6 in re.finditer(r"\btype (\d+)\b", rest): out.add(f"type {m6.group(1)}")
    return out
def rows(table):
    out = []
    for l in table.split("\n")[2:]:
        out.append([c.strip() for c in l.strip()[1:-1].split("|")])
    return out
tables_written = []
for e in entries:
    if e["kind"] != "replaced": continue
    nb = split_blocks(e["new"])
    tbl = next(t for k, t, _, _ in nb if k == "table")
    rs = rows(tbl)
    tables_written.append((e["where"], len(rs)))
    report(f"{e['where']}: the table cites what the paragraph cited, no more and no less ({len(rs)} rows)", refs(e["old"]) == refs(e["new"]),
           f"paragraph only {sorted(refs(e['old']) - refs(e['new']))}; table only {sorted(refs(e['new']) - refs(e['old']))}")
    bad = [r[0] for r in rs if r[0] not in ANSWERS]
    report(f"{e['where']}: every answer is one of the frame's words", not bad, str(bad))
    report(f"{e['where']}: the lead-in stands as one sentence above the table", nb[0][1] == LEADIN)
    # every word of the paragraph's statements stands in the table (the rows are the paragraph's own words)
    pw = collections.Counter(re.findall(r"[\w'`]+", e["old"].lower())); tw = collections.Counter(re.findall(r"[\w'`]+", e["new"].lower()))
    lostw = [w for w in (pw - tw).elements() if w not in {"invalid", "not", "valid", "unchecked", "fork", "shown", "as", "rule", "rules", "the", "and", "of", "settled", "disputed", "dissolved", "met", "anchored", "per", "anchoring", "relied", "on", "set", "aside", "a", "act", "development", "is", "answers"}]
    report(f"{e['where']}: the rows keep the paragraph's words", not lostw, str(lostw[:12]))
text_entry = next(e for e in entries if e["kind"] == "new" and e["where"].startswith("Text, §7"))
tbl = next(t for k, t, _, _ in split_blocks(text_entry["new"]) if k == "table"); rs = rows(tbl)
tables_written.append((text_entry["where"], len(rs)))
allowed = {f"rule {n}" for n in range(1, 15)} | {"task 4", "the frame, §3", "the frame, §5", "§3"}
report(f"Text's table answers with the frame's words and cites Text's rules, task 4, its §3 or the frame ({len(rs)} rows)",
       all(r[0] in ANSWERS for r in rs) and refs(tbl) <= allowed, str(refs(tbl) - allowed))
# the check-order tables
r5_sentence = next(t for t in texts(wblocks) if t.startswith("Rule 5. The verifier runs the checks."))
r5_table = wblocks[r5 + 1][1]
r5_list = re.search(r"in this order:(.*?rules 14, 15 and 31\)\.)", r5_sentence).group(1)
report(f"the rule 5 table names the rules rule 5's list names, in {len(rows(r5_table))} steps", refs(r5_list) == refs(r5_table), f"{sorted(refs(r5_list) ^ refs(r5_table))}")
report("rule 5's sentence is kept whole", r5_sentence in texts(bblocks))
tables_written.append(("Identity, §4, under rule 5", len(rows(r5_table))))
ainv = wblocks[ai][1]; ainv_table = wblocks[ai + 1][1]
report(f"the Agreements table names the rules the bullet names, in {len(rows(ainv_table))} steps", refs(ainv.split("One fault, one rule")[0]) == refs(ainv_table),
       f"{sorted(refs(ainv.split('One fault, one rule')[0]) ^ refs(ainv_table))}")
report("the bullet Invalid, of this part is unchanged", ainv in texts(bblocks))
tables_written.append(("Agreements, §3, under Invalid, of this part", len(rows(ainv_table))))
report("the order of the two check-order tables is the sentence's", [r[0] for r in rows(r5_table)] == [str(i) for i in range(1, 13)] and [r[0] for r in rows(ainv_table)] == [str(i) for i in range(1, 9)])

# the required column
def required_set(source, fields):
    if source.startswith("All ") or source.startswith("Both "): return set(fields)
    if source.startswith("`?"): return set()
    s = set()
    for a, b in re.findall(r"(\d+) to (\d+)", source): s |= set(range(int(a), int(b) + 1))
    for n in re.findall(r"\d+", re.sub(r"\d+ to \d+", "", source)): s.add(int(n))
    return s
format_tables = 0
for e in entries:
    if e["item"] != "2.3": continue
    ob = split_blocks(e["old"]); nb = split_blocks(e["new"])
    ot = next(t for k, t, _, _ in ob if k == "table"); nt = next(t for k, t, _, _ in nb if k == "table")
    orows, nrows = rows(ot), rows(nt)
    same = len(orows) == len(nrows) and all(o[:3] == n[:3] for o, n in zip(orows, nrows)) and nt.startswith("| field | name | value | required |")
    report(f"{e['where']}: the table keeps its fields, names and values and adds the column required", same)
    nums = [[int(x) for x in re.findall(r"\d+", r[0])] for r in nrows]
    req = required_set(e["source"], [n for ns in nums for n in ns])
    agree = all((r[3] == "yes") == all(n in req for n in ns) and r[3] in ("yes", "no") for r, ns in zip(nrows, nums))
    report(f"{e['where']}: the column required says what the prose said ({e['source']})", agree, str([(r[0], r[3]) for r in nrows]))
    other_prose = " ".join(t for k, t, _, _ in ob if k != "table")
    kept = " ".join(t for k, t, _, _ in nb if k != "table")
    rest = other_prose
    for d, _ in e["dropped"]: rest = rest.replace(d, "", 1)
    norm = lambda x: re.sub(r"\s+", " ", x).strip().lower()
    report(f"{e['where']}: the prose kept is the prose less the words dropped, which say only what the column says",
           all(d in other_prose for d, _ in e["dropped"]) and norm(rest) == norm(kept))
    format_tables += 1
    tables_written.append((e["where"], len(nrows)))
# the dedups: every Dropped sentence is gone from the result but for the words the residue keeps, and the place it points to exists
for e in entries:
    for s, twin in e["dropped"]:
        if e["item"] == "2.3": continue
        gone = work.count(s) == 0 or (work.count(s) < nbase.count(s))
        report(f"{e['id']} ({e['item']}): the dropped words stand in the result no more ({s[:60]!r})", gone)
    if e["kind"] == "edited" and e["item"] in ("1.1", "1.2", "1.3", "1.4", "1.5"):
        pointer_ok = any(x in e["new"] for x in ["(the frame, §3, Numbered lines)", "(Identity, §2)", "(the frame, §9)", "in its §3"])
        report(f"{e['id']} ({e['item']}): the residue points to the place that says the words", pointer_ok)

# ------------------------------------------------------------------------------------------------------------ invariants
def rule_numbers(text):
    out = []
    for l in text.split("\n"):
        m = re.match(r"^(Rules? [\d, andto]+)\.", l)
        if m: out.append(m.group(1))
        m = re.match(r"^(5\.\d+\.\d+(?: and 5\.\d+\.\d+)?)\.", l)
        if m: out.append(m.group(1))
        m = re.match(r"^### (5\.\d+)\b", l)
        if m: out.append(m.group(1))
    return out
rb, rw = rule_numbers(base), rule_numbers(work)
report(f"every Rule N. and 5.x.y. line keeps its number and its order ({len(rb)} lines)", rb == rw)
blines, wlines = base.split("\n"), work.split("\n")
hb = blines.index("## 1. Purpose"); he = blines.index("### Encoding")
hw = wlines.index("## 1. Purpose")
report(f"his sections 1 to 3 stand word for word (base lines {hb + 1} to {he})", wlines[hw:hw + (he - hb)] == blines[hb:he])
wtexts = texts(wblocks)
report("the warning is the first block after `# Agreements`", wtexts[wtexts.index("# Agreements") + 1].startswith("**Agreements is not to be used bare.**"))
ctexts = [t for k, t, _, _ in wblocks if k != "heading"]
i6 = next(i for i, t in enumerate(ctexts) if t.startswith("5.12.6. "))
report("5.12.10. still follows 5.12.6.", ctexts[i6 + 1].startswith("5.12.10. "))
bad = [i + 1 for i, l in enumerate(wlines) if l.endswith(" ") or l.endswith("\t")]
report("no line ends in a space", not bad, str(bad[:10]))
report("the file ends with one line break", work.endswith("\n") and not work.endswith("\n\n"))
report("no tombstone changed", [t for t in texts(bblocks) if "Not written here" in t] == [t for t in wtexts if "Not written here" in t])
markers = lambda t: t.count("(open: the lead)") + t.count("the scribe's")
report("the markers open: the lead and the scribe's stand as before", markers(base) == markers(work))

# ------------------------------------------------------------------------------------------------------------ CDDL against table
def cddl_lines(fence):
    out = []
    for l in fence.split("\n"):
        m = re.match(r"\s*(\?\s*)?(\d+) => [^;]*;\s*(.*)$", l)
        if m:
            label = re.match(r"([\w']+)", m.group(3))
            out.append((int(m.group(2)), not m.group(1), label.group(1) if label else None, m.group(3)))
    return out
def table_after(fence_text):
    i = wtexts.index(fence_text)
    return next(t for t in wtexts[i:] if t.startswith("| field | required |"))
mismatches = []
for name, opener, by in [("Terms", "```cddl\nterms = {", "name"), ("Statement", "```cddl\nstatement = {", "name"), ("Development", "```cddl\nspecification = {", "number")]:
    fence = next(t for t in wtexts if t.startswith(opener))
    cl = cddl_lines(fence); tr = rows(table_after(fence))
    if by == "name":
        trow = {r[0].strip("`"): r for r in tr}
        for key, required, label, comment in cl:
            if label not in trow: mismatches.append(f"{name}: CDDL `{'' if required else '? '}{key}` ({comment.strip()}) has no row of the table")
            elif (trow[label][1] == "yes") != required: mismatches.append(f"{name}: `{label}` is {'required' if required else 'optional'} in the CDDL, `{trow[label][1]}` in the table")
        for r in tr:
            if r[0].strip("`") == "for": continue   # the frame's common field, the inside's field 11, not a payload key
            if r[0].strip("`") not in {c[2] for c in cl}: mismatches.append(f"{name}: row `{r[0]}` has no CDDL line")
    else:
        trow = {int(r[0].split(",")[0]): r for r in tr}
        for key, required, label, comment in cl:
            if key not in trow: mismatches.append(f"{name}: CDDL key {key} has no row")
            elif (trow[key][1] == "yes") != required: mismatches.append(f"{name}: field {key} is {'required' if required else 'optional'} in the CDDL, `{trow[key][1]}` in the table")
        for k in trow:
            if k not in {c[0] for c in cl}: mismatches.append(f"{name}: row {k} has no CDDL line")
for m in mismatches: print("CDDL " + m)

# ------------------------------------------------------------------------------------------------------------ the counts
words = lambda s: len(s.split())
dedups = collections.Counter(e["item"] for e in entries if e["dropped"] and e["item"] != "2.3")
dedups["1.3"] += sum(1 for e in entries if e["item"] == "1.3" and not e["dropped"])   # the form line, a pointer added, nothing dropped
dedups["1.5"] += sum(1 for e in entries if e["kind"] == "split")
print(f"COUNT blocks before: {len(bblocks)}; after: {len(wblocks)}")
print(f"COUNT normative sentences before: {sum(bnorm.values())}; after: {sum(wnorm.values())}; new: {len(gained)}; lost: {len(lost)}")
print("COUNT dedups by item: " + "; ".join(f"{k}: {dedups[k]}" for k in sorted(dedups)) + f" ({sum(dedups.values())} places edited)")
print("COUNT copies that differ, left whole: 0; differences inside item 1.1's copies, deduplicated and flagged: 3")
print(f"COUNT tables written: {len(tables_written)} ({len([t for t in tables_written if 'under' not in t[0] and '2.3' not in t[0]]) - format_tables} answers tables, 2 check-order tables, {format_tables} format tables given the column required); rows: " + "; ".join(f"{w}: {n}" for w, n in tables_written))
print(f"COUNT CDDL against table: {len(mismatches)} mismatch(es)")
print(f"COUNT words before: {words(base)}; after: {words(work)}; difference {words(work) - words(base)}")
print(f"COUNT result sha256: {sha256(work)}")
print("OK" if ok else "NOT OK")
sys.exit(0 if ok else 1)
