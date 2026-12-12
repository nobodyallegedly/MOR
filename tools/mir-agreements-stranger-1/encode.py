#!/usr/bin/env python3
"""Stranger's encoder for four Agreements examples (Z5 to Z8), written from
docs/mir/MIR.md at commit e330f50e alone. Standard library only.

Writes payloads.json beside this file: for each example, the payload's hex,
the inside's hex (Envelopes, section 3, `inside`, before it is locked), and
the answer read from Agreements' part.

H(x) is the plain SHA-256 of the ASCII label x: test data, not a real act,
identity, cMIP or agreement.
"""
import hashlib
import json
import os
import struct


# ---------------------------------------------------------------- CBOR ---
# Deterministic CBOR, RFC 8949 section 4.2.1, as Identity, section 3, gives it:
# shortest heads, definite lengths, map keys sorted bytewise by their encoding.

class Null:
    """The CBOR simple value null (0xf6)."""


NULL = Null()


def _head(major, n):
    if n < 24:
        return bytes([(major << 5) | n])
    if n < 0x100:
        return bytes([(major << 5) | 24, n])
    if n < 0x10000:
        return bytes([(major << 5) | 25]) + struct.pack(">H", n)
    if n < 0x100000000:
        return bytes([(major << 5) | 26]) + struct.pack(">I", n)
    return bytes([(major << 5) | 27]) + struct.pack(">Q", n)


def enc(v):
    if v is NULL:
        return b"\xf6"
    if v is True:
        return b"\xf5"
    if v is False:
        return b"\xf4"
    if isinstance(v, int):
        if v < 0:
            raise ValueError("no negative integers in these examples")
        return _head(0, v)
    if isinstance(v, bytes):
        return _head(2, len(v)) + v
    if isinstance(v, str):
        b = v.encode("utf-8")
        return _head(3, len(b)) + b
    if isinstance(v, list):
        return _head(4, len(v)) + b"".join(enc(x) for x in v)
    if isinstance(v, dict):
        items = sorted(((enc(k), enc(x)) for k, x in v.items()), key=lambda kv: kv[0])
        keys = [k for k, _ in items]
        if len(set(keys)) != len(keys):
            raise ValueError("duplicate map key")
        return _head(5, len(v)) + b"".join(k + x for k, x in items)
    raise TypeError(type(v))


def diag(v):
    """CBOR diagnostic notation (RFC 8949, section 8), keys in encoded order."""
    if v is NULL:
        return "null"
    if v is True:
        return "true"
    if v is False:
        return "false"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, bytes):
        name = LABELS.get(v)
        return "h'%s'" % v.hex() + ("  / %s /" % name if name else "")
    if isinstance(v, str):
        return json.dumps(v)
    if isinstance(v, list):
        return "[" + ", ".join(diag(x) for x in v) + "]"
    if isinstance(v, dict):
        ks = sorted(v, key=enc)
        return "{" + ", ".join("%s: %s" % (diag(k), diag(v[k])) for k in ks) + "}"
    raise TypeError(type(v))


# ----------------------------------------------------------- test data ---

LABELS = {}


def H(label):
    d = hashlib.sha256(label.encode("ascii")).digest()
    LABELS[d] = "H(%s)" % label
    return d


# Values the codemeister gives (not readings of the text).
AGREEMENTS = bytes.fromhex(
    "7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a")
LABELS[AGREEMENTS] = "AGREEMENTS stand-in"
TYPE_TERMS = 0       # Agreements, section 3: "Terms are type 0"
TYPE_STATEMENT = 1   # "a Statement type 1"
POSITION = 1
SUMMARY = bytes(32)  # S(0), 32 zero bytes
LABELS[SUMMARY] = "32 zero bytes"
SALT = hashlib.sha256(b"test:salt-1").digest()[:16]
LABELS[SALT] = "first 16 bytes of H(test:salt-1)"

ROOT_A = H("test:root-a")
TERMS_1 = H("test:terms-1")
ANA = H("test:ana")
BEN = H("test:ben")
WORDS_1 = H("test:words-1")
CMIP_K1 = H("test:cmip-k1")


def inside(type_, payload, for_=None):
    """Envelopes, section 3, `inside`: keys 0 spec, 1 type, 2 prev, 4 payload,
    5 position, 6 running summary, 10 salt, 11 for. No objects (3), refs (8)
    or hint (9)."""
    m = {0: AGREEMENTS, 1: type_, 2: [], 4: payload, 5: POSITION, 6: SUMMARY, 10: SALT}
    if for_ is not None:
        m[11] = for_
    return m


# ------------------------------------------------------------ examples ---

def z5_payload():
    # Statement: 1 terms, 2 kind (0 assent), 6 previous ([] none), 12 role.
    return {1: TERMS_1, 2: 0, 6: [], 12: 1}


def z8_payload(params):
    return {
        2: [[0, ANA], [0, BEN]],          # parties, writer's order
        3: [0],                           # authors: position of ana
        4: [WORDS_1, [CMIP_K1, params]],  # body: [words, socket]
        19: [],                           # previous: none
    }


ANSWER_Z5 = (
    "An Agreements act (its form is in Statement's format). No invalid case "
    "is fixed by its own bytes: case 6 needs an act named in `previous`, and "
    "it names none; case 9 (5.2.4) and every other answer need the Terms "
    "H(test:terms-1), which is not held: unchecked (5.2.4, route to a text "
    "through an act not held). Whether it counts, and for whom, needs the "
    "Terms of root H(test:root-a), not held: unchecked (5.1.2, 5.6.1(b)). "
    "Because it carries `for`, it is never counted in ben's own name "
    "(5.6.3); the filling of the role at position 1 would be the agreement "
    "root-a's, signed by each of its signers (5.1.2, 5.10.2), not ben's.")

ANSWER_NOT_ACT_RETIRED_4 = (
    "Not an Agreements act (case 1): payload key 4 is retired in a "
    "Statement (\"retired, never given again ...: 0, 4, 5, 7\"; E4, E20). "
    "It never reaches section 4.")

ANSWER_NOT_ACT_RETIRED_5 = (
    "Not an Agreements act (case 1): payload key 5 is retired in a "
    "Statement (E4, E20). It never reaches section 4.")

ANSWER_Z8 = (
    "An Agreements act (its form is in Terms' format). No invalid case is "
    "fixed by its own bytes: the body's words and its cMIP are named by "
    "fingerprint (32 bytes; 5.2.1, case 2), authors [0] names ana, a signer, "
    "who is also the signer (5.3.1, case 5). Whether it is invalid under "
    "5.2.2 is unchecked: the act `body` names is not held (5.2.5). Whether "
    "it is invalid under 5.8.4 (case 7) is unchecked: the cMIP "
    "H(test:cmip-k1) is not held. It carries `for` and no `completion`: "
    "5.4.1's default does not reach Terms carrying `for`, and no cMIP is "
    "named to answer, so whether they are complete, and whether they are "
    "root-a's (5.1.1), has no rule that answers it (a gap, README).")

EXAMPLES = [
    ("Z5", "assent by ben within H(test:terms-1), role 1, previous none, "
           "`for` = H(test:root-a) at inside key 11",
     z5_payload(), TYPE_STATEMENT, ROOT_A, ANSWER_Z5),
    ("Z6", "Z5 with payload key 4 = [0, H(test:ben)] as the codemeister "
           "wrote it, no `for` in the inside",
     {**z5_payload(), 4: [0, BEN]}, TYPE_STATEMENT, None,
     ANSWER_NOT_ACT_RETIRED_4),
    ("Z6b", "second reading of Z6: payload key 4 in the form the text gives "
            "for the retired field, [2, root], here [2, H(test:root-a)]; "
            "no `for` in the inside",
     {**z5_payload(), 4: [2, ROOT_A]}, TYPE_STATEMENT, None,
     ANSWER_NOT_ACT_RETIRED_4),
    ("Z7", "Z5 with payload key 5 = H(test:terms-1)",
     {**z5_payload(), 5: TERMS_1}, TYPE_STATEMENT, ROOT_A,
     ANSWER_NOT_ACT_RETIRED_5),
    ("Z8a", "first Terms by ana, `for` = H(test:root-a); body socket "
            "params written as null",
     z8_payload(NULL), TYPE_TERMS, ROOT_A, ANSWER_Z8),
    ("Z8b", "as Z8a, params written as the empty array",
     z8_payload([]), TYPE_TERMS, ROOT_A, ANSWER_Z8),
    ("Z8c", "as Z8a, params written as the empty map",
     z8_payload({}), TYPE_TERMS, ROOT_A, ANSWER_Z8),
]


def main():
    out = {
        "source": "docs/mir/MIR.md at e330f50efb3bd0059ff7b20437950ef66e8c4ce5",
        "note": "H(x) = SHA-256 of the ASCII label x: test data",
        "examples": [],
    }
    for name, what, payload, type_, for_, answer in EXAMPLES:
        ins = inside(type_, payload, for_)
        out["examples"].append({
            "name": name,
            "what": what,
            "payload_hex": enc(payload).hex(),
            "inside_hex": enc(ins).hex(),
            "payload_diag": diag(payload),
            "inside_diag": diag(ins),
            "answer": answer,
        })
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "payloads.json")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=2, ensure_ascii=False)
        f.write("\n")


if __name__ == "__main__":
    main()
