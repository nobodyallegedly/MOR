"""An independent check of the vectors of Money's formats (core/vectors/money.json).

Written from docs/mir/next/money-encoding.md, not from the Rust code: its own
table of each type's fields, its own reading of the forms, of the three
declarations and of what is outside each format. It opens every act, checks
its id, its signature and its place in its signer's sequence, judges whether
it is a Money act, where the one fault lies, and what its fields read, and
must agree with the file. It shares with check.py only the act format's parts
written there from the MIRs (strict CBOR, the lock, the signatures).

No rule of Money's section 4 is judged here: "within its format" is not valid.

Run by check.py; or alone: python3 core/vectors/money_check.py
"""

import check as c  # the act format's parts: strict CBOR, lock, text, signatures
import sigs


class Outside(Exception):
    """Outside a format; `at` says where, as money.json does."""

    def __init__(self, at):
        self.at = at


class Form(Exception):
    """A value outside the form asked of it."""


def need(ok):
    if not ok:
        raise Form()


def is_list(v):
    return isinstance(v, list) and not isinstance(v, c.out_map)


# ---------------------------------------------------------------- the forms

def f_hash(v):
    need(c.is_hash(v))
    return v.hex()


def f_uint(v):
    need(isinstance(v, int) and not isinstance(v, bool) and v >= 0)
    return v


def f_bstr(v):
    need(isinstance(v, bytes))
    return v.hex()


def array_of(**items):
    """`[ a, b, ... ]`, exactly these items."""
    def read(v):
        need(is_list(v) and len(v) == len(items))
        return {name: form(x) for (name, form), x in zip(items.items(), v)}
    return read


def several(form):
    """`[+ x]`"""
    def read(v):
        need(is_list(v) and len(v) > 0)
        return [form(x) for x in v]
    return read


f_amount = array_of(unit=f_hash, value=f_uint)
f_rail = array_of(module=f_hash, address=f_bstr)
f_entry = array_of(unit=f_hash, module=f_hash, source=f_bstr)
f_named = array_of(cmip=f_hash, params=lambda v: c.encode_any(v).hex())

PAID = {
    0: array_of(pointer=f_hash, rail=f_uint),
    1: array_of(chain_act=f_hash, entry=f_uint),
    2: array_of(receipt=f_hash),
}


def f_paid(v):
    need(is_list(v) and len(v) > 0)
    case = f_uint(v[0])
    need(case in PAID)
    return PAID[case](v[1:])


# ---------------------------------------------------------------- the four types: field -> (name, form, required)

TYPES = {
    0: {0: ("payee", f_hash, True), 1: ("version", f_uint, True), 2: ("previous", f_hash, False),
        3: ("rails", several(f_rail), True), 4: ("text", f_hash, True)},
    2: {0: ("rail", f_hash, True), 1: ("proof", f_bstr, True), 4: ("amount", f_amount, True),
        10: ("paid", f_paid, True), 11: ("answers", f_hash, False), 12: ("text", f_hash, False),
        13: ("refund route", f_rail, False)},
    6: {0: ("payee", f_hash, True), 1: ("amount", f_amount, True), 2: ("to", f_hash, False),
        3: ("serves", f_hash, False), 4: ("text", f_hash, False)},
    7: {0: ("closes", f_hash, True), 1: ("settled by", f_hash, False)},
}


def read_payload(type_, payload):
    """The payload's fields by name, or Outside."""
    if type_ not in TYPES:
        raise Outside("type")
    fields = TYPES[type_]
    for k in payload.keys():
        if not isinstance(k, int) or isinstance(k, bool) or k < 0:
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
            # A map's `get` answers None for null too: null is of no form.
            out[name] = form(payload.get(k))
        except Form:
            raise Outside(k)
    if type_ == 0:
        if out["version"] == 0:
            raise Outside(1)
        if (out["version"] == 1) == ("previous" in out):
            raise Outside(2)
    if type_ == 2 and "answers" not in out and "text" not in out:
        raise Outside(12)
    if type_ == 6 and "serves" not in out and "text" not in out:
        raise Outside(4)
    return out


# ---------------------------------------------------------------- the three declarations

KINDS = {0: ("entries", several(f_entry)), 2: ("routing", f_named), 3: ("custody", f_named)}


def read_declared(kind, value):
    if kind not in KINDS:
        raise Outside("kind")
    if value is None:
        return "removes the kind"
    name, form = KINDS[kind]
    try:
        return {name: form(value)}
    except Form:
        raise Outside("value")


def agree(case, read):
    try:
        got = {"verdict": "within its format", "reads": read()}
    except Outside as e:
        got = {"verdict": "not a Money act", "at": e.at}
    want = {k: case[k] for k in ("verdict", "reads", "at") if k in case}
    assert got == want, (case["name"], got, want)


def main():
    f = c.load("money.json")
    money, identity = c.H(f["money"]), c.H(f["identity"])
    n = 0

    # The signer: a genesis signed by the key it declares.
    o, g, sg = c.open_whole(c.H(f["acts"]["signer_genesis"]))
    assert c.genesis_key(g) == sg[:2] and c.sig_ok(o, sg)
    signer, key = c.act_id(o), sg[:2]

    line = []
    for case in f["acts"]["cases"]:
        o, inside, sg = c.open_whole(c.H(case["act"]))
        i = c.act_id(o)
        assert i.hex() == case["id"], case["name"]
        assert o.get(0) == signer and o.get(1) == signer and sg[:2] == key and c.sig_ok(o, sg), case["name"]
        if inside is None:
            # It does not open to an inside: refused by the encoding.
            assert c.open_act(o, c.decode(c.H(case["act"]))[1]) == "cbor", case["name"]
            assert case["verdict"] == "not an act" and "at" not in case and "reads" not in case, case["name"]
            n += 1
            continue
        assert inside.get(0) == money and inside.get(1) == case["type"], case["name"]
        assert inside.get(2) == line[-1:] and inside.get(5) == len(line) + 1 and inside.get(6) == c.mmr_root(line), case["name"]
        agree(case, lambda: read_payload(inside.get(1), inside.get(4)))
        line.append(i)
        n += 1

    for case in f["declarations"]:
        o, inside, sg = c.open_whole(c.H(case["act"]))
        assert c.act_id(o).hex() == case["id"], case["name"]
        assert inside.get(0) == identity and inside.get(1) == 0 and c.genesis_key(inside) == sg[:2] and c.sig_ok(o, sg), case["name"]
        [[spec, kind, value]] = inside.get(4).get(4)
        assert spec == money and kind == case["kind"], case["name"]
        agree(case, lambda: read_declared(kind, value))
        n += 1

    forms = {"amount": f_amount, "rail": f_rail, "vault-entry": f_entry, "paid": f_paid}
    for case in f["forms"]:
        v = c.decode(c.H(case["bytes"]))
        try:
            got = ("within the form", forms[case["form"]](v))
        except Form:
            got = ("outside the form", None)
        assert got == (case["verdict"], case.get("reads")), (case["form"], case["name"], got)
        n += 1
    return n


if __name__ == "__main__":
    print(f"all {main()} Money vectors agree")
