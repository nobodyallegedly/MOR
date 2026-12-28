#!/usr/bin/env python3
"""check-terms.py: the guard of pass S2 (the terms of the rewritten MIR).

It reads the base text from git history (the commit of origin/main whose blob of
docs/mir/next/MIR.md has sha256 BASE_SHA), the working text from disk, and the
edit list docs/mir/next/pass-2-edits.md, and checks that the working text is the
base text with exactly the listed edits, each within its class:

  A  "key N" -> "field N", "keys" -> "fields" before numbers, the table header
     cell "key" -> "field", "The key of `text`" -> "The field of `text`";
     nothing inside a fenced code block; nothing in his sections (lines 43-86)
  B  one show-form -> the matching display-form per token, never at "shown after"
  C  a definition sentence added to an existing line (his line 65 keeps his text
     whole, as a prefix), the one new line (the preface's bare-§N bullet), and
     the count word of the conventions list
  D  the preface: the primer's bold removed, three sentences rewritten

and that no rule changed shape: no MUST/MUST NOT/SHOULD/MAY line added or
removed and each edited one keeps its count of those words; every "Rule N." and
"5.x.y." line present with the same number, in the same order; headings in the
same order; no line ends in a space; the warning is the first block after
"# Agreements". It prints the counts the report quotes. Exit status 0 means pass.

Run from anywhere:  python3 docs/mir/next/check-terms.py
"""
import hashlib, os, re, subprocess, sys
from collections import Counter, OrderedDict

BASE_SHA = '81b67b4fb680740c9110da64254daa3c749e2835e7ca53387872761249e0684e'
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..', '..'))
REL = 'docs/mir/next/MIR.md'
EDITS = os.path.join(HERE, 'pass-2-edits.md')
INVENTORY = os.path.join(HERE, 'terms-inventory.md')
HIS = set(range(43, 87))          # the frame from "## 1. Purpose" to the line before "### Encoding", base numbering
HIS_APPEND_LINE = 65              # the one his line the brief has a sentence appended to (C.1)
INSERT_AFTER = 18                 # the one line added: the preface's fifth convention

fails = []
def fail(msg): fails.append(msg)

def git(*args):
    return subprocess.run(['git', '-C', ROOT] + list(args), check=True, capture_output=True).stdout

def read_base():
    """Walk the history of the file on origin/main (then main, then HEAD) to the commit whose blob is BASE_SHA."""
    for ref in ('origin/main', 'main', 'HEAD'):
        try:
            commits = git('rev-list', ref, '--', REL).decode().split()
        except subprocess.CalledProcessError:
            continue
        for c in commits:
            try:
                blob = git('show', f'{c}:{REL}')
            except subprocess.CalledProcessError:
                continue
            if hashlib.sha256(blob).hexdigest() == BASE_SHA:
                return blob.decode('utf-8'), c, ref
    sys.exit('base text not found in git history (sha256 ' + BASE_SHA[:12] + '…); fetch origin/main')

base_text, base_commit, base_ref = read_base()
work_bytes = open(os.path.join(ROOT, REL), 'rb').read()
work_text = work_bytes.decode('utf-8')
work_sha = hashlib.sha256(work_bytes).hexdigest()
assert base_text.endswith('\n') and work_text.endswith('\n')
B = base_text[:-1].split('\n'); W = work_text[:-1].split('\n')

# ---------- the edit list
edits = []   # (cls, base line or insert-after line, old, new)
cls = None
for raw in open(EDITS, encoding='utf-8'):
    raw = raw.rstrip('\n')
    m = re.match(r'^## Class ([ABCD])', raw)
    if m: cls = m.group(1); continue
    m = re.match(r'^line (\d+): (.*) → (.*)$', raw)
    if m: edits.append((cls, int(m.group(1)), m.group(2), m.group(3))); continue
    m = re.match(r'^after line (\d+):  → (.*)$', raw)
    if m: edits.append((cls, int(m.group(1)), '', m.group(2))); continue
by_line = OrderedDict()
inserts = []
for e in edits:
    if e[2] == '': inserts.append(e)
    else: by_line.setdefault(e[1], []).append(e)
if len(inserts) > 1: fail(f'{len(inserts)} lines added; at most one is allowed')

# ---------- (2) every working line is a base line or the chained new of a listed edit; none dropped or moved
expected = []
for n, old in enumerate(B, 1):
    chain = by_line.get(n, [])
    cur = old
    for (c, ln, o, nw) in chain:
        if o != cur:
            fail(f'line {n}: the `old` of a class {c} edit is not the line as it stands there')
        cur = nw
    expected.append(cur)
    for ins in inserts:
        if ins[1] == n: expected.append(ins[3])
if len(expected) != len(W):
    fail(f'line count: expected {len(expected)} lines, found {len(W)}')
else:
    for i, (e, w) in enumerate(zip(expected, W), 1):
        if e != w:
            fail(f'result line {i} is neither the base line nor the `new` of a listed edit')
            break
for n in by_line:
    if not (1 <= n <= len(B)): fail(f'edit names line {n}, outside the base')

# ---------- fences and spans of the base
fence = set(); inf = False
for i, l in enumerate(B, 1):
    if l.startswith('```'): inf = not inf; fence.add(i); continue
    if inf: fence.add(i)

SHOW = r'\b([Ss]how(?:s|n|ing)?)\b'
DISPLAY = {'show': 'display', 'shows': 'displays', 'shown': 'displayed', 'showing': 'displaying',
           'Show': 'Display', 'Shows': 'Displays', 'Shown': 'Displayed', 'Showing': 'Displaying'}

def classA_ok(n, old, new):
    if n in fence: fail(f'line {n}: class A edit inside a fenced code block'); return
    if n in HIS: fail(f'line {n}: class A edit touches his sections'); return
    # the allowed rewrite, applied mechanically, must reproduce `new`; code spans untouched
    def rewrite(l):
        l = re.sub(r'\bThe key of `text`', 'The field of `text`', l)
        parts = re.split(r'(`[^`]*`)', l); out = []
        for p in parts:
            if p.startswith('`') and p.endswith('`') and len(p) >= 2: out.append(p); continue
            p = re.sub(r'\b([Kk])ey (\d+)\b', lambda m: ('F' if m.group(1) == 'K' else 'f') + 'ield ' + m.group(2), p)
            p = re.sub(r'\b([Kk])eys(,| not listed,)? (\d+)\b', lambda m: ('F' if m.group(1) == 'K' else 'f') + 'ields' + (m.group(2) or '') + ' ' + m.group(3), p)
            out.append(p)
        l = ''.join(out)
        if l.startswith('| key |'): l = '| field |' + l[len('| key |'):]
        return l
    if rewrite(old) != new:
        fail(f'line {n}: class A edit is not the key→field rewrite alone')
    # and every difference is one of the allowed forms
    a = old.split(' '); b = new.split(' ')
    if len(a) != len(b): fail(f'line {n}: class A edit changes the number of words'); return
    for x, y in zip(a, b):
        if x == y: continue
        if re.fullmatch(r'\(?[Kk]eys?,?', x) and re.fullmatch(r'\(?[Ff]ields?,?', y): continue
        if x == '`text`**' or y == x: continue
        fail(f'line {n}: class A edit changes "{x}" to "{y}"')

def classB_ok(n, old, new):
    if n in fence: fail(f'line {n}: class B edit inside a fenced code block'); return
    if n in HIS: fail(f'line {n}: class B edit touches his sections'); return
    toks_o = list(re.finditer(SHOW, old)); toks_n = list(re.finditer(r'\b([Ss]how(?:s|n|ing)?|[Dd]isplay(?:s|ed|ing)?)\b', new))
    # same text once every show-form is mapped to a display-form where the new text has one
    rebuilt = new; changed = 0
    pos_o = [m.start() for m in toks_o]
    # walk: new must equal old with some show-forms replaced by their display-form
    i = j = 0; out = []; k = 0
    # simpler: diff by words
    a = old.split(' '); b = new.split(' ')
    if len(a) != len(b): fail(f'line {n}: class B edit changes the number of words'); return
    for x, y in zip(a, b):
        if x == y: continue
        mx = re.match(r'^(\W*)([Ss]how(?:s|n|ing)?)(\W*)$', x); my = re.match(r'^(\W*)([Dd]isplay(?:s|ed|ing)?)(\W*)$', y)
        if not (mx and my and mx.group(1) == my.group(1) and mx.group(3) == my.group(3) and DISPLAY.get(mx.group(2)) == my.group(2)):
            fail(f'line {n}: class B edit changes "{x}" to "{y}", not a show-form to its display-form'); continue
        changed += 1
    if changed == 0: fail(f'line {n}: class B edit changes no show-form')
    # never at "shown after" / "no order shown between"
    for m in re.finditer(r'\b[Dd]isplayed after\b|order displayed between', new):
        fail(f'line {n}: class B edit touched "shown after"')

def classC_ok(n, old, new):
    if n in fence: fail(f'line {n}: class C edit inside a fenced code block'); return
    if old == '':
        if n != INSERT_AFTER: fail(f'the added line is after line {n}, not after line {INSERT_AFTER}')
        if not new.startswith('- **A bare §N.**'): fail('the added line is not the bare-§N convention')
        return
    if n in HIS:
        if n != HIS_APPEND_LINE or not new.startswith(old) or old == new:
            fail(f'line {n}: a class C edit touches his sections other than by appending to line {HIS_APPEND_LINE}')
        elif not re.fullmatch(r' [A-Z][^.]*\*stated cost\*[^.]*\.', new[len(old):]):
            fail(f'line {n}: what is appended to his line is not one sentence marking *stated cost*')
        return
    if n == 13:
        if not (old == 'Four conventions hold throughout:' and new == 'Five conventions hold throughout:'):
            fail('line 13: the only allowed change is the count of conventions')
        return
    # a sentence inserted into an existing line: old is a prefix + suffix of new, one sentence between
    k = 0
    while k < min(len(old), len(new)) and old[k] == new[k]: k += 1
    suffix = old[k:]
    if not new.endswith(suffix) or len(new) <= len(old):
        fail(f'line {n}: class C edit is not one sentence added to the line'); return
    added = new[k:len(new) - len(suffix)]
    if not re.fullmatch(r'\s?[A-Z][^.]*\.\s?', added):
        fail(f'line {n}: class C addition is not one sentence: {added!r}')

def classD_ok(n, old, new):
    if not (9 <= n <= 41): fail(f'line {n}: class D edit outside the preface'); return
    if n in (9, 11, 16): return   # the three rewritten sentences; checked by eye and by the counts below
    m = re.match(r'^- \*\*([^*]+)\*\*: (.*)$', old)
    if not (m and new == f'- {m.group(1)}: {m.group(2)}'):
        fail(f'line {n}: class D edit to the primer is not the bold removed alone')

for (c, n, old, new) in edits:
    {'A': classA_ok, 'B': classB_ok, 'C': classC_ok, 'D': classD_ok}[c](n, old, new)

# ---------- (5) MUST / MUST NOT / SHOULD / MAY
NORM = r'\b(MUST NOT|MUST|SHOULD NOT|SHOULD|MAY)\b'
def normcount(lines): return sum(1 for l in lines if re.search(NORM, l))
if normcount(B) != normcount(W): fail('the number of lines holding MUST/MUST NOT/SHOULD/MAY changed')
for n, chain in by_line.items():
    old = B[n - 1]; new = chain[-1][3]
    if Counter(re.findall(NORM, old)) != Counter(re.findall(NORM, new)):
        fail(f'line {n}: the count of MUST/MUST NOT/SHOULD/MAY changed')
for ins in inserts:
    if re.search(NORM, ins[3]): fail('the added line holds a normative word')

# ---------- (6) structure
def rules(lines): return [m.group(1) for l in lines for m in [re.match(r'^(Rule \d+|5\.\d+\.\d+)\. ', l)] if m]
if rules(B) != rules(W): fail('the sequence of "Rule N." and "5.x.y." lines changed')
def heads(lines): return [(len(m.group(1)), m.group(2)) for l in lines for m in [re.match(r'^(#+) (.*)$', l)] if m]
hb, hw = heads(B), heads(W)
if [h[0] for h in hb] != [h[0] for h in hw]: fail('the sequence of heading levels changed')
else:
    for (lb, tb), (lw, tw) in zip(hb, hw):
        if tb != tw and not (re.sub(SHOW, lambda m: DISPLAY[m.group(1)], tb) == tw):
            fail(f'heading changed: {tb!r} -> {tw!r}')
for i, l in enumerate(W, 1):
    if l.endswith(' '): fail(f'result line {i} ends in a space')
ag = [i for i, l in enumerate(W, 1) if l == '# Agreements']
if len(ag) != 1: fail('"# Agreements" not found once')
else:
    nxt = next((l for l in W[ag[0]:] if l.strip()), '')
    if not nxt.startswith('**Agreements is not to be used bare.**'): fail('the warning is not the first block after "# Agreements"')
# every bold term bold exactly once after the pass; exceptions printed (not a failure: the body's own duplicates predate the pass)
def bold_norm(s):
    s = s.strip().rstrip('.:').strip().lower(); s = re.sub(r'^(the|a|an) ', '', s)
    return {'cmips': 'cmip', 'layers': 'layer', 'formats': 'format', 'keys': 'key', 'kinds': 'kind'}.get(s, s)
def bold_counts(lines):
    c = Counter(); where = {}
    for i, l in enumerate(lines, 1):
        for m in re.finditer(r'\*\*(.+?)\*\*', l):
            if m.group(1).startswith('*'): continue   # the marking *Included commentary*, not a term
            k = bold_norm(m.group(1)); c[k] += 1; where.setdefault(k, []).append(i)
    return c, where
cb, wb_ = bold_counts(B); cw, ww = bold_counts(W)
# "used before defined": the term's words occur, outside its bold lines, on an earlier line (mechanical; the inventory's judged count is in terms-inventory.md)
def used_before(lines, where):
    n = 0
    for k, ls in where.items():
        if len(k) < 3: continue
        pat = re.compile(r'\b' + re.escape(k) + r's?\b', re.I)
        first = min(ls)
        if any(pat.search(l) for i, l in enumerate(lines, 1) if i < first): n += 1
    return n
def show_class_table():
    """Part 2 of the inventory: (line.n, form, class) for the base text."""
    rows = []
    if not os.path.exists(INVENTORY): return rows
    for l in open(INVENTORY, encoding='utf-8'):
        cells = l.rstrip('\n').split(' | ')
        if len(cells) < 4 or not re.match(r'^\| \d+\.\d+$', cells[0]): continue
        m = re.match(r'^([a-e])(?: \((.*)\))?$', cells[2])
        if not (m and re.fullmatch(r'[Ss]how(?:s|n|ing)?', cells[1])): continue
        ln, nth = cells[0][2:].split('.')
        rows.append((int(ln), int(nth), cells[1], m.group(1), m.group(2) or ''))
    return rows
rows = show_class_table()
def result_line(n): return n + 1 if n > INSERT_AFTER else n
show_before = Counter(r[3] for r in rows)
show_after = Counter()
if rows:
    for (ln, nth, form, c, note) in rows:
        wl = W[result_line(ln) - 1]
        toks = list(re.finditer(r'\b([Ss]how(?:s|n|ing)?|[Dd]isplay(?:s|ed|ing)?)\b', wl))
        if nth > len(toks): fail(f'show table row {ln}.{nth}: token not found in the result'); continue
        t = toks[nth - 1].group(1)
        is_display = t.lower().startswith('display')
        should = (c == 'c' and 'his' not in note)
        if is_display != should: fail(f'show {ln}.{nth} ({c}): {"changed" if is_display else "not changed"} where it should {"" if should else "not "}be')
        show_after['c→display' if is_display else c] += 1
# the three forms the pass replaces must leave no client's verb behind: counted, not failed
# ---------- (7) counts
def words(lines): return sum(len(l.split()) for l in lines)
ec = Counter(e[0] for e in edits)
print(f'base: commit {base_commit[:12]} on {base_ref}, sha256 {BASE_SHA}')
print(f'result: sha256 {work_sha}')
print(f'lines: base {len(B)}, result {len(W)}, added {len(inserts)}, equal after the addition: {len(B) + len(inserts) == len(W)}')
print(f'edits: A {ec["A"]}, B {ec["B"]}, C {ec["C"]}, D {ec["D"]}, total {len(edits)}, on {len(by_line)} base lines')
def bold_summary(c): return f'{sum(1 for v in c.values() if v == 1)} once, {sum(1 for v in c.values() if v > 1)} twice or more, {len(c)} distinct'
print(f'bold terms before: {bold_summary(cb)}; used before defined (mechanical) {used_before(B, wb_)}; bold without definition: see terms-inventory.md, table 1b (labels)')
print(f'bold terms after:  {bold_summary(cw)}; used before defined (mechanical) {used_before(W, ww)}')
print('bold twice or more after the pass: ' + ', '.join(f'{k} ({",".join(map(str, ww[k]))})' for k, v in sorted(cw.items()) if v > 1))
print(f'show by class before: ' + ', '.join(f'{k} {show_before[k]}' for k in sorted(show_before)) + f' (total {sum(show_before.values())})')
print(f'show by class after:  ' + ', '.join(f'{k} {show_after[k]}' for k in sorted(show_after)) + f' (total {sum(show_after.values())})')
print(f'show-forms in the result: {sum(len(re.findall(SHOW, l)) for i, l in enumerate(W, 1))}; display-forms: {sum(len(re.findall(r"\b[Dd]isplay(?:s|ed|ing)?\b", l)) for l in W)} (2 were there before the pass)')
print(f'normative lines: base {normcount(B)}, result {normcount(W)}; rules: {len(rules(B))} before, {len(rules(W))} after')
print(f'words: base {words(B)}, result {words(W)}')
if fails:
    print('\nFAIL:'); [print(' - ' + f) for f in fails]; sys.exit(1)
print('\nPASS')
