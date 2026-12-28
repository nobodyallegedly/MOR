#!/usr/bin/env python3
"""The guard of pass S4, the listed sentences. Run from the repository root.

The base text is docs/mir/next/MIR.md as it stood on origin/main after passes S1 to S3 (its sha256 below); the working text is the
file on disk. The fifteen edits of the brief (docs/lead/prompts/2026-12-28-scribe-S4-text-fixes.md) are held below as data: for an
edit of a line, the exact find string and its replacement; for an appended sentence, the line's identifying prefix and the sentence;
for an added row, the row and the base line it follows. The guard builds the base with exactly those edits applied and checks that
the working text equals it line by line: every line of the base is present unchanged or is one listed edit's line changed only by
that edit, the three added rows (two of Text's §7, one of the Terms table) are the only added lines, and nothing is removed. It then
checks that the count of sentences carrying MUST, MUST NOT, SHOULD or MAY is the same before and after and that the two such
sentences whose words changed, Appendix A's and rule 41's, changed only as edits 6 and 9 say, that every `Rule N.` and `5.x.y.` line keeps its number and order, that his sections (the frame's
§1, §2 and the definitions that open §3) changed only at edits 1 and 2, that the warning is the first block after `# Agreements`,
that 5.12.10. follows 5.12.6., that no line ends in a space, and that the file ends with one line break. It prints the edits applied
by number with the line before and after, the lines and words before and after, and the result's sha256. The guard writes nothing:
the pass applied the edits from this file's data, by the function `apply`, and the guard then checked the file."""
import collections, hashlib, re, subprocess, sys

MIR = "docs/mir/next/MIR.md"
BASE_SHA256 = "5f80cd141888a3783624d57d7d0273b6be6e7288535335024f87da84f49dd00a"

# The edits. `line` is the base line (counted from 1) the brief gives, or, for an added row, the base line the row follows.
# kind replace: `find` stands once in that line and becomes `new`. kind append: the line opens with `prefix` and `sentence` is added
# at its end. kind add: the base line is `after`, and `row` is added as the line after it.
EDITS = [
    dict(n="1", kind="replace", where="the frame, §1, his: the building ground", line=48,
         find="**The core** is the frozen part of the protocol.",
         new="**The core** is the frozen part of the protocol. It is less a protocol than a building ground: one head everyone shares, "
             "an identity and a text that are the same for all, and as many arms and legs as people build on it, each working with its "
             "own set of community rules and sharing common implementations where they wish.",
         note="the brief's find text reads the sentence without the bold the text puts on its defined term, **The core**"),
    dict(n="2", kind="replace", where="the frame, §3, his: Anchoring", line=85,
         find="**Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time. "
              "Time is defined by that record, never by MOR.",
         new="**Anchoring**: the entry of an act, by its act id, in a record outside MOR, which shows that the act existed by that "
             "point of the record; the proof stands beside the act, in an act that points to the record. Time is defined by that "
             "record, never by MOR."),
    dict(n="3", kind="replace", where="the frame, §3, Numbered lines", line=161,
         find="Three lines are numbered, each read by its own part:",
         new="In the core, three lines are numbered, each read by its own part:"),
    dict(n="4", kind="append", where="the frame, §4, `prev`", line=181,
         prefix="- **`prev`** is read as Sequences says (§3).",
         sentence=" The field is an array so that the first act of a sequence carries it empty; it never holds more than one entry "
                  "(§3, Sequences)."),
    dict(n="5", kind="replace", where="the frame, §6, the task table", line=247,
         find="| 8, 9, 10 | | not given, and never reused |",
         new="| 7, 8, 9, 10 | | not given, and never reused |"),
    dict(n="6", kind="replace", where="the frame, Appendix A", line=298,
         find="one whose label neither this section nor a specification the reader implements defines",
         new="one whose label neither this appendix nor a specification the reader implements defines"),
    dict(n="7", kind="append", where="Identity, type 2, the log position", line=426,
         prefix="The log position is a counter the home keeps,",
         sentence=" The log is the home's, and a home is its operator: an operator running several relays keeps one log across them, "
                  "and rule 44 counts its receipts across them as one home's."),
    dict(n="8", kind="replace", where="Identity, Evidence counts only while its signer's chain keeps it", line=600,
         find="is shown and decides nothing, with one exception.",
         new="is shown and decides nothing, with two exceptions."),
    dict(n="9", kind="replace", where="Identity, rule 41", line=620,
         find="the self-hosted home is authoritative and the others are backups;",
         new="the self-hosted home is authoritative and the others hold and serve the acts, their receipts deciding nothing under "
             "this rule;"),
    dict(n="10a", kind="add", where="Text, §7, the answers table: the not valid row, after the last invalid row", line=824,
         after="| invalid | a Text act that carries `objects` | rule 14; the frame, §5 |",
         row="| not valid | whatever Identity's rules 7 and 34 make not valid of a Text act, as of every everyday act | Identity, "
             "rules 7 and 34 |"),
    dict(n="10b", kind="add", where="Text, §7, the answers table: the shown row, last of the table", line=827,
         after="| fork | of nothing: two Text acts naming one act in `prev` are a matter of the sequence, which Identity checks | "
               "§3, No chain, no tag |",
         row="| shown | `for`, naming the agreement, where a Text act carries it; this part reads nothing in it | the frame, §4; "
             "rule 14 |"),
    dict(n="11", kind="replace", where="Envelopes, §2, Encryption key", line=848,
         find="in a numbered chain, each act replacing the one before it",
         new="in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it"),
    dict(n="12", kind="replace", where="Envelopes, rule 24", line=967,
         find="each stop lives where its act lives (the frame, §2).",
         new="what ends an act of a layer is that layer's part (the frame, §2)."),
    dict(n="13", kind="replace", where="Envelopes, rule 25, the tombstone", line=969,
         find="Rule 25. Not written: the frame, §7.",
         new="Rule 25. Not written: the three verbs are the frame's (the frame, §7)."),
    dict(n="14", kind="replace", where="Money, §2, Payee pointer", line=1067,
         find="in a numbered chain, each act replacing the one before it",
         new="in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it"),
    dict(n="15a", kind="replace", where="Agreements, the Terms table: the keeper row shortened to the keeper's own words", line=1396,
         find="not a socket. Beside them, at field 20, the keepers' socket (task 24): the cMIP that says at how many of them an act "
              "must be; empty means every keeper named (rule 5.8.3). Field 20 is written only beside field 8",
         new="not a socket",
         note="the brief names the text from ` Beside them` as what goes and says the cell ends `not a socket`: the full stop before "
              "it goes with it"),
    dict(n="15b", kind="add", where="Agreements, the Terms table: the row for field 20, after the keeper row", line=1396,
         after="| `keeper` | no | `[+ hash]`: one keeper or several, each by its identifier; not a socket. Beside them, at field 20, "
               "the keepers' socket (task 24): the cMIP that says at how many of them an act must be; empty means every keeper named "
               "(rule 5.8.3). Field 20 is written only beside field 8 | 5.4, 5.5, 5.8; A7 |",
         row="| the keepers' socket (field 20) | no | `socket`: the cMIP that says at how many of the keepers an act must be (task 24); "
             "empty means every keeper named (rule 5.8.3); written only beside `keeper` (field 8) | 5.8; A7 |"),
]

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

def apply(blines):
    """The base's lines with the edits applied: each edited line changed only by its edits, each added row after the line it follows."""
    out = []
    for i, line in enumerate(blines, 1):
        new = line
        for e in EDITS:
            if e["line"] != i or e["kind"] == "add": continue
            if e["kind"] == "replace":
                if new.count(e["find"]) != 1: raise ValueError(f"edit {e['n']}: the find text does not stand once in base line {i}")
                new = new.replace(e["find"], e["new"])
            else:
                if not new.startswith(e["prefix"]): raise ValueError(f"edit {e['n']}: base line {i} does not open with the prefix")
                new = new + e["sentence"]
        out.append(new)
        for e in EDITS:
            if e["kind"] == "add" and e["line"] == i:
                if line != e["after"]: raise ValueError(f"edit {e['n']}: base line {i} is not the row the added row follows")
                out.append(e["row"])
    return out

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

def main():
    base, work = base_text(), open(MIR, encoding="utf-8").read()
    blines, wlines = base.split("\n"), work.split("\n")
    report("the base text is the one this pass started from", sha256(base) == BASE_SHA256)

    # -------------------------------------------------------------------------------------- the edits fit the base as listed
    finds = collections.Counter(e["find"] for e in EDITS if e["kind"] == "replace")
    for e in EDITS:
        i, line = e["line"], blines[e["line"] - 1]
        if e["kind"] == "replace":
            report(f"edit {e['n']} fits base line {i}: the find text stands once in it, and in no other line of the base",
                   line.count(e["find"]) == 1 and base.count(e["find"]) == finds[e["find"]])
        elif e["kind"] == "append":
            report(f"edit {e['n']} fits base line {i}: the prefix names that line alone, and the line ends a sentence",
                   line.startswith(e["prefix"]) and sum(1 for l in blines if l.startswith(e["prefix"])) == 1 and line.endswith("."))
        else:
            report(f"edit {e['n']} fits base line {i}: it is the row the added row follows, and the row is a row of that table",
                   line == e["after"] and line.startswith("| ") and e["row"].startswith("| ") and e["row"].endswith(" |")
                   and e["row"].count(" | ") == line.count(" | "))
    report("the two rows of Text's §7 land where the brief puts them: after the last invalid row, and last of the table",
           blines[824 - 1].startswith("| invalid |") and not blines[825 - 1].startswith("| invalid |")
           and blines[827].strip() == "" and blines[827 - 1].startswith("| fork |"))
    try: expected = apply(blines)
    except ValueError as err: sys.exit(f"FAIL {err}")

    # -------------------------------------------------------------------------------------- the working text is the base with those edits
    same = wlines == expected
    detail = ""
    if not same:
        k = next((k for k in range(min(len(wlines), len(expected))) if wlines[k] != expected[k]), min(len(wlines), len(expected)))
        detail = f"first difference at result line {k + 1}: expected {expected[k][:90]!r}, found {wlines[k][:90] if k < len(wlines) else None!r}"
    report("the working text is the base with exactly the listed edits applied, line by line", same, detail)
    added = len(expected) - len(blines)
    report(f"the added lines are the three rows and nothing else ({added} lines added, none removed)",
           added == 3 and len(wlines) == len(blines) + 3)

    # -------------------------------------------------------------------------------------- normative sentences
    bnorm, wnorm = normative(base), normative(work)
    lost, gained = list((bnorm - wnorm).elements()), list((wnorm - bnorm).elements())
    report(f"the count of sentences carrying MUST, MUST NOT, SHOULD or MAY is the same ({sum(bnorm.values())} before, {sum(wnorm.values())} after)",
           sum(bnorm.values()) == sum(wnorm.values()))
    changed = [e for e in EDITS if e["kind"] == "replace"
               and any(e["find"] in s and NORM.search(s) for s in sentences(blines[e["line"] - 1]))]
    paired = sorted(l.replace(e["find"], e["new"]) for l in lost for e in changed if e["find"] in l)
    report("the normative sentences whose words changed are Appendix A's (edit 6) and rule 41's (edit 9), each changed only as its "
           "edit says; the new sentences carry none",
           [e["n"] for e in changed] == ["6", "9"] and len(lost) == 2 and sorted(gained) == paired,
           f"lost {[s[:60] for s in lost]}, gained {[s[:60] for s in gained]}")

    # -------------------------------------------------------------------------------------- the small invariants
    rb, rw = rule_numbers(base), rule_numbers(work)
    report(f"every Rule N. and 5.x.y. line keeps its number and its order ({len(rb)} lines)", rb == rw)
    hb, he = blines.index("## 1. Purpose"), blines.index("### Encoding")
    hw, hwe = wlines.index("## 1. Purpose"), wlines.index("### Encoding")
    diffs = [k for k in range(he - hb) if hwe - hw == he - hb and blines[hb + k] != wlines[hw + k]]
    his_edits = sorted(e["line"] - 1 - hb for e in EDITS if e["n"] in ("1", "2"))
    report(f"his sections (base lines {hb + 1} to {he}) changed only at edits 1 and 2, lines {blines.index(blines[hb + his_edits[0]]) + 1} and {hb + his_edits[1] + 1}",
           hwe - hw == he - hb and diffs == his_edits and all(wlines[hw + k] == expected[hb + k] for k in diffs))
    nonempty = [l for l in wlines if l.strip()]
    report("the warning is the first block after `# Agreements`",
           nonempty[nonempty.index("# Agreements") + 1].startswith("**Agreements is not to be used bare.**"))
    i6 = next(i for i, l in enumerate(nonempty) if l.startswith("5.12.6. "))
    report("5.12.10. follows 5.12.6.", nonempty[i6 + 1].startswith("5.12.10. "))
    bad = [i + 1 for i, l in enumerate(wlines) if l.endswith(" ") or l.endswith("\t")]
    report("no line ends in a space", not bad, str(bad[:10]))
    report("the file ends with one line break", work.endswith("\n") and not work.endswith("\n\n"))

    # -------------------------------------------------------------------------------------- what was done
    print()
    for e in EDITS:
        i, line = e["line"], blines[e["line"] - 1]
        print(f"EDIT {e['n']} applied: {e['where']}" + (f" (note: {e['note']})" if e.get("note") else ""))
        if e["kind"] == "add":
            print(f"  after base line {i}: {line}")
            print(f"  added: {e['row']}")
        else:
            print(f"  before (base line {i}): {line}")
            print(f"  after: {expected[i - 1]}")
    print()
    words = lambda s: len(s.split())
    print(f"COUNT edits applied: {len(EDITS)} entries for the brief's 15 edits (10 and 15 are two lines each)")
    print(f"COUNT lines before: {len(blines) - 1}; after: {len(wlines) - 1}")
    print(f"COUNT words before: {words(base)}; after: {words(work)}; difference {words(work) - words(base)}")
    print(f"COUNT normative sentences before: {sum(bnorm.values())}; after: {sum(wnorm.values())}")
    print(f"COUNT Rule N. and 5.x.y. lines: {len(rb)}")
    print(f"COUNT result sha256: {sha256(work)}")
    print("OK" if ok else "NOT OK")
    sys.exit(0 if ok else 1)

if __name__ == "__main__":
    main()
