#!/usr/bin/env python3
"""A stranger's bytes for encoding 3 (second stranger).

Reads nothing but this file. Writes payloads.json beside it: for each
example Y1 to Y9 of the codemeister's batch, the payload of the act (the
CBOR map alone, before signing, without the act around it) in hex, and the
answer the stranger reads in encoding 3 for it.

Source text: docs/agreements-from-scratch/encoding-3.md at commit df056f6d
(branch claude/draft-26-outline-vbtvu7), with Identity draft 16, Part
three, "Encoding and conventions" for deterministic CBOR.

Every fingerprint H(x) below is the plain SHA-256 of the ASCII label x.
They are test data, labelled so; none names a real act, signer or cMIP.

Standard library only. Run it twice: the bytes are the same both times.
"""

import hashlib
import json
import os

# ---------------------------------------------------------------------------
# Deterministic CBOR (Identity draft 16, Part three, "Encoding and conventions",
# items 1 to 8: shortest integers, definite lengths, map keys ordered by the
# bytewise lexicographic order of their encodings, one data item).
# ---------------------------------------------------------------------------


class Null:
    """CBOR null (simple value 22): a socket's parameters when the cMIP takes none (E7)."""


NULL = Null()


def _head(major, n):
    if n < 24:
        return bytes([(major << 5) | n])
    if n < 0x100:
        return bytes([(major << 5) | 24, n])
    if n < 0x10000:
        return bytes([(major << 5) | 25]) + n.to_bytes(2, "big")
    if n < 0x100000000:
        return bytes([(major << 5) | 26]) + n.to_bytes(4, "big")
    return bytes([(major << 5) | 27]) + n.to_bytes(8, "big")


def encode(v):
    if isinstance(v, bool):
        raise TypeError("no booleans are written in these payloads")
    if isinstance(v, Null):
        return b"\xf6"
    if isinstance(v, int):
        if v < 0:
            raise TypeError("no negative integers are written in these payloads")
        return _head(0, v)
    if isinstance(v, bytes):
        return _head(2, len(v)) + v
    if isinstance(v, str):
        b = v.encode("utf-8")
        return _head(3, len(b)) + b
    if isinstance(v, (list, tuple)):
        return _head(4, len(v)) + b"".join(encode(x) for x in v)
    if isinstance(v, dict):
        items = [(encode(k), encode(val)) for k, val in v.items()]
        keys = [k for k, _ in items]
        if len(set(keys)) != len(keys):
            raise ValueError("duplicate map key")
        items.sort(key=lambda kv: kv[0])  # bytewise lexicographic, shorter prefix first
        return _head(5, len(items)) + b"".join(k + val for k, val in items)
    raise TypeError("cannot encode %r" % (v,))


def sorted_set(entries):
    """E18, 'Sets are sorted': entries in the bytewise lexicographic order of
    their deterministic encodings, each once. Refuses a repeat (the checker
    rejects it) unless told to keep it, so that Y8-a can be written."""
    encs = [encode(e) for e in entries]
    if len(set(encs)) != len(encs):
        raise ValueError("an entry twice in a set")
    return [e for _, e in sorted(zip(encs, entries), key=lambda p: p[0])]


def sorted_list_keeping_repeats(entries):
    """As sorted_set, but keeps a repeated entry: used only to write a payload
    the checker rejects (Y8-a), in the order E18 would ask of distinct entries."""
    return [e for _, e in sorted(((encode(e), e) for e in entries), key=lambda p: p[0])]


# ---------------------------------------------------------------------------
# Fingerprints: SHA-256 of the ASCII label. Test data.
# ---------------------------------------------------------------------------


def H(label):
    return hashlib.sha256(label.encode("ascii")).digest()


ANA = H("test:ana")
BEN = H("test:ben")
WORDS_1 = H("test:words-1")
CMIP_K1 = H("test:cmip-k1")
CMIP_K9 = H("test:cmip-k9")
KEEPER_1 = H("test:keeper-1")
KEEPER_2 = H("test:keeper-2")
ROOT_A = H("test:root-a")
ROOT_B = H("test:root-b")
UNIT_1 = H("test:unit-1")
TERMS_1 = H("test:terms-1")
OPERATOR_1 = H("test:operator-1")

LABELS = {
    "H(test:ana)": ANA,
    "H(test:ben)": BEN,
    "H(test:words-1)": WORDS_1,
    "H(test:cmip-k1)": CMIP_K1,
    "H(test:cmip-k9)": CMIP_K9,
    "H(test:keeper-1)": KEEPER_1,
    "H(test:keeper-2)": KEEPER_2,
    "H(test:root-a)": ROOT_A,
    "H(test:root-b)": ROOT_B,
    "H(test:unit-1)": UNIT_1,
    "H(test:terms-1)": TERMS_1,
    "H(test:operator-1)": OPERATOR_1,
}

# ---------------------------------------------------------------------------
# The building blocks, as encoding 3 writes them.
# ---------------------------------------------------------------------------


def socket(cmip, params=NULL):
    """E7: socket = [cmip, params]; a cMIP that takes none is given null."""
    return [cmip, params]


def party_signer(identity_hash):
    """E9: [0, signer] — a signer, by identity hash."""
    return [0, identity_hash]


def terms_y1():
    """Y1: a first Terms act."""
    return {
        2: [party_signer(ANA), party_signer(BEN)],          # parties, writer's order
        3: [0],                                             # authors: ana, position 0
        4: [WORDS_1, socket(CMIP_K1)],                      # body: [words, socket] (E8)
        8: sorted_set([KEEPER_2, KEEPER_1]),                # keeper: sorted set (E18)
        19: [],                                             # previous: none (E17)
        20: socket(CMIP_K9),                                # the keepers' socket (K9)
    }


def without(m, *keys):
    m = dict(m)
    for k in keys:
        del m[k]
    return m


def with_(m, **kv):
    m = dict(m)
    for k, v in kv.items():
        m[int(k[1:])] = v  # keys given as k2, k5, ... in calls below
    return m


def statement_y5(kind):
    """Y5: an assent by ben within Terms H(test:terms-1), filling the role at position 1."""
    return {
        1: TERMS_1,   # terms
        2: kind,      # kind: 0 assent (E15)
        6: [],        # previous: none (E17)
        12: 1,        # role: position 1 among the Terms' parties
    }


# ---------------------------------------------------------------------------
# Diagnostic form, for the README and payloads.json (names in place of bytes).
# ---------------------------------------------------------------------------


def diag(v):
    if isinstance(v, Null):
        return "null"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, bytes):
        for name, b in LABELS.items():
            if b == v:
                return name
        return "h'%s'" % v.hex()
    if isinstance(v, (list, tuple)):
        return "[" + ", ".join(diag(x) for x in v) + "]"
    if isinstance(v, dict):
        items = sorted(v.items(), key=lambda kv: encode(kv[0]))
        return "{" + ", ".join("%s: %s" % (diag(k), diag(val)) for k, val in items) + "}"
    raise TypeError(v)


# ---------------------------------------------------------------------------
# The examples.
# ---------------------------------------------------------------------------

Y1 = terms_y1()

EXAMPLES = [
    {
        "id": "Y1",
        "what": "A first Terms act: parties ana and ben (signers), author ana, "
                "body words-1 read by cmip-k1, keepers keeper-2 then keeper-1 (sorted), "
                "keepers' socket cmip-k9, no previous.",
        "act": "Terms (type 0)",
        "payload": Y1,
        "answer": "passing",
        "rule": None,
        "note": "The keeper list is a set: E18 sorts it by the bytes of the encodings, "
                "whatever order the writer gave. Both sockets carry null as parameters (E7).",
    },
    {
        "id": "Y2-a",
        "what": "Y1 without the keepers (key 8 removed), the keepers' socket (key 20) kept.",
        "act": "Terms (type 0)",
        "payload": without(Y1, 8),
        "answer": "rejected",
        "rule": "E19",
        "note": "Key 20 without key 8 is rejected under E19 (section 4, key 20; E19's fourth bullet).",
    },
    {
        "id": "Y2-b",
        "what": "Y1 without the keepers and without the keepers' socket (keys 8 and 20 removed).",
        "act": "Terms (type 0)",
        "payload": without(Y1, 8, 20),
        "answer": "passing",
        "rule": None,
        "note": "No keeper is written as the field left out (E18: absent means none).",
    },
    {
        "id": "Y3",
        "what": "Y1 without the keepers' socket, with a closing pointer naming root-b then root-a (sorted).",
        "act": "Terms (type 0)",
        "payload": with_(without(Y1, 20), k21=sorted_set([ROOT_B, ROOT_A])),
        "answer": "passing",
        "rule": None,
        "note": "closing_pointer (key 21) is a set, sorted by the bytes of the encodings (E18).",
    },
    {
        "id": "Y4",
        "what": "Y1 without the keepers' socket, with a price: unit unit-1, value 1500.",
        "act": "Terms (type 0)",
        "payload": with_(without(Y1, 20), k22=[UNIT_1, 1500]),
        "answer": "passing",
        "rule": None,
        "note": "amount (key 22) = [unit, value], Money draft 15's form as section 4 gives it.",
    },
    {
        "id": "Y5",
        "what": "An assent by ben within Terms terms-1, filling the role at position 1, no previous.",
        "act": "Statement (type 1)",
        "payload": statement_y5(0),
        "answer": "passing",
        "rule": None,
        "note": "Alone, it passes. Whether position 1 is a role is the K5 cMIP's (section 5, key 12). "
                "Checked beside held acts, E27 gives a note (5.2.4, unchecked) where terms-1 is not held.",
    },
    {
        "id": "Y6-a",
        "what": "Y5 as a counter signature (kind 1), the role field (key 12) kept.",
        "act": "Statement (type 1)",
        "payload": statement_y5(1),
        "answer": "rejected",
        "rule": "E20",
        "note": "Key 12 is written only in an assent; in any other kind the act is rejected under E20.",
    },
    {
        "id": "Y6-b",
        "what": "Y5 as a counter signature (kind 1), the role field dropped.",
        "act": "Statement (type 1)",
        "payload": without(statement_y5(1), 12),
        "answer": "passing",
        "rule": None,
        "note": "The one way a counter signature can be written under encoding 3.",
    },
    {
        "id": "Y7",
        "what": "Y3 with relies_on naming root-a, which closing_pointer also names.",
        "act": "Terms (type 0)",
        "payload": with_(with_(without(Y1, 20), k21=sorted_set([ROOT_B, ROOT_A])), k5=[ROOT_A]),
        "answer": "rejected",
        "rule": "E18",
        "note": "One root in both closing_pointer (key 21) and relies_on (key 5) is rejected under E18, "
                "'Closed and relied on'.",
    },
    {
        "id": "Y8-a",
        "what": "Y1 whose two keepers are two relays run by one operator, operator-1: "
                "the stand-in identifier (the operator's identity hash) written twice.",
        "act": "Terms (type 0)",
        "payload": with_(Y1, k8=sorted_list_keeping_repeats([OPERATOR_1, OPERATOR_1])),
        "answer": "rejected",
        "rule": "E18",
        "note": "E6's stand-in gives both relays the same 32 bytes; the same identifier twice is rejected under E18.",
    },
    {
        "id": "Y8-b",
        "what": "Y1 whose two keepers are two relays run by one operator, written the one way the bytes allow: "
                "the stand-in identifier once.",
        "act": "Terms (type 0)",
        "payload": with_(Y1, k8=[OPERATOR_1]),
        "answer": "passing",
        "rule": None,
        "note": "Passes, but names one keeper, not two: the bytes cannot say what Y8 asks.",
    },
    {
        "id": "Y9-a",
        "what": "Y1 with a receiver, ben, written as a bare identity hash in the retired key 10.",
        "act": "Terms (type 0)",
        "payload": with_(Y1, k10=BEN),
        "answer": "rejected",
        "rule": "E4",
        "note": "Terms key 10 (receiver) is retired, never given again under SPEC_DRAFT_26: any act carrying it is rejected (E4).",
    },
    {
        "id": "Y9-b",
        "what": "Y1 with a receiver, ben, written in the retired E12's form [0, position] (ben at position 1) in key 10.",
        "act": "Terms (type 0)",
        "payload": with_(Y1, k10=[0, 1]),
        "answer": "rejected",
        "rule": "E4",
        "note": "Same answer as Y9-a: the key is retired, whatever its value.",
    },
]


def main():
    out = {
        "source": "docs/agreements-from-scratch/encoding-3.md at commit df056f6d "
                  "(branch claude/draft-26-outline-vbtvu7); Identity draft 16, Part three, "
                  "'Encoding and conventions' for deterministic CBOR",
        "fingerprints": "each H(x) is the SHA-256 of the ASCII label x; test data",
        "labels": {name: b.hex() for name, b in LABELS.items()},
        "examples": [],
    }
    for ex in EXAMPLES:
        payload = ex["payload"]
        out["examples"].append({
            "id": ex["id"],
            "what": ex["what"],
            "act": ex["act"],
            "diagnostic": diag(payload),
            "hex": encode(payload).hex(),
            "answer": ex["answer"],
            "rule": ex["rule"],
            "note": ex["note"],
        })
    here = os.path.dirname(os.path.abspath(__file__))
    path = os.path.join(here, "payloads.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=2, sort_keys=False)
        f.write("\n")
    for ex in out["examples"]:
        print("%-5s %-9s %-4s %s" % (ex["id"], ex["answer"], ex["rule"] or "", ex["hex"]))


if __name__ == "__main__":
    main()
