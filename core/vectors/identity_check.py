"""An independent check of the vectors of Identity (core/vectors/identity.json).

Written from the text (docs/mir/next/MIR.md: Identity, sections 3 and 4; the
frame, sections 3 to 5), not from the Rust code: its own table of each type's
fields, its own reading of the forms, and its own reading of what an act's own
bytes are answered, by its signature and by Identity's rules. It opens every
act, checks its id, its signature and who made it, judges it, and must agree
with the file. It shares with check.py only the act format's parts written
there from the MIRs (strict CBOR, the lock, the signatures).

"Within its format" is not valid, and an empty list of answers is not valid
either: every rule of Identity's that reads another act is asked by nothing
here.

Run by check.py; or alone: python3 core/vectors/identity_check.py
"""

import check as c  # the act format's parts: strict CBOR, lock, text, signatures


class Outside(Exception):
    """Outside a type's format; `at` says where, as identity.json does."""

    def __init__(self, at):
        self.at = at


class Form(Exception):
    """A value outside the form asked of it."""


def need(ok):
    if not ok:
        raise Form()


def is_list(v):
    return isinstance(v, list) and not isinstance(v, c.out_map)


def is_uint(v):
    return isinstance(v, int) and not isinstance(v, bool) and v >= 0


# ---------------------------------------------------------------- the forms (section 3, Identity's conventions)

def f_hash(v):
    need(c.is_hash(v))
    return v.hex()


def f_uint(v):
    need(is_uint(v))
    return v


def f_bstr(v):
    need(isinstance(v, bytes))
    return v.hex()


def f_tstr(v):
    need(isinstance(v, str))
    return v


def f_true(v):
    need(v is True)
    return True


def f_any(v):
    return c.encode_any(v).hex()


def f_scheme(v):
    """`1 / 2 / 3 / hash`, "kept as the bytes have it". No case has another number."""
    if is_uint(v):
        assert v in (1, 2, 3)
        return v
    return f_hash(v)


def or_null(form):
    return lambda v: None if v is None else form(v)


def array_of(**items):
    """`[ a, b, ... ]`, exactly these items."""
    def read(v):
        need(is_list(v) and len(v) == len(items))
        return {name: form(x) for (name, form), x in zip(items.items(), v)}
    return read


def many(form, least=1):
    """`[+ x]`, or `[* x]` where `least` is 0."""
    def read(v):
        need(is_list(v) and len(v) >= least)
        return [form(x) for x in v]
    return read


f_signing_key = array_of(scheme=f_scheme, key=f_bstr)
f_chain_key = array_of(scheme=f_scheme, commit=f_hash)
f_home = array_of(operator=or_null(f_hash), hint=f_tstr)
f_audit = array_of(threshold=f_uint, auditors=many(f_hash))
f_declaration = array_of(spec=f_hash, kind=f_uint, value=or_null(f_any))
f_other_side = array_of(protocol=f_tstr, identifier=f_bstr)
f_kept_tip = array_of(act=f_hash, position=f_uint, summary=f_hash)


def f_home_rule(v):
    need(is_list(v) and len(v) == 2 and is_uint(v[0]) and v[0] in (0, 1))
    return {("index", "threshold")[v[0]]: f_uint(v[1])}


def f_route(v):
    need(is_list(v) and len(v) in (2, 3))
    out = {"scope": or_null(f_hash)(v[0]), "hints": many(f_tstr)(v[1])}
    if len(v) == 3:
        # Kind 0 "is written as absent, never as 0", and "a value written where the format says the
        # field is absent puts the bytes outside the format" (the frame, section 3, Absent fields).
        need(is_uint(v[2]) and v[2] == 1)
        out["kind"] = 1
    return out


def f_declarations(v):
    """"Within one chain act, each pair of specification and kind appears once"."""
    out = many(f_declaration)(v)
    need(len({(d["spec"], d["kind"]) for d in out}) == len(out))
    return out


FORMS = {"signing-key": f_signing_key, "chain-key-commit": f_chain_key, "home": f_home, "home-rule": f_home_rule,
         "audit": f_audit, "declaration": f_declaration, "other-side": f_other_side, "kept-tip": f_kept_tip, "route": f_route}


# ---------------------------------------------------------------- the types (section 3): field -> (name, form, required)

TYPES = {
    0: {0: ("signing key", f_signing_key, True), 1: ("chain key", f_chain_key, True), 2: ("homes", many(f_home), True),
        3: ("home rule", f_home_rule, False), 4: ("declarations", f_declarations, False), 5: ("audit", f_audit, False)},
    1: {0: ("prev", f_hash, True), 1: ("position", f_uint, True), 2: ("signing key", f_signing_key, True),
        3: ("chain key", f_chain_key, True), 4: ("kept", many(f_kept_tip, 0), True), 5: ("disowned", many(f_hash), False),
        6: ("homes", many(f_home), False), 7: ("home rule", or_null(f_home_rule), False), 8: ("declarations", f_declarations, False),
        10: ("audit", or_null(f_audit), False), 11: ("homeless", f_true, False), 12: ("closure", f_true, False)},
    2: {0: ("identity", f_hash, True), 1: ("act", f_hash, True), 2: ("position", f_uint, True), 3: ("log position", f_uint, True)},
    3: {0: ("version", f_uint, True), 1: ("previous", f_hash, False), 2: ("routes", many(f_route, 0), True)},
    4: {0: ("name", f_tstr, True), 1: ("naming", f_hash, True)},
    5: {},
    6: {0: ("other side", f_other_side, True), 1: ("proof", f_bstr, False)},
    7: {},
    8: {},
    9: {0: ("size", f_uint, True), 1: ("root", f_hash, True), 2: ("prev", f_hash, False)},
    10: {},
    12: {0: ("identity", f_hash, True)},
    13: {0: ("operator", f_hash, True), 1: ("last summary", f_hash, False)},
    14: {0: ("abandoned", many(f_hash), False)},
}
GENESIS, ROTATION = 0, 1
LINKS = (6, 7, 8)


def read_act(inside):
    """An act's fields by name, or Outside: a closed map (the frame, section 3, Closed formats) and, of an
    objection, an absence statement and an escape endorsement, "exactly one entry" in `objects`."""
    type_, payload = inside.get(1), inside.get(4)
    if type_ not in TYPES:
        raise Outside("type")
    fields = TYPES[type_]
    for k in payload.keys():
        if not is_uint(k):
            raise Outside("key")
        if k not in fields:
            raise Outside(k)
    out = {}
    for k, (name, form, required) in fields.items():
        if k not in payload.keys():
            if required:
                raise Outside(k)
            continue
        try:
            out[name] = form(payload.get(k))
        except Form:
            raise Outside(k)
    if type_ in (12, 13, 14) and len(inside.get(3) or []) != 1:
        raise Outside("objects")
    return out


# ---------------------------------------------------------------- what an act's own bytes are answered (sections 3 and 4)

# "The founding schemes and the lengths each sets": the key's and the signature's.
LENGTHS = {1: (32, 64), 2: (32, 7856)}


def key_fits(key):
    """"A key … of a founding scheme whose length is not the table's makes the act invalid." """
    return key["scheme"] not in LENGTHS or len(key["key"]) // 2 == LENGTHS[key["scheme"]][0]


def rule_fits(rule, homes, identity):
    """Rule 2: `null` and the identity itself are one operator, and every other counts once."""
    operators = {None if h["operator"] == identity else h["operator"] for h in homes}
    if len(operators) < 2:
        return False
    if "index" in rule:
        return rule["index"] < len(homes)
    return len(operators) / 2 < rule["threshold"] <= len(operators)


def audit_fits(audit):
    """Rule 37: "the threshold is 1 or more and at most the number of distinct auditors"."""
    return 1 <= audit["threshold"] <= len(set(audit["auditors"]))


def end_of(fields, identity):
    """The bytes of the value declared at the end's kind, or None."""
    found = [d["value"] for d in fields.get("declarations", []) if d["spec"] == identity.hex() and d["kind"] == 0]
    # No case has an end whose value is null.
    assert None not in found
    return c.decode(bytes.fromhex(found[0])) if found else None


def of_signature(o, sg):
    """The frame, section 3; Identity, section 3 and rule 5."""
    scheme, key, signature = sg
    if scheme == 3 or c.is_hash(scheme):
        return ["the frame, §3"]
    if (len(key), len(signature)) != LENGTHS[scheme]:
        return ["§3"]
    return [] if c.sig_ok(o, sg) else ["rule 5"]


def of_genesis(o, inside, sg, fields, identity):
    out = []
    declared = fields["signing key"]
    scheme = sg[0].hex() if isinstance(sg[0], bytes) else sg[0]
    if (any(o.get(k) is not None for k in (0, 1)) or any(k in inside.keys() for k in (2, 3))
            or (declared["scheme"], declared["key"]) != (scheme, sg[1].hex()) or declared["scheme"] != 1
            or fields["chain key"]["scheme"] != 2
            or ("home rule" in fields and not rule_fits(fields["home rule"], fields["homes"], None))):
        out.append("rule 1")
    if end_of(fields, identity) is not None:
        out.append("rule 14, The end")
    return out


def of_rotation(o, inside, sg, fields, identity):
    out = []
    rule, homes = fields.get("home rule"), fields.get("homes")
    if (o.get(0) is None or o.get(1) is not None or 2 in inside.keys() or fields["position"] < 1 or sg[0] != 2
            or fields["signing key"]["scheme"] != 1 or fields["chain key"]["scheme"] != 2
            or (rule and homes and not rule_fits(rule, homes, o.get(0).hex())) or ("homeless" in fields and not homes)):
        out.append("rule 8")
    # Rule 6: an act "signed with a signing key", which is one of scheme 1, "claiming type 0 or 1".
    if sg[0] == 1:
        out.append("rule 6")
    value = end_of(fields, identity)
    if value is not None and value is not True:
        try:
            f_other_side(value)
        except Form:
            out.append("type 1")
    return out


def of_everyday(o, inside, type_, fields):
    out = []
    if o.get(0) is None or o.get(1) is None or 2 not in inside.keys():
        out.append("§3")
    if type_ == 3:
        # "Version 0, version 1 with field 1 written, or a later version without it, is invalid."
        version, replaces = fields["version"], "previous" in fields
        if version == 0 or (version == 1) == replaces:
            out.append("type 3")
    return out


def answers(o, inside, sg, identity):
    """The rules that answer invalid, one for each that does."""
    out = of_signature(o, sg)
    type_ = inside.get(1)
    ours = inside.get(0) == identity
    # Rule 7: "An act signed with a chain key MUST be a rotation; any other act so signed is invalid."
    if sg[0] == 2 and not (ours and type_ == ROTATION):
        out.append("rule 7")
    if not ours:
        return out
    fields = read_act(inside)
    if type_ == GENESIS:
        out += of_genesis(o, inside, sg, fields, identity)
    elif type_ == ROTATION:
        out += of_rotation(o, inside, sg, fields, identity)
    else:
        out += of_everyday(o, inside, type_, fields)
    if "signing key" in fields and not key_fits(fields["signing key"]):
        out.append("§3")
    if fields.get("audit") and not audit_fits(fields["audit"]):
        out.append("rule 37")
    # Rule 56: "A verifier that opens a private Identity act of any other type answers invalid."
    if o.get(5) is None and type_ not in LINKS:
        out.append("rule 56")
    return out


def end(inside, identity):
    """What the end a rotation declares says, or the answer it is given (rule 14, The end); None where there is none."""
    if inside.get(0) != identity or inside.get(1) != ROTATION:
        return None
    value = end_of(read_act(inside), identity)
    if value is True:
        return "no pointer"
    try:
        to = f_other_side(value)
    except Form:
        return None
    return {"word": "not valid", "rule": "rule 14, The end"} if to["protocol"] == "mor" else to


# ---------------------------------------------------------------- the file

def agree(case, inside):
    try:
        got = {"verdict": "within its format", "reads": read_act(inside)}
    except Outside as e:
        got = {"verdict": "not an Identity act", "at": e.at}
    want = {k: case[k] for k in ("verdict", "reads", "at") if k in case}
    assert got == want, (case["name"], got, want)


def main():
    f = c.load("identity.json")
    identity, text = c.H(f["identity"]), c.H(f["text"])
    n = 0

    # The owner: the keys its genesis binds and commits.
    o, inside, sg = c.open_whole(c.H(f["genesis"]))
    owner, signing = c.act_id(o), sg[:2]
    commit = inside.get(4).get(1)
    assert inside.get(0) == identity and inside.get(1) == GENESIS
    read_act(inside)
    assert answers(o, inside, sg, identity) == []

    def committed(sg):
        return commit == [2, c.tagged_hash("MOR/safety", bytes([sg[0]]) + sg[1])]

    for case in f["acts"]:
        whole = c.H(case["act"])
        o, inside, sg = c.open_whole(whole)
        assert c.act_id(o).hex() == case["id"] and c.sig_ok(o, sg), case["name"]
        assert committed(sg) if case["type"] == ROTATION else sg[:2] == signing, case["name"]
        everyday = case["type"] not in (GENESIS, ROTATION)
        assert o.get(0) == (None if case["type"] == GENESIS else owner), case["name"]
        assert o.get(1) == (owner if everyday else None) and o.get(5) is not None, case["name"]
        if inside is None:
            # A key twice, refused by the encoding; or the inside's field 7, outside the shape.
            assert c.open_act(o, c.decode(whole)[1]) in ("cbor", "shape"), case["name"]
            assert case["verdict"] == "not an act" and "at" not in case and "reads" not in case, case["name"]
        else:
            assert inside.get(0) == identity and inside.get(1) == case["type"], case["name"]
            first = (inside.get(2), inside.get(5), inside.get(6))
            assert first == (([], 1, bytes(32)) if everyday else (None, None, None)), case["name"]
            agree(case, inside)
        n += 1

    for case in f["forms"]:
        v = c.decode(c.H(case["bytes"]))
        try:
            got = ("within the form", FORMS[case["form"]](v))
        except Form:
            got = ("outside the form", None)
        assert got == (case["verdict"], case.get("reads")), (case["form"], case["name"], got)
        n += 1

    for case in f["rules"]:
        o, inside, sg = c.open_whole(c.H(case["act"]), c.H(case["key"]) if "key" in case else None)
        assert c.act_id(o).hex() == case["id"] and (o.get(5) is None) == ("key" in case), case["name"]
        assert inside.get(0) in (identity, text) and inside.get(1) == case["type"], case["name"]
        got = [("invalid", rule) for rule in answers(o, inside, sg, identity)]
        want = [(a["word"], a["rule"]) for a in case["answers"]]
        assert sorted(got) == sorted(want), (case["name"], got, want)
        assert end(inside, identity) == case.get("end"), case["name"]
        # What is not said to be against an act is as it should be: the chain key is the one committed.
        if inside.get(0) == identity and inside.get(1) == ROTATION and not got:
            assert committed(sg), case["name"]
        n += 1
    return n


if __name__ == "__main__":
    print(f"all {main()} Identity vectors agree")
