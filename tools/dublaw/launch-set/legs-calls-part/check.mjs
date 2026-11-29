// The legs and calls part, draft 1: a checker of its vectors.
// It checks that the text (reports/dubsar/dublaw/wave-4/H/legs-calls-part-draft-1.md)
// and its vectors agree. It is NOT a verifier of the core: it applies this part's
// rules (LC-1 to LC-10) to acts written as JSON, with the other tasks' answers given.
// Built on Agreements draft 26 (tagged hash c60cc43f...), a draft, not a frozen core.
// Run from the repository root: node tools/dublaw/launch-set/legs-calls-part/check.mjs [vectors.json]
import { readFileSync } from 'node:fs';

const WHAT = ['pay', 'pass_on'];
const CALL = ['doer', 'receiving', 'both', 'none'];
const DEF = 'by this part\'s default';

export function legsOf(T, given) {
  const p = T.body.params || {};
  if (p.legs !== undefined) return p.legs.map((e) => ({ ...e }));
  if (!T.amount) return [];
  const out = [];
  T.parties.forEach((q, i) => { if (q.role) out.push({ what: 'pay', doer: { party: i }, to: 'receiver', call: 'receiving', byDefault: true }); });
  return out;
}

function formFault(T, e) {
  const n = T.parties.length;
  const pos = (x) => Number.isInteger(x) && x >= 0 && x < n;
  if (!WHAT.includes(e.what)) return 'what';
  if (!e.doer || !pos(e.doer.party)) return 'doer';
  const t = e.to;
  if (!(t === 'receiver' || (t && pos(t.party)) || (t && typeof t.agreement === 'string'))) return 'to';
  if (e.call !== undefined && !CALL.includes(e.call)) return 'call';
  return null;
}

// One level: who receives in an agreement is that agreement's own receiver (DubPay S7), never further.
function agreementSide(root, acts, given) {
  const A = acts.find((a) => a.id === root && a.type === 'Terms');
  if (!A || (given.not_held || []).includes(root)) return { unchecked: `the Terms of agreement ${root} are not held` };
  const r = (A.body.params || {}).receiver;
  if (!r) return { side: [{ agreement: root, receives: 'not named in its Terms (S6)' }] };
  if (r[0] === 2) return { side: [{ agreement: root, receives: `agreement ${r[1]}, not walked further (S7)` }] };
  const q = A.parties[r[1]];
  if (q && q.signer) return { side: [{ agreement: root, receives: q.signer }] };
  return { side: [{ agreement: root, receives: 'a role or an agreement, not walked further (S7)' }] };
}

export function resolve(T, ref, acts, given) {
  if (ref === 'receiver') {
    const r = (T.body.params || {}).receiver;
    if (!r) return { none: 'the receiving side is not named (DubPay S6)' };
    return r[0] === 2 ? resolve(T, { agreement: r[1] }, acts, given) : resolve(T, { party: r[1] }, acts, given);
  }
  if (ref.agreement) return agreementSide(ref.agreement, acts, given);
  const q = T.parties[ref.party];
  if (q.signer) return { side: [{ signer: q.signer }] };
  if (q.agreement) return agreementSide(q.agreement, acts, given);
  const k5 = (given.k5 || {})[`${T.id}#${ref.party}`];
  if (k5 === 'unchecked' || k5 === undefined) return { unchecked: `the spot at position ${ref.party}: its K5 cMIP's answer is unchecked` };
  return { side: k5.filter((f) => f.answer === 'valid').map((f) => ({ holder: f.signer })) };
}

function bound(T, s, given) {
  if (s.signer) return true;
  if (s.holder) return true;
  if (s.agreement) return T.parties.some((q) => q.agreement === s.agreement);
  return false;
}

export function evaluate(c) {
  const { acts, given = {}, question: q } = c;
  const T = acts.find((a) => a.id === q.terms && a.type === 'Terms');
  if (!T || (given.not_held || []).includes(q.terms)) return { answer: 'unchecked', rule: 'LC-1', reason: 'the Terms asked about are not held' };
  if ((given.cmips_not_held || []).includes(T.body.cmip)) return { answer: 'unchecked', rule: 'LC-1', reason: 'the K1 cMIP that carries this part is not held' };
  const legs = legsOf(T, given);
  const byDefault = legs.some((l) => l.byDefault);
  for (let i = 0; i < legs.length; i++) {
    const f = formFault(T, legs[i]);
    if (f) return { answer: 'not valid', rule: 'LC-2', reason: `entry ${i} out of form (${f})` };
  }
  if (q.ask === 'holds_pass_on') {
    const n = legs.filter((l) => l.what === 'pass_on').length;
    return n ? { answer: 'valid', rule: 'LC-5', ground: { pass_on_legs: n } } : { answer: 'not valid', rule: 'LC-5', reason: 'these Terms hold no passing-on task' };
  }
  // Resolve every leg: each filling of a role is a leg of its own (LC-10).
  const out = [];
  for (let i = 0; i < legs.length; i++) {
    const l = legs[i];
    const d = resolve(T, l.doer, acts, given);
    const t = resolve(T, l.to, acts, given);
    for (const r of [d, t]) {
      if (r.unchecked) return { answer: 'unchecked', rule: r === d ? 'LC-3' : 'LC-4', reason: r.unchecked, reached: `${i} of ${legs.length} entries` };
      if (r.none) return { answer: 'not valid', rule: 'LC-4', reason: r.none };
    }
    const call = l.call || (l.what === 'pay' ? 'receiving' : 'none');
    for (const doer of d.side) out.push({ entry: i, what: l.what, doer, to: t.side, call, callByDefault: l.call === undefined || !!l.byDefault });
  }
  const qual = byDefault ? DEF : undefined;
  if (q.ask === 'legs') {
    if (!out.length) return { answer: 'not valid', rule: 'LC-3', reason: 'no leg is shown under these Terms' };
    return { answer: 'valid', rule: byDefault ? 'LC-7' : 'LC-3', qualifier: qual, ground: { legs: out.length } };
  }
  if (q.ask === 'calls') {
    const called = [];
    for (const l of out) {
      if (l.call === 'none') continue;
      const sides = l.call === 'both' ? ['doer', 'receiving'] : [l.call];
      for (const s of sides) for (const who of (s === 'doer' ? [l.doer] : l.to)) called.push({ entry: l.entry, side: s, bound: bound(T, who, given) });
    }
    if (!called.length) return { answer: 'not valid', rule: 'LC-8', reason: 'no leg of these Terms carries a call' };
    return { answer: 'valid', rule: 'LC-8', qualifier: qual, ground: { called: called.length, unbound: called.filter((x) => !x.bound).length } };
  }
  return { answer: 'unchecked', rule: 'none', reason: `unknown question ${q.ask}` };
}

export function same(e, g) {
  if (e.answer !== g.answer || e.rule !== g.rule) return false;
  if (e.qualifier !== undefined && e.qualifier !== g.qualifier) return false;
  if (e.ground) for (const k of Object.keys(e.ground)) if (JSON.stringify(e.ground[k]) !== JSON.stringify((g.ground || {})[k])) return false;
  return true;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const file = process.argv[2] || 'reports/dubsar/dublaw/wave-4/H/vectors/legs-calls-part.json';
  const V = JSON.parse(readFileSync(file, 'utf8'));
  let ok = 0;
  for (const c of V.cases) {
    const g = evaluate(c);
    const m = same(c.expected, g);
    if (m) ok++;
    console.log(`${m ? 'match' : 'MISMATCH'}  ${c.id}  ${g.answer}${g.qualifier ? ', ' + g.qualifier : ''} (${g.rule})${g.reason ? ' — ' + g.reason : ''}`);
  }
  console.log(`\n${ok} of ${V.cases.length} cases match`);
  process.exit(ok === V.cases.length ? 0 : 1);
}
