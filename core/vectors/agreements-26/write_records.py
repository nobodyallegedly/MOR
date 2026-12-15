#!/usr/bin/env python3
"""Writes, once, the records of the form pass in core/vectors/agreements-26/:
retired/grammar-26-retired.json, waiting/grammar-26-waiting.json,
retired/checker-26-retired.json, retired/sets-retired.json and
retired/reference-26-retired.json.

In plain words: what the impact sheet on the form pass marks retired, or
waiting for Money draft 15, is copied whole from commit 2cff1a12 (branch
claude/draft-26-vectors-encoding-3-mlnijn), with the sheet's marks and the
rule that retires it, its sentence checked word for word against draft 26
and encoding 3 at df056f6d (and what-stands-now on main). Records are written
once and not again ("Nothing is ever updated, it's new acts."); this script
is kept so that anyone can see how they were made. Run from the repository
root, with the branches and commits named fetched:
python3 core/vectors/agreements-26/write_records.py
"""
import subprocess,re,json,sys
def show(rev,path): return subprocess.run(['git','show',f'{rev}:{path}'],capture_output=True,text=True,cwd='.').stdout
D26=show('df056f6d','docs/agreements-from-scratch/draft-26.md')
E3=show('df056f6d','docs/agreements-from-scratch/encoding-3.md')
WSN=show('origin/main','docs/lead/what-stands-now.md')
PR=show('origin/main','docs/lead/principles.md')
SRC={'draft 26':D26,'encoding 3':E3,'what-stands-now':WSN,'principles':PR}
def found(src,q):
    t=SRC[src]
    return all(p in t for p in q.split(' ... ') if p.strip())
def check_decides(s):
    # 'draft 26, 5.4.1: "..."'
    m=re.match(r'^(draft 26|encoding 3|what-stands-now|principles)[^:]*?: "(.*)"(.*)$',s,re.S)
    if not m: return None
    return found(m.group(1),m.group(2))

# Writes the static records of part 2: what the form pass retires, and what waits for
# Money draft 15, each copied whole from commit 2cff1a12 (branch
# claude/draft-26-vectors-encoding-3-mlnijn), with the impact sheet's mark, rule and
# quoted sentence, and the sentence re-checked against df056f6d.
import json,sys,subprocess,re
OLD='2cff1a12'
def old(p): return json.loads(show(OLD,'core/vectors/agreements-26/'+p))
G=old('grammar.json'); V=old('valid.json'); I=old('invalid.json'); SETS=old('sets.json'); REF=old('reference-payloads.json')
SHEET_TEXT=show('origin/claude/agreements-impact-sheet-4czo79','docs/code/impact-form-pass.md').split('\n')
start=SHEET_TEXT.index('###### 7.2 `grammar.json` (193 cases): story and answer apart')
rows=[]
for l in SHEET_TEXT[start:]:
    if l.startswith('###### 7.3'): break
    if l.startswith('| ') and not l.startswith('| Case'):
        rows.append([x.strip() for x in l.strip().strip('|').split(' | ')])
assert len(rows)==193
SHEET='docs/code/impact-form-pass.md on branch claude/agreements-impact-sheet-4czo79'
def srcname(r):
    return 'draft 26' if r.startswith('draft 26') else 'encoding 3' if r.startswith('encoding 3') else 'what-stands-now' if r.startswith('what-stands') else 'principles'
# the two quotations of encoding 3 that changed at df056f6d, quoted again
REQUOTE={
 16:('encoding 3, E14',"Sort 4, `replaces`, is retired (the MOR lead's answer 1 of 30 November, to check): draft 26 has no such sort"),
 84:('encoding 3, E16',"*Retired* (a call's form; the MOR lead's answer 1 of 30 November, to check). `calls` left draft 26 for the MICS's report block"),
}
def says(rule,q):
    s=srcname(rule)
    where={'draft 26':'draft 26 at df056f6d','encoding 3':'encoding 3 at df056f6d','what-stands-now':'docs/lead/what-stands-now.md on main','principles':'docs/lead/principles.md on main'}[s]
    assert found(s,q),(rule,q)
    return f'{rule} ({where}): "{q}"'
def mark(m): return m.strip('*')
ret=[];wait=[]
for i,(r,c) in enumerate(zip(rows,G['cases'])):
    assert r[0].split(':')[0]==str(i)
    st,an=mark(r[1]),mark(r[2])
    rule=r[3]; q=r[4].strip('“”')
    sheet_q=q
    if i in REQUOTE: rule,q=REQUOTE[i]
    e={'index':i,'name':c['name'],'marks':{'story':st,'answer':an},
       'sheet':{'where':SHEET+', part B, section 7.2, row '+str(i),'rule':r[3],'quoted':sheet_q,'what_changes':r[5],'claim':r[6]}}
    if an=='retired':
        e['retired_by']={'rule':rule,'says':[says(rule,q)]}
        if i in REQUOTE: e['retired_by']['note']="the sheet quoted encoding 3 as it stood at 6e9f0723; at df056f6d that sentence is no longer in it, and the rule is quoted again from encoding 3 at df056f6d"
        if st=='rewritten':
            e['story_written_again']={10:"grammar.json, the case named \"v2 10 (form pass): the root and B's assent: complete, by default\"",
                                     80:"grammar.json, the case named \"v2 95 (form pass): a contest by a known party, within the agreement: B, a party named as a signer, contests: it counts as an act of the agreement\"",
                                     182:"grammar.json, the case named \"five 2b (form pass): the old agreement, closed by a pointer: A and B make N, whose closing pointer names X; N complete; X dissolved\""}[i]
        e['case']=c; ret.append(e)
    elif st.startswith('waiting'):
        e['waits_for']={'what':'Money draft 15 (pull request 509, under review)','rule':rule,'says':[says(rule,q)],'ground':r[5]}
        e['case']=c; wait.append(e)
print(len(ret),len(wait))
gw=G['waiting']
WSN_GONE='**Gone to cMIPs:** §5.11, shares and how they move, collectives, referrals, vows.'
WSN_MONEY="**The receiver and the Control socket** move to Money; a payment names the Terms it read."
out={'about':"The grammar cases of core/vectors/agreements-26/grammar.json, as written on draft 26 at b58e417 (commit 2cff1a12, branch claude/draft-26-vectors-encoding-3-mlnijn; SPEC_DRAFT_26 then eb8bfb87…6fcc, a hash encoding 3's E2 says names \"the text before P8, and no longer\"), that the impact sheet on the form pass marks retired: each copied whole, its bytes and its answer as they were, with the sheet's marks, the rule that retires it and the sentence quoted (re-checked word for word against draft 26, encoding 3 and what-stands-now at df056f6d). Where the sheet marks a case's story rewritten and its answer retired, the answer is retired here and the story is written again in grammar.json, named in `story_written_again`. These answers are draft 26's before the form pass; they are kept as a record, and no verifier is tested against them. Nothing is ever updated: this file is written once. TEST DATA.",
     'from':'core/vectors/agreements-26/grammar.json at commit 2cff1a12',
     'cases':ret,
     'waiting_list':{'about':"grammar.json's own `waiting` list at 2cff1a12 (24 entries: cases not written then, with why). The impact sheet marks it retired (part B, section 7, its second row): what they waited on is no longer draft 26's.",
                     'retired_by':{'rule':'what-stands-now, Agreements','says':[says('what-stands-now, Agreements',WSN_GONE),says('what-stands-now, Money',WSN_MONEY)]},
                     'entries':gw}}
w={'about':"The grammar cases of core/vectors/agreements-26/grammar.json, as written on draft 26 at b58e417 (commit 2cff1a12), that the impact sheet on the form pass marks waiting for Money draft 15: each copied whole, as it was, with what it waits for and the sentence quoted. None is written again under the present spec hash until Money draft 15 is settled. Written once. TEST DATA.",
   'from':'core/vectors/agreements-26/grammar.json at commit 2cff1a12','cases':wait}
def dump(p,o):
    import os
    os.makedirs(os.path.dirname('core/vectors/agreements-26/'+p),exist_ok=True)
    open('core/vectors/agreements-26/'+p,'w').write(json.dumps(o,indent=2,ensure_ascii=False)+'\n')
dump('retired/grammar-26-retired.json',out)
dump('waiting/grammar-26-waiting.json',w)

# the checker's cases retired (sheet part B, 6.1, 6.2, 7.1)
CR={('valid',0):('encoding 3, "The set of acts"',"*The set of acts* (draft 26 before the clean pass, §3.1) is retired, with the codemeister's earlier choices 1 to 3 (the MOR lead's answer 1 of 30 November, to check; C, section 3, row 19): draft 26 has no set of acts, and no field holds one.","the set of acts rests on no rule; what is left is an unknown fingerprint in relies_on",'6.1, v 0'),
    ('valid',3):('draft 26, 5.5.1',"Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).","an update, and the note on its `in_force` (5.2.3 no longer lists it)",'6.1, v 3'),
    ('valid',8):('draft 26, 5.5.1',"Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).","a second version of the root",'7.1, valid 8'),
    ('valid',9):('draft 26, 5.5.1',"Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).","two versions and a Terms resolving update",'7.1, valid 9'),
    ('invalid',5):('draft 26, §4.3, `resolves`',"in a Statement of kind `resolve`, and in no other","a Terms resolving update",'6.2, i 5'),
    ('invalid',6):('draft 26, §4.3, `resolves`',"in a Statement of kind `resolve`, and in no other","a Terms resolving update",'6.2, i 6'),
    ('invalid',7):('draft 26, §1, Numbering',"The numbers no longer given are: §3.5; 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.6.2, 5.10.4, 5.10.5, §5.11 and 5.12.8; case 4; K6 and K8.","5.4.2 is no longer given, and updates are gone",'6.2, i 7'),
    ('invalid',20):('draft 26, §4.3, `resolves`',"in a Statement of kind `resolve`, and in no other","a Terms resolving update",'7.1, invalid 20'),
}
cr=[]
for (f,i),(rule,q,ground,row) in CR.items():
    c=(V if f=='valid' else I)['cases'][i]
    e={'file':f+'.json','index':i,'name':c['name'],'mark':'retired','sheet':{'where':SHEET+', part B, section '+row},
       'retired_by':{'rule':rule,'says':[says(rule,q)],'ground':ground},'case':c}
    if (f,i)==('valid',0): e['sheet']['quoted']="*P11: draft 26 no longer has the set of acts (the audit's items 15 and 81, deleted: no field holds one); its quotations below are of draft 26 as before the clean pass. This section rests on no rule of draft 26 now, and is kept, not removed, as open item 19.*"; e['retired_by']['note']="the sheet quoted encoding 3 as it stood at 6e9f0723; at df056f6d the section is retired, and its retirement is quoted"
    cr.append(e)
SETQ="*The set of acts* (draft 26 before the clean pass, §3.1) is retired, with the codemeister's earlier choices 1 to 3 (the MOR lead's answer 1 of 30 November, to check; C, section 3, row 19): draft 26 has no set of acts, and no field holds one."
E26Q="one value computed from a list of act ids | no field holds one; E26 is never given"
dump('retired/checker-26-retired.json',{'about':"The checker's cases of core/vectors/agreements-26/valid.json and invalid.json, as written on draft 26 at b58e417 (commit 2cff1a12), that the impact sheet on the form pass marks retired: each copied whole, as it was, with the rule that retires it, quoted (checked against draft 26 and encoding 3 at df056f6d). Written once; no checker is tested against them. TEST DATA.",'from':'core/vectors/agreements-26/valid.json and invalid.json at commit 2cff1a12','cases':cr})
dump('retired/sets-retired.json',{'about':"core/vectors/agreements-26/sets.json as written on draft 26 at b58e417 (commit 2cff1a12): the set of acts, ids in and value out. The impact sheet on the form pass marks its five cases retired (part B, section 6.3), and the test sets_follow_the_recipe with them (section 6). Moved here whole, as it was. Written once. TEST DATA.",
 'retired_by':{'rule':'encoding 3, "The set of acts"; "Retired keys and values"','says':[says('encoding 3, "The set of acts"',SETQ),says('encoding 3, "Retired keys and values"',E26Q)]},'file':SETS})
RR={"X5":('draft 26, 5.5.1',"Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).","an update of X1"),
    "X6 (an author's assent)":('draft 26, §4.3, An author\'s first act',"The act that publishes Terms is its signer's assent to them: it is the assent counted in that signer's name, and the signer does not assent to them again.","the author does not assent again; the payload passes the checker, but its story is gone (the codemeister's answer to part B's question 8: \"the author's second assent: retired as stories.\")"),
    "X7":('encoding 3, "The set of acts"',SETQ,"the set of acts rests on no rule")}
rr=[]
for p in REF['payloads']:
    if p['name'] in RR:
        rule,q,g=RR[p['name']]; rr.append({'name':p['name'],'mark':'retired','retired_by':{'rule':rule,'says':[says(rule,q)],'ground':g},'payload':p})
rr.append({'name':'X4 (left out)','mark':'retired','retired_by':{'rule':'encoding 3, E10','says':[says('encoding 3, E10',"A role carries no label.")],'ground':"a role named `buyer`: a role carries no label, and its sort and `what` are its cMIP's"},'left_out':REF['left_out']})
dump('retired/reference-26-retired.json',{'about':"The reference payloads of core/vectors/agreements-26/reference-payloads.json, as written at commit 2cff1a12, that the impact sheet on the form pass marks retired (part B, section 6.4): each copied whole, with the rule that retires it, quoted. Written once. TEST DATA.",'from':'core/vectors/agreements-26/reference-payloads.json at commit 2cff1a12','payloads':rr})
print('ok', len(cr), len(rr))
