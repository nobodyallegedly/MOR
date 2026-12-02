#!/usr/bin/env python3
"""Payloads of encoding 3 (docs/agreements-from-scratch/encoding-3.md at commit
fa209841), written by a stranger from that text alone.

Standard library only. Writes payloads.json beside this file.

H(x) is the SHA-256 of the ASCII label x: TEST DATA, not real identities,
acts or specifications.
"""
import hashlib
import json
import os

# ---------------------------------------------------------------- test data
def H(label):
    """SHA-256 of an ASCII test label. Test data."""
    return hashlib.sha256(label.encode("ascii")).digest()

LABELS = [
    "test:ana", "test:ben", "test:words-1", "test:cmip-k1", "test:keeper-1",
    "test:keeper-2", "test:cmip-k9", "test:terms-1", "test:spec-other",
    "test:cmip-k3", "test:cmip-k7", "test:root-a",
]
NAMES = {H(l): "H(%s)" % l for l in LABELS}

# Encoding 3, E2: SPEC_DRAFT_26, as given there (not recomputed: "A writer
# uses the hash as given here, never one recomputed from a copy of their own").
SPEC_DRAFT_26 = bytes.fromhex(
    "07d1fb0455d1fbe307d153f9c8d612cbd7caf584fcd959a72183faa1348f1456")
NAMES[SPEC_DRAFT_26] = "SPEC_DRAFT_26"

NULL = object()  # CBOR null (simple value 22)

# ------------------------------------------- deterministic CBOR (Identity 16)
def _head(major, n):
    if n < 24:
        return bytes([(major << 5) | n])
    for ai, size in ((24, 1), (25, 2), (26, 4), (27, 8)):
        if n < (1 << (8 * size)):
            return bytes([(major << 5) | ai]) + n.to_bytes(size, "big")
    raise ValueError("integer too large")

def enc(v):
    if v is NULL:
        return b"\xf6"
    if isinstance(v, bool):
        return b"\xf5" if v else b"\xf4"
    if isinstance(v, int):
        if v < 0:
            raise ValueError("no negative integers here")
        return _head(0, v)
    if isinstance(v, bytes):
        return _head(2, len(v)) + v
    if isinstance(v, str):
        b = v.encode("utf-8")
        return _head(3, len(b)) + b
    if isinstance(v, list):
        return _head(4, len(v)) + b"".join(enc(x) for x in v)
    if isinstance(v, dict):
        items = sorted((enc(k), enc(x)) for k, x in v.items())
        keys = [k for k, _ in items]
        if len(set(keys)) != len(keys):
            raise ValueError("duplicate key")
        return _head(5, len(v)) + b"".join(k + x for k, x in items)
    raise TypeError(type(v))

def diag(v):
    """CBOR diagnostic notation, with test hashes shown by their labels."""
    if v is NULL:
        return "null"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, bytes):
        return NAMES.get(v, "h'%s'" % v.hex())
    if isinstance(v, list):
        return "[" + ", ".join(diag(x) for x in v) + "]"
    if isinstance(v, dict):
        ks = sorted(v, key=enc)
        return "{" + ", ".join("%s: %s" % (diag(k), diag(v[k])) for k in ks) + "}"
    raise TypeError(type(v))

def set_sorted(xs):
    """E18: a set's entries in the bytewise order of their encodings."""
    return sorted(xs, key=enc)

# ------------------------------------------------------------- the examples
def socket(cmip):
    # E7: [cmip, params]; a cMIP that takes none is given null.
    return [cmip, NULL]

def y1():
    return {
        2: [[0, H("test:ana")], [0, H("test:ben")]],     # parties, writer's order
        3: [0],                                          # authors: ana
        4: [H("test:words-1"), socket(H("test:cmip-k1"))],  # body
        8: set_sorted([H("test:keeper-2"), H("test:keeper-1")]),  # keeper
        19: [],                                          # previous: none
        20: socket(H("test:cmip-k9")),                   # keepers' socket (K9)
    }

def y6():
    return {
        1: H("test:terms-1"),   # terms
        2: 1,                   # kind: counter_signature
        6: [],                  # previous: none
        12: 1,                  # role: position 1
    }

def with_power(base, sort):
    p = dict(base)
    p[7] = set_sorted([[sort, socket(H("test:cmip-k3"))]])
    return p

def z5():
    p = y6()
    p[4] = [2, H("test:root-a")]
    return p

def z6():
    p = y6()
    p[4] = [0, H("test:ben")]
    return p

def z7():
    p = z5()
    p[5] = H("test:terms-1")   # `under`: a bare hash (the form it had); retired
    return p

def z5b():
    # An assent (kind 0) by ben, filling the role at position 1.
    return {
        1: H("test:terms-1"),          # terms
        2: 0,                          # kind: assent
        4: [2, H("test:root-a")],      # for: the agreement, by its root
        6: [],                         # previous: none
        12: 1,                         # role: position 1
    }

def z6b():
    p = z5b()
    p[4] = [0, H("test:ben")]          # for: the retired signer form
    return p

def z7b():
    p = z5b()
    p[5] = H("test:terms-1")           # `under`, bare hash, key 5 (retired)
    return p

E27_NOTE = ("E27 note if the checker gives notes for a lone act: unchecked, "
            "naming 5.2.4 and H(test:terms-1), not held")
E28_NOTE = ("E28 note if the checker gives notes for a lone act: unchecked, "
            "naming §4.2 (powers) and H(test:spec-other), not held")
E25_NOTE = ("E25 note if the checker gives notes for a lone act: unchecked, "
            "naming 5.2.5 and H(test:words-1), not held")

EXAMPLES = [
    ("Y1", "Terms", y1(), "pass", None,
     "Signer: ana (the codemeister's answer 8). Keepers sorted "
     "by E18; the writer's order H(test:keeper-2), H(test:keeper-1) is "
     "already the sorted order. " + E25_NOTE + "."),
    ("Y6", "Statement", y6(), "rejected", "E20",
     "Key 12 (role) in a Statement of kind 1 (counter_signature): only in an "
     "assent (kind 0)."),
    ("Z1", "Terms", with_power(y1(), [H("test:spec-other"), 7]), "pass", None,
     E28_NOTE + "; " + E25_NOTE + "."),
    ("Z2", "Terms", with_power(y1(), [SPEC_DRAFT_26, 7]), "rejected", "E28",
     "The pair's spec is SPEC_DRAFT_26 itself (E28, first bullet)."),
    ("Z3", "Terms", with_power(y1(), [H("test:spec-other"), 7, 0]),
     "rejected", "E14", "A pair of three items (E14: exactly two)."),
    ("Z4", "Terms", with_power(y1(), H("test:cmip-k7")), "pass", None,
     "A K7 kind as a power's sort is a bare hash (E14). " + E25_NOTE + "."),
    ("Z5", "Statement", z5(), "rejected", "E20",
     "for = [2, root] is well formed (E11); key 12 in a counter signature "
     "is still rejected (E20), as in Y6."),
    ("Z6", "Statement", z6(), "rejected", "E20 and E11",
     "Two faults: for = [0, signer], the retired form (E11), and key 12 in "
     "a counter signature (E20). Which one a checker names is not fixed "
     "(section 9, 'Several faults')."),
    ("Z7", "Statement", z7(), "rejected", "E4 and E20",
     "Two faults: key 5 (under), retired (E4), and key 12 in a counter "
     "signature (E20). Which one a checker names is not fixed (section 9, "
     "'Several faults'). Key 5's value written as a bare hash; encoding 3 no "
     "longer gives its form, and any value is rejected under E4 alike."),
    ("Z5b", "Statement", z5b(), "pass", None,
     "An assent may carry `for`: section 5 gives '? 4 => who' to every "
     "Statement, E20 says '`for` (4) is written alone, or not at all', and "
     "no sentence keeps it from an assent. Whether position 1 names a role "
     "of those Terms is the K5 cMIP's (section 5, key 12). " + E27_NOTE + "."),
    ("Z6b", "Statement", z6b(), "rejected", "E11",
     "for = [0, signer], the retired form: 'rejected under E11'."),
    ("Z7b", "Statement", z7b(), "rejected", "E4",
     "Key 5 (under), retired: 'a Statement that carries key 5 is rejected "
     "(E4)'. Its value written as a bare hash, as the codemeister asked."),
]

def main():
    out = {
        "source": "docs/agreements-from-scratch/encoding-3.md at commit fa209841",
        "test_data": "H(x) = SHA-256 of the ASCII label x; test data only",
        "spec_draft_26_as_given_in_E2": SPEC_DRAFT_26.hex(),
        "examples": [],
    }
    for name, act, payload, verdict, rule, note in EXAMPLES:
        out["examples"].append({
            "example": name,
            "act": act,
            "type": 0 if act == "Terms" else 1,
            "diagnostic": diag(payload),
            "hex": enc(payload).hex(),
            "answer": verdict,
            "rule": rule,
            "note": note,
        })
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                        "payloads.json")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=2, ensure_ascii=False)
        f.write("\n")

if __name__ == "__main__":
    main()
