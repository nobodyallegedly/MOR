#!/usr/bin/env python3
"""Writes, once, retired/grammar-26-retired-p19.json in core/vectors/agreements-26/.

In plain words: P18 and P19 took `under` out of draft 26 and made `for` name
an agreement only, never a person; P19 took out the power a filling's holder
gave (5.10.7). The grammar cases whose acts were made for a person, or under
Terms of another agreement than the one `for` named, rest on no rule now.
Each is copied whole from grammar.json as stage 1 of the re-signing on P19
wrote it (commit bf5b7c65: its acts signed under draft 26 at d6bc1337, its
answer as it stood), with the sentences of draft 26 and encoding 3 at d6bc1337
that remove its ground, each checked word for word. Records are written once
and not again ("Nothing is ever updated, it's new acts."); this script is kept
so that anyone can see how the record was made. Run from the repository root,
with commits bf5b7c65 and d6bc1337 fetched:
python3 core/vectors/agreements-26/write_records_p19.py
TEST DATA, as in every file here.
"""
import subprocess, json, re
def show(rev, path): return subprocess.run(['git', 'show', f'{rev}:{path}'], capture_output=True, text=True, check=True).stdout
STAGE1 = 'bf5b7c65'
D26 = show('d6bc1337', 'docs/agreements-from-scratch/draft-26.md')
E3 = show('d6bc1337', 'docs/agreements-from-scratch/encoding-3.md')
G = json.loads(show(STAGE1, 'core/vectors/agreements-26/grammar.json'))
SRC = {'draft 26': D26, 'encoding 3': E3}
def check(q):
    m = re.match(r'^(draft 26|encoding 3)[^:]*?: "(.*)"$', q, re.S)
    assert m, q
    assert all(p in SRC[m.group(1)] for p in m.group(2).split(' ... ')), q
    return q

UNDER = 'draft 26, §1, **Numbering**: "One field is no longer given: `under`, which a Statement carried beside `for`; an act made for an agreement carries `for` alone, and the power is read from that agreement\'s own Terms (§4.3, 5.1.2)."'
FOR = 'draft 26, §4.3, `for`: "the root of the agreement the act is made for: the agreement in whose name it counts, where §5.6 says so; never a signer."'
S563 = 'draft 26, 5.6.3: "An act with `for` is made for the agreement its `for` names, acting through the powers its Terms give (5.1.2), and counts only as 5.6.1(b) says: in that agreement\'s name, as its Terms say, and so in the names of the parties whose assents those Terms carry; never in its signer\'s own name, and never in the name of a person."'
S561B = 'draft 26, 5.6.1(b): "`for` names an agreement, never a person: no Terms give a power to act in a known party\'s own name."'
E11 = 'encoding 3, E11: "**The form `[0, signer: hash]` is retired**, never given again under `SPEC_DRAFT_26`"'
E4 = 'encoding 3, section 5: "so is key 5 (`under`), after P18: an act made for an agreement carries `for` alone, "and the power is read from that agreement\'s own Terms" (draft 26, §1), and a Statement that carries key 5 is rejected (E4)."'
OWN = 'draft 26, 5.1.2: "The power is read from x\'s own Terms, and from no other Terms."'
S5107 = 'draft 26, 5.10.7: "Nothing changes what a filling has except an assent its holder signs in their own name (5.6.1(a)), to Terms of a new agreement."'
S5107B = 'draft 26, 5.10.7: "A verifier MUST name, with each filling, the Terms its proof names, and each later act that changes what it has, with the holder\'s own assent it rests on."'
PERSON = {'rule': '§4.3 (`for`), 5.6.3', 'says': [FOR, S563, S561B, UNDER, E11, E4],
          'why': "an act of the story is made `for` a person ([0, signer]) and `under` Terms: draft 26 gives `for` an agreement's root only, never a signer, and no `under`; that act is rejected (E11, E4), and no Terms give a power to act in a person's name. The prompt's item 1, second branch: the story retired, not written again"}
OTHER = {'rule': '§1, 5.1.2', 'says': [UNDER, OWN, E4],
         'why': "the story's point was `under` naming Terms of another agreement than the one `for` names; `under` is gone, and the power is read from the agreement's own Terms and no other, so no act can be written that names other Terms: the story has no bytes now"}
HOLDER = {'rule': '§4.3 (`for`), 5.6.3, 5.10.7', 'says': [FOR, S563, S5107, S5107B, UNDER, E4],
          'why': "the act is made `for` U, a filling's holder, `under` the offer; and the case rests on the power a holder gives in an act of her own, which 5.10.7 no longer has (P19, the MOR lead's answer 1 to P18's nine, to check: \"5.10.7's holder-given power goes with the person branch\")"}
WHICH = {  # name prefix in grammar.json at bf5b7c65 -> ground
    'v2 43:': PERSON, 'v2 44:': PERSON, 'v2 54:': OTHER, 'v2 55:': PERSON, 'v2 56:': PERSON, 'v2 59:': PERSON,
    'v2 118:': PERSON, 'v2 119:': PERSON, 'line 22:': PERSON, 'line 23:': PERSON, 'line 48:': PERSON,
    'evening 1 (form pass):': HOLDER, '5.6.4:': PERSON,
}
cases = []
for i, c in enumerate(G['cases']):
    ground = next((g for k, g in WHICH.items() if c['name'].startswith(k)), None)
    if ground is None:
        continue
    cases.append({'index': i, 'name': c['name'], 'mark': 'retired on P19',
                  'retired_by': {'rule': ground['rule'], 'says': [check(q) for q in ground['says']], 'why': ground['why']},
                  'case': c})
assert len(cases) == 16, len(cases)
out = {
    'about': "The grammar cases of core/vectors/agreements-26/grammar.json retired on P19 (2 December 2026): each copied whole as stage 1 of the re-signing on P19 wrote it (commit bf5b7c65: acts signed under draft 26 at d6bc1337, answers as they stood, quotations of draft 26 as P17 left it unchanged), with the sentences of draft 26 and encoding 3 at d6bc1337 that remove its ground, each checked word for word. Their acts carry Statement key 5 (`under`) and a `for` naming a person or naming an agreement beside other Terms: a checker of encoding 3 at d6bc1337 rejects those acts (E4, E11). Written once; no verifier is tested against them. TEST DATA.",
    'from': 'core/vectors/agreements-26/grammar.json at bf5b7c65',
    'cases': cases,
}
with open('core/vectors/agreements-26/retired/grammar-26-retired-p19.json', 'w') as f:
    f.write(json.dumps(out, indent=2, ensure_ascii=False) + '\n')
print(len(cases), 'cases written')
