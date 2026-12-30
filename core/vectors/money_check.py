"""An independent check of the vectors of Money (core/vectors/money.json).

Written from the text (docs/mir/next/MIR.md: Money, sections 3 and 4; the
frame, sections 3 to 5; Text, rule 14), not from the Rust code: its own table
of each type's fields, its own reading of the forms and of the three
declarations, and its own reading of the rules that an act's own bytes, its
outside and the Text act its route names decide. It opens every act, checks
its id, its signature and its place in its signer's sequence, judges it, and
must agree with the file. It shares with check.py only the act format's parts
written there from the MIRs (strict CBOR, the lock, the signatures).

"Within its format" is not valid, and an empty list of answers is not valid
either: every rule of Money's that reads another act, or a rail Module's
answer, is asked by nothing here.

Run by check.py; or alone: python3 core/vectors/money_check.py
"""

import check as c  # the act format's parts: strict CBOR, lock, text, signatures


class Outside(Exception):
    """Outside a type's format; `at` says where, as money.json does."""

    def __init__(self, at):
        self.at = at


class Form(Exception):
    """A value outside the form asked of it."""


def need(ok):
    if not ok:
        raise Form()


def is_list(v):
    return isinstance(v, list) and not isinstance(v, c.out_map)


# ---------------------------------------------------------------- the forms (section 3, The forms of this part's fields)

def f_hash(v):
    need(c.is_hash(v))
    return v.hex()


def f_uint(v):
    need(isinstance(v, int) and not isinstance(v, bool) and v >= 0)
    return v


def f_bstr(v):
    need(isinstance(v, bytes))
    return v.hex()


def f_tstr(v):
    need(isinstance(v, str))
    return v


def array_of(**items):
    """`[ a, b, ... ]`, exactly these items."""
    def read(v):
        need(is_list(v) and len(v) == len(items))
        return {name: form(x) for (name, form), x in zip(items.items(), v)}
    return read


def entries_of(form):
    """`[+ x]`, of a pointer's rails or a vault's entries: "a list ... with an entry twice is outside the format"."""
    def read(v):
        need(is_list(v) and len(v) > 0)
        out = [form(x) for x in v]
        need(not any(x in out[:i] for i, x in enumerate(out)))
        return out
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


# ---------------------------------------------------------------- the four types (section 3): field -> (name, form, required)

TYPES = {
    0: {0: ("payee", f_hash, True), 1: ("version", f_uint, True), 2: ("previous", f_hash, False),
        3: ("rails", entries_of(f_rail), True), 4: ("text", f_hash, True)},
    2: {0: ("rail module", f_hash, True), 1: ("proof", f_bstr, True), 4: ("amount", f_amount, True),
        10: ("paid", f_paid, True), 11: ("answers", f_hash, False), 12: ("text", f_hash, False),
        13: ("refund route", f_rail, False)},
    6: {0: ("payee", f_hash, True), 1: ("amount", f_amount, True), 2: ("payer", f_hash, False),
        3: ("serves", f_hash, False), 4: ("text", f_hash, False)},
    7: {0: ("closes", f_hash, True), 1: ("settled by", f_hash, False)},
}


def read_fields(fields, payload):
    """A closed map's fields by name, or Outside (the frame, section 3, Closed formats)."""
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
    return out


def read_payload(type_, payload):
    if type_ not in TYPES:
        raise Outside("type")
    return read_fields(TYPES[type_], payload)


# ---------------------------------------------------------------- the three declarations (section 3, Outside a declaration's form)

KINDS = {0: ("entries", entries_of(f_entry)), 2: ("routing", f_named), 3: ("custody", f_named)}


def read_declared(kind, value):
    """What a declaration says, or Form where it is read as none: "a kind this
    part does not define ... whatever its value, `null` included"."""
    need(kind in KINDS)
    if value is None:
        return "removes the kind"
    name, form = KINDS[kind]
    return {name: form(value)}


# ---------------------------------------------------------------- the rules the act's own bytes decide (section 4)

FRAME_4 = "the frame, §4"
TEXT_ACT = {0: ("text", f_tstr, True), 1: ("format", f_hash, False)}


def is_text_act(x, text):
    """An act of Text, type 0, whose payload carries a text (the frame, section 4), and no field but the two (Text, rule 14)."""
    if x.get(0) != text or x.get(1) != 0:
        return False
    try:
        read_fields(TEXT_ACT, x.get(4))
        return True
    except Outside:
        return False


def answers(outside, inside, held, text):
    """Every answer of these rules on an act within its format: the word, the
    rule, and the act named, or None. `held` is what is held beside it, by
    id: an inside, or None for an act held and not opened."""
    type_ = inside.get(1)
    fields = read_payload(type_, inside.get(4))
    signer = outside.get(0).hex()
    for_ = inside.get(11).hex() if inside.get(11) is not None else None
    out = []

    if type_ == 0:
        # "A public act, and a private one is invalid": a public act carries its content key.
        if outside.get(5) is None:
            out.append(("invalid", "type 0", None))
        # "Version 0, version 1 with `previous` written, or a later version without it, is invalid."
        version, replaces = fields["version"], "previous" in fields
        if version == 0 or (version == 1 and replaces) or (version > 1 and not replaces):
            out.append(("invalid", "type 0", None))

    if type_ in (0, 6):
        payee = fields["payee"]
        # Rule 1: "a payee pointer whose signer is neither is invalid". Rule 7: "an invoice whose
        # signer is neither the payee nor acting for a payee agreement is invalid".
        if payee not in (signer, for_):
            out.append(("invalid", "rule 1" if type_ == 0 else "rule 7", None))
        if for_ is not None:
            # Rule 4: "one that carries `for` and whose `payee` is not the root `for` names is
            # invalid"; of one so made this part "answers shown for the rest, naming the agreement".
            if payee != for_:
                out.append(("invalid", "rule 4", None))
            else:
                out.append(("shown", "rule 4" if type_ == 0 else "rules 4 and 7", for_))

    # The route to a text: "by `text` where it carries one, and otherwise through" the act another field names.
    by = next((f for f in {0: ["text"], 2: ["text", "answers"], 6: ["text", "serves"]}[type_] if f in fields), None)
    if by is None:
        out.append(("not valid", FRAME_4, None))
        return out
    act = fields[by]
    if act not in held:
        out.append(("unchecked", FRAME_4, act))
    elif held[act] is None:
        out.append(("unchecked", "§3", act))
    else:
        # Past `serves` or `answers` the route is read by the rules of other acts, and no case holds one.
        assert by == "text"
        if not is_text_act(held[act], text):
            out.append(("not valid", FRAME_4, act))
    return out


# ---------------------------------------------------------------- the file

def agree(case, bad, read):
    """`bad` is the verdict of what does not read."""
    try:
        got = {"verdict": "within its format", "reads": read()}
    except Outside as e:
        got = {"verdict": bad, "at": e.at}
    except Form:
        got = {"verdict": bad}
    want = {k: case[k] for k in ("verdict", "reads", "at") if k in case}
    assert got == want, (case["name"], got, want)


def identities(geneses):
    """Each test identity by its id: the key its genesis declares and is signed by, and its sequence so far."""
    out = {}
    for g in geneses:
        o, inside, sg = c.open_whole(c.H(g))
        assert c.genesis_key(inside) == sg[:2] and c.sig_ok(o, sg)
        out[c.act_id(o)] = (sg[:2], [])
    return out


def everyday(one, who):
    """An act of one of `who`, its id and its signature checked, and, where it opens, its place in its signer's sequence."""
    o, inside, sg = c.open_whole(c.H(one["act"]), c.H(one["key"]) if "key" in one else None)
    i = c.act_id(o)
    key, line = who[o.get(0)]
    assert i.hex() == one["id"] and o.get(1) == o.get(0) and sg[:2] == key and c.sig_ok(o, sg), one["name"]
    assert (o.get(5) is None) == ("key" in one), one["name"]
    if inside is not None:
        assert inside.get(2) == line[-1:] and inside.get(5) == len(line) + 1 and inside.get(6) == c.mmr_root(line), one["name"]
        line.append(i)
    return o, inside


def main():
    f = c.load("money.json")
    money, identity = c.H(f["money"]), c.H(f["identity"])
    n = 0

    who = identities([f["acts"]["signer_genesis"]])
    for case in f["acts"]["cases"]:
        o, inside = everyday(case, who)
        if inside is None:
            # It does not open to an inside: refused by the encoding.
            assert c.open_act(o, c.decode(c.H(case["act"]))[1]) == "cbor", case["name"]
            assert case["verdict"] == "not an act" and "at" not in case and "reads" not in case, case["name"]
        else:
            assert inside.get(0) == money and inside.get(1) == case["type"], case["name"]
            agree(case, "not a Money act", lambda: read_payload(inside.get(1), inside.get(4)))
        n += 1

    for case in f["declarations"]:
        o, inside, sg = c.open_whole(c.H(case["act"]))
        assert c.act_id(o).hex() == case["id"], case["name"]
        assert inside.get(0) == identity and inside.get(1) == 0 and c.genesis_key(inside) == sg[:2] and c.sig_ok(o, sg), case["name"]
        [[spec, kind, value]] = inside.get(4).get(4)
        assert spec == money and kind == case["kind"], case["name"]
        agree(case, "read as none", lambda: read_declared(kind, value))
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

    r = f["rules"]
    who = identities(r["geneses"])
    beside = {one["id"]: everyday(one, who)[1] for one in r["beside"]}
    for case in r["cases"]:
        o, inside = everyday(case, who)
        assert inside.get(0) == money and inside.get(1) == case["type"], case["name"]
        held = {}
        if "holds" in case:
            i = case["holds"]["id"]
            held[i] = beside[i] if case["holds"]["opened"] else None
        got = answers(o, inside, held, c.H(r["text"]))
        want = [(a["word"], a["rule"], a.get("names")) for a in case["answers"]]
        assert sorted(map(str, got)) == sorted(map(str, want)), (case["name"], got, want)
        n += 1
    return n


if __name__ == "__main__":
    print(f"all {main()} Money vectors agree")
