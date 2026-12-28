#!/usr/bin/env python3
"""The guard of pass S5, the mechanics and the numbering. Run from the repository root.

The base text is docs/mir/next/MIR.md as it stood on origin/main before the pass (its sha256 below), and the base companion
likewise; the result is the two files on disk; the edits of part A are docs/mir/next/pass-5-edits.md, one entry per change with its
old and new text in full, in the base's numbering; the concordance is docs/mir/next/concordance.md. The guard rebuilds the result
from the base, the edits and the concordance and compares, and checks what that comparison does not: that the concordance is a
bijection and matches the rule lines of both texts in order, that every normative sentence is conserved but for the listed edits,
that every citation of the result and of the companion resolves, that his sections stand word for word save mapped numbers, the
warning, the markers, and the small invariants. `python3 check-mechanics.py apply` writes the result files from the base; without
an argument it checks the files on disk. It prints the counts the report quotes.

The one transform (the mapper) is written once and used by both modes: the apply writes what the mapper gives, the check compares
the files on disk with what the mapper gives from the base, the edits and the concordance as the files hold them, and the other
checks do not use the mapper at all."""
import collections, hashlib, re, subprocess, sys

MIR = "docs/mir/next/MIR.md"
COMPANION = "docs/mir/next/MIR-companion.md"
CONCORDANCE = "docs/mir/next/concordance.md"
EDITS = "docs/mir/next/pass-5-edits.md"
BASE_SHA256 = "1e13fa7b26f046f6c25ac240eea35e6004ac2e4e3879727797b7945356871f13"
COMPANION_BASE_SHA256 = "6fdfea9bd06d61b31d9135a1bde218f59d5d3156159741440b1327f628e52a86"
PARTS = ["Identity", "Text", "Envelopes", "Money", "Agreements", "Development"]
FRAME = "the frame"
LAYERS = [FRAME] + PARTS
PROMOTED = ["Which rotation counts, at a position", "What stops a chain", "Resolving an operator",
            "Evidence counts only while its signer's chain keeps it", "A fork of the identity chain", "Log summaries and audits",
            "Inclusion proofs travel", "The homeless procedure", "Which value counts"]
KEPT_TITLED = ["The end", "An agreement has no vault, no routing declaration and no rotation",
               "Every verifier gives the same answer from the same inputs"]
FRAME_SECTIONS = {9: 8}
CONCORDANCE_TITLE = "Concordance of the renumbering of 28 December"

ok = True
def report(name, good, detail=""):
    global ok
    ok = ok and good
    print(("PASS " if good else "FAIL ") + name + (": " + detail if detail else ""))
def sha256(text): return hashlib.sha256(text.encode("utf-8")).hexdigest()
def git(*args): return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout
def base_text(path, sha):
    for ref in ["origin/main", "main"]:
        try: text = git("show", f"{ref}:{path}")
        except subprocess.CalledProcessError: continue
        if sha256(text) == sha: return text
        for commit in git("log", "--format=%H", ref, "--", path).split():
            text = git("show", f"{commit}:{path}")
            if sha256(text) == sha: return text
    sys.exit(f"FAIL no version of {path} on origin/main has sha256 {sha}")

HEADING = re.compile(r"^#{1,6} ")
def split_blocks(text):
    """S1's recipe. A heading line is a block of its own; a table, a fenced code block and a bullet (a line opening `- ` with the
    lines under it) are each one block; any other run of non-empty lines is one block. Each block carries its heading path."""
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

# ------------------------------------------------------------------------------------------------------------ the concordance
RULE_LINE = re.compile(r"^(Rules?) ([0-9][0-9, andto]*)\. (.*)$")
AGR_RULE_LINE = re.compile(r"^(5\.\d+\.\d+)(?: and (5\.\d+\.\d+))?\. (.*)$")
AGR_SECTION = re.compile(r"^### (5\.\d+)(?: (.*))?$")
def parse_numbers(s):
    """`1`, `10 and 11`, `37 to 39`, `1, 2 and 3` as a list of ints."""
    out = []
    for item in re.split(r", | and ", s):
        m = re.match(r"(\d+) to (\d+)$", item)
        if m: out += list(range(int(m.group(1)), int(m.group(2)) + 1))
        else: out.append(int(item))
    return out
def is_tombstone(rest):
    return bool(re.match(r"^(?:[^.]+\. )?Not written", rest))
def title_of(rest):
    m = re.match(r"^(.*?)\.(?: |$)", rest)
    return m.group(1) if m else rest

def build_concordance(base):
    """Old number -> new number for every rule of every part, in order of appearance; Agreements' sections and rules; the frame's
    §9 -> §8. Tombstones (a rule line saying only Not written) are removed; the promoted check blocks take the next number."""
    conc = {"parts": {p: {"rules": [], "removed": [], "promoted": []} for p in PARTS if p != "Agreements"},
            "agreements": {"sections": [], "rules": [], "removed": []}, "frame": {"sections": [(9, 8, "Open technical parameters")]}}
    lines = base.split("\n"); part = None; count = 0; sec_count = 0; rule_in_sec = 0; cur_sec_new = None; cur_sec_old = None
    for i, l in enumerate(lines):
        if l.startswith("# "): part = l[2:]; count = 0; continue
        if part not in PARTS: continue
        if part != "Agreements":
            m = RULE_LINE.match(l)
            if m:
                nums = parse_numbers(m.group(2)); rest = m.group(3)
                if is_tombstone(rest): conc["parts"][part]["removed"].append((nums, l)); continue
                assert len(nums) == 1 and m.group(1) == "Rule", (i + 1, l[:60])
                count += 1; conc["parts"][part]["rules"].append((nums[0], count, title_of(rest))); continue
            m = re.match(r"^#### (.*)$", l)
            if m and m.group(1) in PROMOTED:
                count += 1; conc["parts"][part]["promoted"].append((m.group(1), count))
        else:
            m = AGR_SECTION.match(l)
            if m:
                old = m.group(1); title = m.group(2) or ""
                nxt = lines[i + 2] if i + 2 < len(lines) else ""
                if not title and nxt.startswith("Not written"):
                    conc["agreements"]["removed"].append(([old], l + "\n\n" + nxt)); cur_sec_old = old; cur_sec_new = None; continue
                sec_count += 1; cur_sec_old = old; cur_sec_new = f"5.{sec_count}"; rule_in_sec = 0
                conc["agreements"]["sections"].append((old, cur_sec_new, title)); continue
            m = AGR_RULE_LINE.match(l)
            if m:
                olds = [m.group(1)] + ([m.group(2)] if m.group(2) else []); rest = m.group(3)
                if is_tombstone(rest): conc["agreements"]["removed"].append((olds, l)); continue
                assert len(olds) == 1 and cur_sec_new and olds[0].startswith(cur_sec_old + "."), (i + 1, l[:60])
                rule_in_sec += 1
                conc["agreements"]["rules"].append((olds[0], f"{cur_sec_new}.{rule_in_sec}", title_of(rest)))
    return conc

def normalized(conc):
    """The concordance with every list sorted, for comparison (the file sorts by old number, the builder follows the base)."""
    srt = lambda L: sorted(L, key=repr)
    return {"parts": {p: {k: srt(v) for k, v in d.items()} for p, d in conc["parts"].items()},
            "agreements": {k: srt(v) for k, v in conc["agreements"].items()}, "frame": {k: srt(v) for k, v in conc["frame"].items()}}

class Mapping:
    """Lookups over a concordance."""
    def __init__(self, conc):
        self.rule = {p: {o: n for o, n, _ in d["rules"]} for p, d in conc["parts"].items()}
        self.removed = {p: {o for olds, _ in d["removed"] for o in olds} for p, d in conc["parts"].items()}
        self.promoted = {p: dict(d["promoted"]) for p, d in conc["parts"].items()}
        self.agr_rule = {o: n for o, n, _ in conc["agreements"]["rules"]}
        self.agr_section = {o: n for o, n, _ in conc["agreements"]["sections"]}
        self.agr_removed = {o for olds, _ in conc["agreements"]["removed"] for o in olds}
        self.frame_section = {o: n for o, n, _ in conc["frame"]["sections"]}
        self.conc = conc

def pointer_of_tombstone(text, part, mapping):
    """Where the removed number's matter now stands: the tombstone's own pointers, their citations mapped, each named with its
    layer (a tombstone saying `the frame states it` points into the frame)."""
    m = RULE_LINE.match(text) or AGR_RULE_LINE.match(text)
    if m: text = m.group(3)
    mapped = map_citations(text, part, mapping, None, None, "tombstone", strict=False)
    frame_states = "the frame states" in mapped
    out = []
    for m in re.finditer(r"(?:(" + LAYER_RE + r")(?:'s|') )?\(([^()]*)\)", mapped):
        inner = m.group(2)
        if not re.search(r"§\d|\brules? \d|5\.\d", inner): continue
        if re.match(r"^" + LAYER_RE + r"[,']", inner): pass
        elif m.group(1): inner = m.group(1) + ", " + inner
        else: inner = ("the frame, " if frame_states else part + ", ") + inner
        out.append(inner)
    if not out:
        m = re.search(r"Not written(?: here)?: (.*?)\.?$", mapped)
        if m and re.search(r"§\d|\brules? \d|5\.\d", m.group(1)): out.append(m.group(1))
    return "; ".join(out)

def write_concordance(conc, mapping):
    L = [f"# {CONCORDANCE_TITLE}", "",
         "*The scribe's, pass S5, a record of work and no decision. Every rule of every part is renumbered consecutively in order of "
         "appearance; the lines that only said a number was not written are removed; the check blocks under `####` headings "
         "that stated a rule became rules with the heading as title; the frame's §9 became §8; Agreements' sections and rules "
         "are renumbered the same way. Type, field, kind and task numbers did not change. A row whose new number reads "
         "\"removed\" is a tombstone taken out, its words in the title column, and after \"removed; \" the place its matter now "
         "stands, in the new numbering. Lists of old numbers in other documents (the seams, the reports, the data files, the "
         "companion's records of how each part was written) carry the numbers of the text of 22 December: read them through this "
         "table.*", ""]
    for part in [p for p in PARTS if p != "Agreements"]:
        d = conc["parts"][part]
        L += [f"## {part}", "", "| old | new | title |", "| --- | --- | --- |"]
        rows = [(o, str(n), t) for o, n, t in d["rules"]]
        for olds, text in d["removed"]:
            ptr = pointer_of_tombstone(text, part, mapping)
            for o in olds: rows.append((o, "removed" + ("; " + ptr if ptr else ""), text))
        rows.sort(key=lambda r: r[0])
        for o, n, t in rows: L.append(f"| {o} | {n} | {t} |")
        for title, n in sorted(d["promoted"], key=lambda x: x[1]): L.append(f"| check block | {n} | {title} |")
        L.append("")
    L += ["## Agreements, sections", "", "| old | new | title |", "| --- | --- | --- |"]
    rows = [(o, n, t) for o, n, t in conc["agreements"]["sections"]]
    for olds, text in conc["agreements"]["removed"]:
        if "\n" in text:
            for o in olds: rows.append((o, "removed", text.replace("### " + o + "\n\n", "")))
    rows.sort(key=lambda r: [int(x) for x in r[0].split(".")])
    for o, n, t in rows: L.append(f"| {o} | {n} | {t} |")
    L += ["", "## Agreements, rules", "", "| old | new | title |", "| --- | --- | --- |"]
    rows = [(o, n, t) for o, n, t in conc["agreements"]["rules"]]
    for olds, text in conc["agreements"]["removed"]:
        if "\n" not in text:
            for o in olds: rows.append((o, "removed", text))
    rows.sort(key=lambda r: [int(x) for x in r[0].split(".")])
    for o, n, t in rows: L.append(f"| {o} | {n} | {t} |")
    L += ["", "## The frame", "", "| old | new | title |", "| --- | --- | --- |"]
    for o, n, t in conc["frame"]["sections"]: L.append(f"| §{o} | §{n} | {t} |")
    L.append("")
    return "\n".join(L)

def parse_concordance(text):
    conc = {"parts": {p: {"rules": [], "removed": [], "promoted": []} for p in PARTS if p != "Agreements"},
            "agreements": {"sections": [], "rules": [], "removed": []}, "frame": {"sections": []}}
    section = None; removed_seen = {}
    for l in text.split("\n"):
        if l.startswith("## "): section = l[3:]; continue
        if not l.startswith("| ") or l.startswith("| old |") or l.startswith("| ---"): continue
        cells = [c.strip() for c in l[1:-1].split(" | ")]
        o, n, t = cells[0], cells[1], " | ".join(cells[2:])
        if section in conc["parts"]:
            d = conc["parts"][section]
            if o == "check block": d["promoted"].append((t, int(n)))
            elif n.startswith("removed"): removed_seen.setdefault((section, t), []).append(int(o))
            else: d["rules"].append((int(o), int(n), t))
        elif section == "Agreements, sections":
            if n.startswith("removed"): removed_seen.setdefault(("Agreements", "### " + o + "\n\n" + t), []).append(o)
            else: conc["agreements"]["sections"].append((o, n, t))
        elif section == "Agreements, rules":
            if n.startswith("removed"): removed_seen.setdefault(("Agreements", t), []).append(o)
            else: conc["agreements"]["rules"].append((o, n, t))
        elif section == "The frame":
            conc["frame"]["sections"].append((int(o[1:]), int(n[1:]), t))
    for (sec, t), olds in removed_seen.items():
        (conc["agreements"] if sec == "Agreements" else conc["parts"][sec])["removed"].append((olds, t))
    return conc

# ------------------------------------------------------------------------------------------------------------ the mapper
class MappingError(Exception): pass
LAYER_RE = r"(?:[Tt]he frame|Identity|Text|Envelopes|Money|Agreements|Development)"
CIT = re.compile(r"\b(?P<word>[Rr]ules?) (?P<list>\d+(?:\.\d+)*(?:\([a-z]\))?(?:(?:, | and | to )\d+(?:\.\d+)*(?:\([a-z]\))?)*)"
                 r"|(?P<agr>(?<![\d.§])5\.\d+(?:\.\d+)?(?:\([a-z]\))?(?![\d.]))"
                 r"|(?P<sec>§(?P<secn>\d+)(?!\.\d))")
def norm_layer(x): return FRAME if x.lower() == FRAME else x
def fragment_context(text, pos, default, in_purpose=False):
    """The layer a citation at `pos` belongs to: the layer named at the head of its fragment (`(Identity, rules 7 and 34)`,
    `Text, rules 3 and 4; the frame, §5`), the possessive just before it (`Identity's rules 7 and 34`, `the frame's §3`), in a
    part's §1 the layer of the `of <Layer>, …` segment it stands in, else the enclosing part. Returns (layer, how)."""
    before = text[:pos]
    m = re.search(r"(" + LAYER_RE + r")(?:'s|')\s*\(?\s*$", before)
    if m: return norm_layer(m.group(1)), "possessive"
    m = re.search(r"(" + LAYER_RE + r"), $", before)
    if m: return norm_layer(m.group(1)), "qualified"
    s = max(before.rfind(c) for c in "();|")
    head = before[s + 1:]
    m = re.match(r"\s*(" + LAYER_RE + r"),? ", head)
    if m and (head.strip().startswith(m.group(1) + ",") or head.strip() == m.group(1)): return norm_layer(m.group(1)), "qualified"
    if m and re.match(r"\s*" + LAYER_RE + r", ", head): return norm_layer(m.group(1)), "qualified"
    if in_purpose:
        segs = list(re.finditer(r"\bof (" + LAYER_RE + r"), ", before))
        colon = before.rfind(": ")
        if segs and segs[-1].start() > colon >= 0: return norm_layer(segs[-1].group(1)), "segment"
    return default, "bare"
def render_list(items, seps):
    """items: lists of new numbers (one per original item; several where a range broke); seps: the original separators."""
    out = []
    for k, it in enumerate(items):
        if len(it) == 1: s = it[0]
        else:
            last = k == len(items) - 1
            s = ", ".join(it[:-1]) + (" and " if last else ", ") + it[-1]
        out.append(s)
        if k < len(seps): out.append(seps[k])
    return "".join(out)
def map_rule_list(lst, ctx, mapping, where, strict=True):
    parts = re.split(r"(, | and | to )", lst)
    nums = parts[0::2]; seps = parts[1::2]
    items = []; i = 0; new_seps = []
    def one(tok):
        m = re.match(r"(\d+(?:\.\d+)*)(\([a-z]\))?$", tok); core, suf = m.group(1), m.group(2) or ""
        if "." in core:
            if ctx != "Agreements": raise MappingError(f"{where}: `{tok}` read as {ctx}'s")
            if core.count(".") == 2:
                if core in mapping.agr_removed or core not in mapping.agr_rule: raise MappingError(f"{where}: Agreements' {core} is removed or unknown")
                return mapping.agr_rule[core] + suf
            if core in mapping.agr_removed or core not in mapping.agr_section: raise MappingError(f"{where}: Agreements' section {core} is removed or unknown")
            return mapping.agr_section[core] + suf
        if ctx == FRAME: raise MappingError(f"{where}: `rule {tok}` read as the frame's")
        if ctx == "Agreements": raise MappingError(f"{where}: `rule {tok}` read as Agreements'")
        n = int(core)
        if n in mapping.removed[ctx] or n not in mapping.rule[ctx]:
            if not strict: return tok  # left as it stands: the comparison that runs non-strictly sees the same token on both sides
            raise MappingError(f"{where}: {ctx}'s rule {n} is removed or unknown")
        return str(mapping.rule[ctx][n]) + suf
    while i < len(nums):
        if i < len(seps) and seps[i] == " to ":
            a, b = nums[i], nums[i + 1]
            if "." in a:
                pa, ya = a.rsplit(".", 1); pb, yb = b.rsplit(".", 1); assert pa == pb, where
                olds = [f"{pa}.{y}" for y in range(int(ya), int(yb) + 1)]
            else: olds = [str(n) for n in range(int(a), int(b) + 1)]
            news = [one(o) for o in olds]
            def key(s): return [int(x) for x in re.sub(r"\(.*\)", "", s).split(".")]
            consecutive = all(key(news[k + 1])[:-1] == key(news[k])[:-1] and key(news[k + 1])[-1] == key(news[k])[-1] + 1 for k in range(len(news) - 1))
            if consecutive: items.append([news[0] + " to " + news[-1]])
            else: items.append(sorted(news, key=key))
            if i + 1 < len(seps): new_seps.append(seps[i + 1])
            i += 2
        else:
            items.append([one(nums[i])])
            if i < len(seps): new_seps.append(seps[i])
            i += 1
    return render_list(items, new_seps)
def map_citations(text, part, mapping, section=None, log=None, where="", strict=True):
    """Every citation of `text` repointed. `part` is the enclosing part (or the frame); `section` the enclosing `## N.` heading."""
    in_purpose = section is not None and section.startswith("## 1. ")
    out = []; last = 0
    for m in CIT.finditer(text):
        ctx, how = fragment_context(text, m.start(), part, in_purpose)
        old = m.group(0)
        if m.group("word"):
            new = m.group("word") + " " + map_rule_list(m.group("list"), ctx, mapping, where, strict)
        elif m.group("agr"):
            if ctx != "Agreements": raise MappingError(f"{where}: `{old}` read as {ctx}'s")
            new = map_rule_list(old, ctx, mapping, where)
        else:
            n = int(m.group("secn"))
            if ctx == FRAME:
                if n in mapping.frame_section: new = f"§{mapping.frame_section[n]}"
                else: new = old
            else:
                if n == 9 and strict: raise MappingError(f"{where}: bare §9 read as {ctx}'s")
                new = f"§{mapping.frame_section[9]}" if n == 9 else old
        if log is not None and new != old: log.append((where, ctx, how, old, new))
        out.append(text[last:m.start()]); out.append(new); last = m.end()
    out.append(text[last:])
    return "".join(out)

# ------------------------------------------------------------------------------------------------------------ the edits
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
            cur = dict(id=m.group(1), item=m.group(2), kind=m.group(3), where=m.group(4), old=None, new=None, note=None)
            entries.append(cur); i += 1; continue
        if cur is None: i += 1; continue
        if l in ("Old:", "New:"):
            block, i = fenced(i + 1); cur[l[:-1].lower()] = block; continue
        if l.startswith("Note: "): cur["note"] = l[len("Note: "):]
        if l.startswith("Line: "): cur["line"] = int(l[len("Line: "):])
        i += 1
    return entries
def apply_edits(text, entries):
    """Each entry names one base line (`Line: N`), whose text must read exactly as its Old; New replaces the line (several lines
    where New holds line breaks), or the line goes (`removed`), with one adjacent blank line so that no double blank is left."""
    cur = [[i + 1, l] for i, l in enumerate(text.split("\n"))]
    for e in entries:
        ks = [k for k, (n, _) in enumerate(cur) if n == e.get("line")]
        if len(ks) != 1: raise MappingError(f"{e['id']} ({e['item']}): base line {e.get('line')} is not in the text")
        k = ks[0]
        if cur[k][1] != e["old"]: raise MappingError(f"{e['id']} ({e['item']}): line {e['line']} does not read as Old: {cur[k][1][:80]!r}")
        if e["kind"] == "removed":
            del cur[k]
            if 0 < k < len(cur) and cur[k][1] == "" and cur[k - 1][1] == "": del cur[k]
        else:
            new = e["new"].split("\n"); cur[k][1] = new[0]
            for j, nl in enumerate(new[1:], 1): cur.insert(k + j, [None, nl])
    return "\n".join(l for _, l in cur)

# ------------------------------------------------------------------------------------------------------------ the transform
def transform_mir(base, conc, entries, log=None, strict=True):
    """The base with the listed edits, then the mapper: tombstones removed, promoted check blocks made rules, rule lines,
    section headings and the frame's §9 renumbered, every citation repointed. Edits are written in the base's numbering."""
    mapping = Mapping(conc)
    text = apply_edits(base, entries)
    lines = text.split("\n"); out = []; part = FRAME; section = None; i = 0
    removed_texts = {t for p in conc["parts"].values() for _, t in p["removed"]} | {t for _, t in conc["agreements"]["removed"] if "\n" not in t}
    removed_agr_sections = {olds[0]: t for olds, t in conc["agreements"]["removed"] if "\n" in t}
    in_fence = False
    while i < len(lines):
        l = lines[i]
        if l.startswith("```"): in_fence = not in_fence
        if not in_fence:
            if l.startswith("# "): part = l[2:] if l[2:] in PARTS else FRAME; section = None
            elif l.startswith("## "): section = l
        where = f"{part}, line {i + 1}"
        if not in_fence and l in removed_texts:
            # drop the tombstone and the blank line after it
            i += 1
            if i < len(lines) and lines[i] == "" and out and out[-1] == "": i += 1
            continue
        m = AGR_SECTION.match(l) if part == "Agreements" else None
        if m and m.group(1) in removed_agr_sections:
            i += 3
            if i < len(lines) and lines[i] == "" and out and out[-1] == "": i += 1
            continue
        if not in_fence and part == FRAME:
            m = re.match(r"^## (\d+)\. (.*)$", l)
            if m and int(m.group(1)) in mapping.frame_section:
                out.append(f"## {mapping.frame_section[int(m.group(1))]}. {m.group(2)}"); i += 1; continue
        if not in_fence and part in mapping.promoted and l.startswith("#### ") and l[5:] in mapping.promoted[part]:
            assert lines[i + 1] == "" and lines[i + 2] != "" and (i + 3 >= len(lines) or lines[i + 3] == ""), where
            assert lines[i + 2].startswith(l[5:] + ". "), where  # the paragraph opens with the heading's words: they become the title
            body = map_citations(lines[i + 2], part, mapping, section, log, where, strict)
            out.append(f"Rule {mapping.promoted[part][l[5:]]}. {body}"); i += 3; continue
        if not in_fence and part in mapping.rule:
            m = RULE_LINE.match(l)
            if m:
                n = int(m.group(2))
                l = f"Rule {mapping.rule[part][n]}. " + map_citations(m.group(3), part, mapping, section, log, where, strict)
                out.append(l); i += 1; continue
        if not in_fence and part == "Agreements":
            m = AGR_SECTION.match(l)
            if m:
                out.append(f"### {mapping.agr_section[m.group(1)]}" + (" " + m.group(2) if m.group(2) else "")); i += 1; continue
            m = AGR_RULE_LINE.match(l)
            if m:
                out.append(f"{mapping.agr_rule[m.group(1)]}. " + map_citations(m.group(3), part, mapping, section, log, where, strict)); i += 1; continue
        if part == "Development" and l.startswith("| ") and l.endswith(" |") and re.match(r"^\| \d+, \w", l) and section and section.startswith("## 3."):
            cells = l[2:-2].split(" | ")
            if len(cells) == 4:  # the format table: field | required | value | read by
                frags = cells[3].split("; ")
                for k, fr in enumerate(frags):
                    if re.match(r"^\d+(, \d+)*$", fr):
                        frags[k] = ", ".join(str(mapping.rule["Development"][int(x)]) for x in fr.split(", "))
                        if log is not None and frags[k] != fr: log.append((where, "Development", "read by", fr, frags[k]))
                cells[3] = "; ".join(frags)
                l = "| " + " | ".join(cells) + " |"
        out.append(map_citations(l, part, mapping, section, log, where, strict)); i += 1
    result = "\n".join(out)
    assert "\n\n\n" not in result, "a double blank line"
    return result

COMPANION_SECTION_PART = {"## 1.": FRAME, "## 2.": FRAME, "## 3.": FRAME, "## 4.": "Identity", "## 5.": "Text", "## 6.": "Envelopes",
                          "## 7.": "Money", "## 8.": "Agreements", "## 9.": "Development"}
def transform_companion(cbase, conc, allow, log=None, force=None):
    """The companion with every citation repointed and nothing else changed; `allow` is the set of (line, token) pairs that are
    records of the old numbering and are left as they stand; `force` the (line, token, layer) triples whose layer the companion's
    sentence gives in a way the fragment rule does not read (a possessive governing across a parenthetical)."""
    mapping = Mapping(conc); lines = cbase.split("\n"); out = []; part = FRAME; force = force if force is not None else FORCE
    for i, l in enumerate(lines):
        for k, p in COMPANION_SECTION_PART.items():
            if l.startswith(k + " "): part = p
        where = f"companion, line {i + 1}"
        if l.startswith("### 5.") or l.startswith("## "): out.append(l if not l.startswith("### §") else map_citations(l, part, mapping, None, log, where)); continue
        # citations to removed numbers that are records: masked before mapping, restored after
        masks = {}
        for (ln, tok) in allow:
            if ln == i + 1:
                assert tok in l, (where, tok)
                key = f"\x00{len(masks)}\x00"; masks[key] = tok; l = l.replace(tok, key, 1)
        for (ln, tok, layer) in force:
            if ln == i + 1:
                assert tok in l, (where, tok)
                key = f"\x00{len(masks)}\x00"; masks[key] = map_citations(tok, layer, mapping, None, log, where + f" (as {layer}'s)"); l = l.replace(tok, key, 1)
        l = l.replace("Fable 5.2", "Fable \x01")
        def rules_paren(m):
            inner = m.group(1)
            new = re.sub(r"\d+", lambda x: str(mapping.rule[part][int(x.group(0))]), inner)
            if log is not None and new != inner: log.append((where, part, "rules (…)", inner, new))
            return "rules (" + new + ")"
        l = re.sub(r"rules \(([\d, ]+(?: and [\d, ]+)*(?: and parts of [\d, ]+(?: and \d+)?)?)\)", rules_paren, l)
        l = map_citations(l, part, mapping, None, log, where, strict=False)  # a bare §9 in the companion is the frame's: no part has a §9
        l = l.replace("Fable \x01", "Fable 5.2")
        for key, tok in masks.items(): l = l.replace(key, tok)
        out.append(l)
    return "\n".join(out)
def concordance_section(conc_text):
    """The concordance as the companion's last section: its headings one level down."""
    body = conc_text.split("\n", 1)[1]
    body = re.sub(r"^## ", "### ", body, flags=re.M)
    return f"\n## {CONCORDANCE_TITLE}\n" + body

# ------------------------------------------------------------------------------------------------------------ records of the old numbering in the companion, left as they stand
FORCE = [(226, "§3, Chains", FRAME), (233, "rule 13", "Identity")]
ALLOW = [(247, "type 5"), (249, "type 2"), (30, "rule 16"), (139, "Rule 9"), (163, "rules 10 and 11"), (163, "rule 36"),
         (222, "Rule 16 became not written"), (222, '"rule 17"'), (222, '"rule 34"'), (222, "rule 32 names Text's rules"),
         (226, "rule 16"), (226, "rule 16"), (226, "rules 1, 2, 3, 7, 10, 13, 14 and 20"), (226, "rule 25"), (226, "rule 28"),
         (226, "rule 32"), (226, "rule 23"), (235, "Rule 16"), (237, "Envelopes rule 24"), (258, "rule 16"),
         (393, "5.4.2"), (393, "5.4.4"), (393, "5.5.2(b)"), (393, "5.6.2"), (393, "5.10.4"), (393, "5.10.5"), (393, "5.11"), (393, "5.12.8")]

# ------------------------------------------------------------------------------------------------------------ the checks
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

def targets_of(result):
    """What a citation can point at in the result: rules per part, Agreements' sections, `## N.` sections per layer, the frame's
    subsection headings and bold labels per section, tasks, types, appendices."""
    T = {"rule": {p: set() for p in PARTS}, "agr_rule": set(), "agr_section": set(), "section": {l: set() for l in LAYERS}, "type_retired": {p: set() for p in PARTS},
         "sub": {l: collections.defaultdict(set) for l in LAYERS}, "task": set(), "type": {p: set() for p in PARTS}, "appendix": set()}
    part = FRAME; section = None; in_fence = False
    for l in result.split("\n"):
        if l.startswith("```"): in_fence = not in_fence; continue
        if in_fence: continue
        if l.startswith("# "): part = l[2:] if l[2:] in PARTS else FRAME; section = None; continue
        if l.startswith("## "):
            m = re.match(r"^## (\d+)\. ", l)
            if m: T["section"][part].add(int(m.group(1))); section = int(m.group(1))
            elif l.startswith("## Appendix "): T["appendix"].add(l[12]); section = l[12]
            else: section = None
            continue
        if l.startswith("### Type "): T["type"][part].add(int(re.match(r"### Type (\d+)", l).group(1)))
        if part in PARTS:
            for m in re.finditer(r"\bTypes? ([\d, and]+?) (?:is|are) not written", l): T["type_retired"][part].update(int(x) for x in re.findall(r"\d+", m.group(1)))
            for m in re.finditer(r"\btype (\d+) is not defined", l): T["type_retired"][part].add(int(m.group(1)))
        if l.startswith("### ") and section is not None:
            m = AGR_SECTION.match(l)
            if m and part == "Agreements": T["agr_section"].add(m.group(1))
            T["sub"][part][section].add(l[4:])
        if l.startswith("#### ") and section is not None: T["sub"][part][section].add(l[5:])
        m = RULE_LINE.match(l)
        if m and part in PARTS: T["rule"][part].update(parse_numbers(m.group(2)))
        m = AGR_RULE_LINE.match(l)
        if m and part == "Agreements": T["agr_rule"].add(m.group(1))
        if section is not None:
            for b in re.findall(r"\*\*([^*]+?)\*\*", l): T["sub"][part][section].add(re.sub(r"[.:]$", "", b))
        if part == FRAME and section == 6 and l.startswith("| "):
            cells = [c.strip() for c in l[1:-1].split(" | ")]
            if cells[1] in PARTS: T["task"].update(int(x) for x in cells[0].split(", "))
    return T
CIT_FULL = re.compile(CIT.pattern + r"|(?P<task>\btasks? (?P<tlist>\d+(?:(?:, | and | to )\d+)*))|(?P<type>\btypes? (?P<ylist>\d+(?:(?:, | and | to )\d+)*))|(?P<app>Appendix (?P<appl>[AB]))")
def citations(text, part, in_purpose=False):
    """Every citation of `text` with its layer: (layer, kind, value, token)."""
    out = []
    for m in CIT_FULL.finditer(text):
        ctx, how = fragment_context(text, m.start(), part, in_purpose)
        tok = m.group(0)
        if m.group("word") or m.group("agr"):
            lst = m.group("list") or m.group("agr")
            for item in re.split(r", | and ", lst):
                r = re.match(r"(\d+(?:\.\d+)*)(?:\([a-z]\))? to (\d+(?:\.\d+)*)", item)
                if r:
                    a, b = r.group(1), r.group(2)
                    if "." in a: pa, ya = a.rsplit(".", 1); items = [f"{pa}.{y}" for y in range(int(ya), int(b.rsplit('.', 1)[1]) + 1)]
                    else: items = [str(n) for n in range(int(a), int(b) + 1)]
                else: items = [re.sub(r"\([a-z]\)", "", item)]
                for it in items: out.append((ctx, "rule", it, tok))
        elif m.group("sec"):
            n = int(m.group("secn")); out.append((ctx, "section", n, tok))
            after = text[m.end():m.end() + 80]
            s = re.match(r", ([A-Z][^;:)|.*]*?)(?=[;:)|.*]|, [a-z]|$)", after)
            if s: out.append((ctx, "sub", (n, s.group(1).strip()), tok + s.group(0)))
        elif m.group("task"):
            for item in re.split(r", | and ", m.group("tlist")):
                r = re.match(r"(\d+) to (\d+)", item)
                for n in (range(int(r.group(1)), int(r.group(2)) + 1) if r else [int(item)]): out.append((FRAME, "task", n, tok))
        elif m.group("type"):
            if text[max(0, m.start() - 6):m.start()] == "major " or re.match(r" (?:is|are) not (?:defined|written)", text[m.end():m.end() + 16]): continue
            for item in re.split(r", | and ", m.group("ylist")):
                r = re.match(r"(\d+) to (\d+)", item)
                for n in (range(int(r.group(1)), int(r.group(2)) + 1) if r else [int(item)]): out.append((ctx, "type", n, tok))
        elif m.group("app"): out.append((FRAME, "appendix", m.group("appl"), tok))
    return out
def resolves(c, T):
    ctx, kind, v, tok = c
    if kind == "rule":
        if "." in v:
            if ctx != "Agreements": return False
            return v in (T["agr_rule"] if v.count(".") == 2 else T["agr_section"])
        if ctx in (FRAME, "Agreements"): return False
        return int(v) in T["rule"][ctx]
    if kind == "section": return v in T["section"][ctx]
    if kind == "sub":
        n, sub = v
        subs = T["sub"][ctx][n]
        one = lambda x: x in subs or any(x == s.split(",")[0] for s in subs) or any(s.startswith(x) for s in subs)
        return one(sub) or all(one(x) for x in sub.split(", "))
    if kind == "task": return v in T["task"]
    if kind == "type": return ctx in PARTS and (v in T["type"][ctx] or v in T["type_retired"][ctx])
    if kind == "appendix": return v in T["appendix"]
    return False
def all_citations_mir(text):
    out = []; part = FRAME; section = None; in_fence = False
    for i, l in enumerate(text.split("\n")):
        if l.startswith("```"): in_fence = not in_fence
        if not in_fence and l.startswith("# "): part = l[2:] if l[2:] in PARTS else FRAME; section = None
        elif not in_fence and l.startswith("## "): section = l
        if RULE_LINE.match(l) or AGR_RULE_LINE.match(l) or AGR_SECTION.match(l) or re.match(r"^## \d+\. ", l): 
            body = re.sub(r"^(Rules? [\d, andto]+\. |5\.\d+\.\d+\. |### 5\.\d+|## \d+\. )", "", l)
        else: body = l
        for c in citations(body, part, in_purpose=section is not None and section.startswith("## 1. ")): out.append((i + 1, part) + c)
    return out
def all_citations_companion(text, allow, mapping=None, force=()):
    out = []; part = FRAME
    for i, l in enumerate(text.split("\n")):
        for k, p in COMPANION_SECTION_PART.items():
            if l.startswith(k + " "): part = p
        if l == "## " + CONCORDANCE_TITLE: break
        if l.startswith("## ") or l.startswith("### ") or l.startswith("| "): continue
        for (ln, tok) in allow:
            if ln == i + 1: l = l.replace(tok, " " * len(tok), 1)
        for (ln, tok, layer) in force:
            if ln == i + 1:
                mtok = map_citations(tok, layer, mapping, None, None, "force") if mapping else tok
                assert mtok in l, (i + 1, mtok)
                l = l.replace(mtok, " " * len(mtok), 1); out += [(i + 1, part) + c for c in citations(mtok, layer)]
        l = l.replace("Fable 5.2", "Fable    ")
        for c in citations(l, part): out.append((i + 1, part) + c)
    return out

def check():
    base = base_text(MIR, BASE_SHA256); cbase = base_text(COMPANION, COMPANION_BASE_SHA256)
    result = open(MIR, encoding="utf-8").read(); companion = open(COMPANION, encoding="utf-8").read()
    conc_text = open(CONCORDANCE, encoding="utf-8").read(); entries = parse_edits(open(EDITS, encoding="utf-8").read())
    report("the base text and the base companion are the ones this pass started from", sha256(base) == BASE_SHA256 and sha256(cbase) == COMPANION_BASE_SHA256)
    # 1. the concordance
    built = build_concordance(base); conc = parse_concordance(conc_text); mapping = Mapping(conc)
    report("1a. the concordance file is the one built from the base's rule lines in order of appearance", normalized(conc) == normalized(built),
           "" if normalized(conc) == normalized(built) else "differs")
    good = True; details = []
    for part, d in conc["parts"].items():
        news = sorted(n for _, n, _ in d["rules"]) + sorted(n for _, n in d["promoted"])
        olds = [o for o, _, _ in d["rules"]] + [o for olds, _ in d["removed"] for o in olds]
        base_nums = [n for l in base.split("\n") if RULE_LINE.match(l) for n in []]
        if sorted(news) != list(range(1, len(news) + 1)): good = False; details.append(f"{part}: new numbers not 1..{len(news)}")
        if len(set(olds)) != len(olds): good = False; details.append(f"{part}: an old number twice")
    secs = sorted((n for _, n, _ in conc["agreements"]["sections"]), key=lambda s: int(s.split(".")[1]))
    if secs != [f"5.{i}" for i in range(1, len(secs) + 1)]: good = False; details.append("Agreements: sections not 5.1..")
    for o, n, _ in conc["agreements"]["sections"]:
        rules = [r for _, r, _ in conc["agreements"]["rules"] if r.startswith(n + ".")]
        if sorted(int(r.rsplit(".", 1)[1]) for r in rules) != list(range(1, len(rules) + 1)): good = False; details.append(f"Agreements {n}: rules not consecutive")
    report("1b. the concordance is a bijection: new numbers consecutive from 1 in every part and section, no old number twice", good, "; ".join(details))
    # the result's rule lines, read directly, are the concordance's new numbers and titles in order
    good = True; details = []; part = None; seen = collections.defaultdict(list); agr_secs = []; agr_rules = collections.defaultdict(list)
    for l in result.split("\n"):
        if l.startswith("# "): part = l[2:]; continue
        if part not in PARTS: continue
        m = RULE_LINE.match(l)
        if m and part != "Agreements":
            assert m.group(1) == "Rule", l[:40]; seen[part].append((int(m.group(2)), title_of(m.group(3))))
        m = AGR_SECTION.match(l)
        if m and part == "Agreements": agr_secs.append((m.group(1), m.group(2) or ""))
        m = AGR_RULE_LINE.match(l)
        if m and part == "Agreements": agr_rules[agr_secs[-1][0]].append((m.group(1), title_of(m.group(3))))
    for part, d in conc["parts"].items():
        expected = sorted([(n, t) for _, n, t in d["rules"]] + [(n, t) for t, n in d["promoted"]])
        if seen[part] != expected:
            good = False; details.append(f"{part}: " + "; ".join(f"{a} vs {b}" for a, b in zip(seen[part], expected) if a != b)[:200])
        if [n for n, _ in seen[part]] != list(range(1, len(seen[part]) + 1)): good = False; details.append(f"{part}: not 1..k in order")
    by_new = lambda x: int(x[0].split(".")[1])
    exp_secs = sorted([(n, t) for _, n, t in conc["agreements"]["sections"]], key=by_new)
    if agr_secs != exp_secs: good = False; details.append("Agreements sections differ")
    if [n for n, _ in agr_secs] != [f"5.{i}" for i in range(1, len(agr_secs) + 1)]: good = False; details.append("Agreements sections not 5.1.. in order")
    for o, n, t in conc["agreements"]["rules"]:
        sec = n.rsplit(".", 1)[0]
        if (n, t) not in agr_rules[sec]: good = False; details.append(f"Agreements {n} not under {sec}")
    for sec, rs in agr_rules.items():
        if [int(r.rsplit(".", 1)[1]) for r, _ in rs] != list(range(1, len(rs) + 1)): good = False; details.append(f"Agreements {sec}: not consecutive")
    report("1c. the result's rule lines, read directly, carry the concordance's new numbers and titles, consecutive and in order", good, "; ".join(details)[:600])
    report("1d. no tombstone line stands in the result, and the titled blocks that stay are there",
           not any(is_tombstone(RULE_LINE.match(l).group(3)) for l in result.split("\n") if RULE_LINE.match(l))
           and not any(AGR_RULE_LINE.match(l) and is_tombstone(AGR_RULE_LINE.match(l).group(3)) for l in result.split("\n"))
           and "### 5.11\n" not in result + "\n" and all(f"#### {t}" in result for t in KEPT_TITLED)
           and not any(f"#### {t}" in result for t in PROMOTED))
    # 2. same text, new numbers
    log = []
    try: expected = transform_mir(base, conc, entries, log)
    except MappingError as e: report("2. the result is the base with the listed edits and the renumbering, and nothing else", False, str(e)); expected = None
    if expected is not None:
        same = expected == result
        detail = ""
        if not same:
            eb, rb = collections.Counter(texts(split_blocks(expected))), collections.Counter(texts(split_blocks(result)))
            detail = "missing: " + "; ".join(repr(t[:80]) for t in (eb - rb)) + " | extra: " + "; ".join(repr(t[:80]) for t in (rb - eb))
        report(f"2. the result is the base with the listed edits and the renumbering, and nothing else ({len(entries)} edits, {len(log)} citations repointed)", same, detail[:1500])
    # 3. normative sentences
    mapped_base = transform_mir(base, conc, [], None, strict=False)
    bnorm, rnorm = normative(mapped_base), normative(result)
    lost, gained = bnorm - rnorm, rnorm - bnorm
    def part_of(where):
        for l in LAYERS:
            if where.startswith(l + ",") or where.startswith(l + " "): return l
        return FRAME
    exp_lost, exp_gained = collections.Counter(), collections.Counter()
    for e in entries:
        p = part_of(e["where"]); sec = "## 1. " if "§1" in e["where"] else None
        if e["old"]: exp_lost.update(normative(map_citations(e["old"], p, mapping, sec, None, e["id"], strict=False)))
        if e["new"] and e["kind"] != "removed": exp_gained.update(normative(map_citations(e["new"], p, mapping, sec, None, e["id"], strict=False)))
    unexplained_lost = lost - exp_lost; unexplained_gained = gained - exp_gained
    report(f"3. every normative sentence is conserved but for the listed edits ({sum(bnorm.values())} before, {sum(rnorm.values())} after; {sum(lost.values())} changed by the edits)",
           not unexplained_lost and not unexplained_gained,
           "lost: " + "; ".join(s[:80] for s in unexplained_lost) + " | gained: " + "; ".join(s[:80] for s in unexplained_gained))
    # 2b. same text, new numbers, read without the mapper: the base with the edits, the tombstones and the promoted headings
    # handled by hand, every citation token and rule number masked on both sides, must equal the result masked the same way
    def masked_lines(text):
        out = []; part = FRAME; section = None; in_fence = False
        for l in text.split("\n"):
            if l.startswith("```"): in_fence = not in_fence
            if not in_fence:
                if l.startswith("# "): part = l[2:] if l[2:] in PARTS else FRAME; section = None
                elif l.startswith("## "): section = l
                l = re.sub(r"^Rule \d+\.", "Rule N.", l); l = re.sub(r"^5\.\d+\.\d+\.", "5.N.N.", l); l = re.sub(r"^### 5\.\d+", "### 5.N", l); l = re.sub(r"^## \d+\.", "## N.", l)
                if part == "Development" and section and section.startswith("## 3.") and re.match(r"^\| \d+, \w", l) and l.count(" | ") == 3:
                    cells = l[2:-2].split(" | "); cells[3] = re.sub(r"\d+", "N", cells[3]); l = "| " + " | ".join(cells) + " |"
            l = CIT_FULL.sub("§CIT§", l)  # in a fenced block too: a CDDL comment's citation is repointed like any other
            out.append(l)
        return out
    def by_hand(text):
        lines = text.split("\n"); out = []; i = 0; in_fence = False
        while i < len(lines):
            l = lines[i]
            if l.startswith("```"): in_fence = not in_fence
            if not in_fence:
                m = RULE_LINE.match(l) or AGR_RULE_LINE.match(l)
                if m and is_tombstone(m.group(3)):
                    i += 1
                    if i < len(lines) and lines[i] == "" and out and out[-1] == "": i += 1
                    continue
                if l == "### 5.11" and lines[i + 2].startswith("Not written"):
                    i += 3
                    if i < len(lines) and lines[i] == "" and out and out[-1] == "": i += 1
                    continue
                if l.startswith("#### ") and l[5:] in PROMOTED:
                    assert lines[i + 2].startswith(l[5:] + ". ")
                    out.append(f"Rule N. {lines[i + 2]}"); i += 3; continue
            out.append(l); i += 1
        return "\n".join(out)
    hand = masked_lines(by_hand(apply_edits(base, entries))); got = masked_lines(result)
    diffs = [(k + 1, a, b) for k, (a, b) in enumerate(zip(hand, got)) if a != b]
    report(f"2b. read without the mapper, every line of the result is the base's line with its citation tokens and rule numbers masked ({len(got)} lines)",
           not diffs and len(hand) == len(got), "; ".join(f"line {k}: {a[:70]!r} vs {b[:70]!r}" for k, a, b in diffs[:8]) + ("" if len(hand) == len(got) else f"; lengths {len(hand)} vs {len(got)}"))
    # 4. every citation resolves
    T = targets_of(result)
    cits = all_citations_mir(result); bad = [c for c in cits if not resolves(c[2:], T)]
    report(f"4a. every citation of the result resolves ({len(cits)} citations)", not bad, "; ".join(f"line {c[0]}: {c[5]!r} as {c[2]}'s" for c in bad[:20]))
    ccits = all_citations_companion(companion, ALLOW, mapping, FORCE); cbad = [c for c in ccits if not resolves(c[2:], T)]
    report(f"4b. every citation of the companion resolves, the listed records of the old numbering excepted ({len(ccits)} citations, {len(ALLOW)} records)", not cbad,
           "; ".join(f"line {c[0]}: {c[5]!r} as {c[2]}'s" for c in cbad[:20]))
    # 5. his sections
    blines, rlines = base.split("\n"), result.split("\n")
    hb, he = blines.index("## 1. Purpose"), blines.index("### Encoding"); hw = rlines.index("## 1. Purpose")
    his_expected = [map_citations(l, FRAME, mapping, None, None, "his") for l in blines[hb:he]]
    changed_his = [(hb + k + 1, blines[hb + k], his_expected[k]) for k in range(he - hb) if blines[hb + k] != his_expected[k]]
    report(f"5. his sections 1 to 3 stand word for word save mapped numbers (base lines {hb + 1} to {he}; {len(changed_his)} lines renumbered)",
           rlines[hw:hw + (he - hb)] == his_expected)
    # 6. the warning, the markers, the small invariants
    rtexts = texts(split_blocks(result))
    report("6a. the warning is the first block after `# Agreements`", rtexts[rtexts.index("# Agreements") + 1].startswith("**Agreements is not to be used bare.**"))
    bm, rm = base.count("open: the lead"), result.count("open: the lead")
    removed_by_edits = sum(e["old"].count("open: the lead") - (0 if e["kind"] == "removed" else e["new"].count("open: the lead")) for e in entries)
    kept_at = ["**A key delivery for an act that reaches no Text act.**", "**A socket naming a specification that is no cMIP**",
               "**A number in field 2 that the frame's table does not give**", "**A number in field 16 that the frame does not count**"]
    gone_at = ["**The field of `text` on a bake**", "**Where the chain holds no custody declaration**", "The relay questions, by name",
               "**The seven names, and the root.**", "**The names of the relay questions", "**The anchoring cMIP's proof**"]
    kept_ok = all(any(lab in l and "open: the lead" in l for l in rlines) for lab in kept_at)
    gone_ok = all(any(lab in l for l in rlines) and not any(lab in l and "open: the lead" in l for l in rlines) for lab in gone_at)
    report(f"6b. the markers: open: the lead stands {rm} times ({bm} before, {removed_by_edits} removed by the listed edits), kept where A.12 keeps it and gone where it removes it; the scribe's stands {result.count(chr(116) + 'he scribe' + chr(39) + 's')} times ({base.count(chr(116) + 'he scribe' + chr(39) + 's')} before, 1 reworded)",
           rm == bm - removed_by_edits and kept_ok and gone_ok and result.count("the scribe's") == base.count("the scribe's") - 1)
    bad = [i + 1 for i, l in enumerate(rlines) if l.endswith(" ") or l.endswith("\t")]
    report("6c. no line ends in a space; the file ends with one line break; no double blank line", not bad and result.endswith("\n") and not result.endswith("\n\n") and "\n\n\n" not in result, str(bad[:10]))
    def numbered(text):
        out = []; part = FRAME; section = None
        for l in text.split("\n"):
            if l.startswith("# "): part = l[2:] if l[2:] in PARTS else FRAME; section = None
            elif l.startswith("## "): section = l
            if l.startswith("### Type "): out.append(l)
            if part == FRAME and section and section.startswith("## 6.") and re.match(r"^\| \d", l): out.append(l)
            out += re.findall(r"(?:Types?|Kinds?|Fields?|D2 and D4|Scheme 3)\b[^.\n]*?never reused[^.\n]*\.", l)
            out += re.findall(r"\btype \d+ is not defined", l)
        return out
    report("6d. type, task, kind and field numbers: every `### Type N,` heading, every row of the frame's task table and every sentence naming a number never reused stand as in the base",
           numbered(base) == numbered(result), "; ".join(f"{a[:60]!r} vs {b[:60]!r}" for a, b in zip(numbered(base), numbered(result)) if a != b)[:400])
    # 7. the companion
    clog = []
    try:
        cexp = transform_companion(cbase, conc, ALLOW, clog) + concordance_section(conc_text)
        same = cexp == companion
        detail = ""
        if not same:
            el, cl = cexp.split("\n"), companion.split("\n")
            detail = "; ".join(f"line {k + 1}: {a[:60]!r} vs {b[:60]!r}" for k, (a, b) in enumerate(zip(el, cl)) if a != b)[:800] + (f"; lengths {len(el)} vs {len(cl)}" if len(el) != len(cl) else "")
        report(f"7. the companion is the base companion with every citation repointed and the concordance appended as its last section ({len(clog)} citations repointed)", same, detail)
    except MappingError as e: report("7. the companion is the base companion with every citation repointed", False, str(e))
    report("7b. the companion ends with one line break and no line ends in a space", companion.endswith("\n") and not companion.endswith("\n\n") and not any(l.endswith(" ") for l in companion.split("\n")))
    # the counts
    words = lambda s: len(s.split())
    nrules = {p: len(conc["parts"][p]["rules"]) + len(conc["parts"][p]["promoted"]) for p in conc["parts"]}
    print(f"COUNT rules written per part: " + "; ".join(f"{p}: {n}" for p, n in nrules.items()) + f"; Agreements: {len(conc['agreements']['rules'])} under {len(conc['agreements']['sections'])} sections")
    print(f"COUNT rules renumbered: " + "; ".join(f"{p}: {sum(1 for o, n, _ in conc['parts'][p]['rules'] if o != n)}" for p in conc["parts"]) + f"; Agreements: {sum(1 for o, n, _ in conc['agreements']['rules'] if o != n)} rules, {sum(1 for o, n, _ in conc['agreements']['sections'] if o != n)} sections")
    print(f"COUNT check blocks made rules: {sum(len(d['promoted']) for d in conc['parts'].values())}")
    print(f"COUNT tombstones removed: " + "; ".join(f"{p}: {sum(len(olds) for olds, _ in conc['parts'][p]['removed'])} numbers in {len(conc['parts'][p]['removed'])} lines" for p in conc["parts"]) + f"; Agreements: {sum(len(olds) for olds, _ in conc['agreements']['removed'])} numbers in {len(conc['agreements']['removed'])} lines")
    print(f"COUNT citations repointed: {len(log)} in the text, {len(clog)} in the companion")
    print(f"COUNT edits of part A and consequences: {len(entries)}; by item: " + "; ".join(f"{k}: {v}" for k, v in sorted(collections.Counter(e['item'] for e in entries).items())))
    print(f"COUNT normative sentences before: {sum(bnorm.values())}; after: {sum(rnorm.values())}")
    print(f"COUNT blocks before: {len(split_blocks(base))}; after: {len(split_blocks(result))}; lines before: {base.count(chr(10))}; after: {result.count(chr(10))}; words before: {words(base)}; after: {words(result)}")
    print(f"COUNT companion lines before: {cbase.count(chr(10))}; after: {companion.count(chr(10))}")
    print(f"COUNT result sha256: {sha256(result)}; companion sha256: {sha256(companion)}")
    print("OK" if ok else "NOT OK")
    return 0 if ok else 1

def apply(logpath=None):
    base = base_text(MIR, BASE_SHA256); cbase = base_text(COMPANION, COMPANION_BASE_SHA256)
    conc = build_concordance(base); mapping = Mapping(conc); conc_text = write_concordance(conc, mapping)
    entries = parse_edits(open(EDITS, encoding="utf-8").read()) if __import__("os").path.exists(EDITS) else []
    log = []; result = transform_mir(base, conc, entries, log)
    clog = []; companion = transform_companion(cbase, conc, ALLOW, clog) + concordance_section(conc_text)
    open(MIR, "w", encoding="utf-8").write(result); open(COMPANION, "w", encoding="utf-8").write(companion)
    open(CONCORDANCE, "w", encoding="utf-8").write(conc_text)
    if logpath:
        with open(logpath, "w", encoding="utf-8") as f:
            for row in log + clog: f.write(" | ".join(row) + "\n")
    print(f"applied: {len(entries)} edits, {len(log)} citations repointed in the text, {len(clog)} in the companion")

if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "apply": apply(sys.argv[2] if len(sys.argv) > 2 else None)
    else: sys.exit(check())
