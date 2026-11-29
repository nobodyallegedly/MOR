// Words of sale, draft 1: the vectors' checker.
// It checks that reports/dubsar/dubpay/wave-4/F/words-of-sale/words-of-sale-draft-1.md and its vectors
// agree: it applies that text's rules (WS-1 to WS-13) as code, with the few grammar rules beneath them
// (draft 26: 5.2.1, 5.8.5, 5.8.6, §6's "unchecked" without the cMIP) written as shortcuts.
// It is NOT a verifier of the core or of Money: the payment cMIP's answers, the ending's answer and the
// one-level receiver are given in each case as stand-ins.
// Built on Agreements draft 26, a draft, not a frozen core. Agreements is not to be used bare.
// Usage: node check.mjs [path to words-of-sale.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dubpay/wave-4/F/words-of-sale/vectors/words-of-sale.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const isFp = (x) => typeof x === 'string' && x.startsWith('fp:');
const sameAmt = (a, b) => !!a && !!b && a.value === b.value && a.unit === b.unit;
const ans = (answer, rule, qualifiers = [], extra = {}) => ({ answer, rule, qualifiers, ...extra });
const UNCHECKED = Symbol('unchecked');
const KNOT_FIELDS = ['prev', 'previous', 'relies_on', 'terms', 'fulfils', 'closing_pointer', 'settlement'];

// 5.13.3: does `from` reach `to` by knots? Returns 'yes', 'missing' (an act named is not held) or 'no'.
function reach(from, to, acts) {
  const seen = new Set(), stack = [from];
  let missing = false;
  while (stack.length) {
    const id = stack.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    const a = acts[id];
    if (!a) { missing = true; continue; }
    for (const f of KNOT_FIELDS) for (const n of [].concat(a[f] ?? [])) {
      if (typeof n !== 'string') continue;
      if (to.includes(n)) return 'yes';
      stack.push(n);
    }
  }
  return missing ? 'missing' : 'no';
}

// WS-7: the payment's place against the ending.
function order(r, e, acts) {
  if (e.anchor != null) {
    if (r.anchor == null) return { o: 'not anchored', q: ['per clock'] };
    return { o: r.anchor > e.anchor ? 'after' : 'before', q: ['per clock'] };
  }
  const fwd = reach(r.id, e.acts || [], acts);
  if (fwd === 'yes') return { o: 'after', q: [] };
  if ((e.acts || []).some((x) => reach(x, [r.id], acts) === 'yes')) return { o: 'before', q: [] };
  return { o: fwd === 'missing' ? 'unchecked' : 'none', q: [] };
}

function receiverOf(T, params, env) {
  const rv = params.receiver;
  if (!rv) return { u: 'no receiver named in the words\' parameters' };
  const p = T.parties[rv.party];
  if (p?.signer) return { id: p.signer };
  if (p?.agreement) {
    const inner = env.agreement_receivers?.[p.agreement];
    if (inner === undefined) return { u: "the receiving agreement's receiver is not held" };
    if (typeof inner !== 'string') return { u: "two levels: the receiving agreement's own receiver is an agreement" };
    return { id: inner };
  }
  return { u: 'the receiver names no party' };
}

// WS-1 to WS-7, WS-5, WS-6: what the payment is under these Terms.
function classify(r, T, params, env, acts) {
  const q = ['as shown'];
  if (r.fulfils !== T.id) return { cls: 'outside', rule: 'WS-1', ground: 'names no Terms of this agreement: outside these Terms', q };
  if (!params.payment) return { u: UNCHECKED, rule: 'WS-2', ground: "no payment cMIP named in the words' parameters" };
  if (!isFp(params.payment)) return { cls: 'nothing', rule: 'WS-2', ground: 'the payment cMIP is not named by fingerprint', q };
  if (env.payment_cmip_held === false) return { u: UNCHECKED, rule: 'WS-2', ground: 'the payment cMIP is not held' };
  const pa = env.payment_answers?.[r.id];
  if (!pa) return { u: UNCHECKED, rule: 'WS-2', ground: "the payment cMIP's answer is not held" };
  if (pa.answer === 'unchecked') return { u: UNCHECKED, rule: 'WS-2', ground: `the payment cMIP answers unchecked: ${pa.ground}` };
  if (pa.answer !== 'valid') return { cls: 'nothing', rule: 'WS-2', ground: 'the payment counts for nothing under its payment cMIP', q };
  const rv = receiverOf(T, params, env);
  if (rv.u) return { u: UNCHECKED, rule: 'WS-3', ground: rv.u };
  const base = { payer: pa.payer ?? null, moved: pa.moved, q };
  if (pa.payer === rv.id) return { ...base, cls: 'nothing', rule: 'WS-4', ground: 'a payout, never matched against the price' };
  if (r.payee !== rv.id) return { ...base, cls: 'nothing', rule: 'WS-3', ground: 'paid to another than the receiver these words name' };
  let note;
  const e = { ...V.env_defaults.ending, ...env.ending };
  if (e.answer === 'valid') {
    const { o, q: oq } = order(r, e, acts);
    q.push(...oq);
    if (o === 'unchecked') return { u: UNCHECKED, rule: 'WS-7', ground: 'an act the order needs is named and not held (5.13.3)' };
    if (o === 'after') {
      const cls = params.after_end === 'tip' ? 'tip' : 'owed_back';
      return { ...base, cls, rule: 'WS-7', ground: cls === 'tip' ? 'shown after the ending: a tip, as the words say' : 'shown after the ending: owed back, as the words say nothing' };
    }
    if (o === 'none') note = 'not shown before or after the ending';
    if (o === 'not anchored') note = 'not anchored: not shown before or after the ending';
  } else if (e.answer === 'unchecked') {
    if (order(r, e, acts).o !== 'before') return { u: UNCHECKED, rule: 'WS-7', ground: 'whether the agreement is ended is unchecked (5.5.2(g))' };
  } else if (e.answer === 'fork') note = 'the two endings are a fork: the agreement is not ended (5.5.5)';
  if (!T.amount) return { ...base, cls: 'tip', rule: 'WS-6', ground: 'these Terms carry no price: a tip through them' };
  if (!sameAmt(pa.moved, T.amount)) {
    const cls = params.mismatch === 'tip' ? 'tip' : 'owed_back';
    return { ...base, cls, rule: 'WS-5', ground: cls === 'tip' ? 'does not match the price: a tip, as the words say' : 'does not match the price: owed back, as the words say nothing' };
  }
  return { ...base, cls: 'purchase', rule: 'WS-8', note };
}

// WS-10: a refund, where the words give one.
function refund(r, T, params, env, acts, c) {
  if (!params.refund) return ans('not valid', 'WS-10', ['as shown'], { ground: 'these words give no refund' });
  if (c.u) return ans('unchecked', c.rule, [], { ground: c.ground });
  if (c.cls !== 'purchase') return ans('not valid', 'WS-10', ['as shown'], { ground: 'no purchase to refund' });
  const req = Object.values(acts).find((x) => x.type === 'Statement' && x.kind === params.refund.kind && x.signer === c.payer && x.settlement === r.id);
  if (!req) return ans('not shown', 'WS-10', ['as shown'], { ground: 'no request held' });
  const q = ['as shown', 'per clock'];
  if (req.anchor == null || r.anchor == null) return ans('not shown', 'WS-10', q, { ground: 'not anchored: its place against the window is not shown' });
  if (req.anchor - r.anchor <= params.refund.within) return ans('valid', 'WS-10', q);
  return ans('not valid', 'WS-10', q, { ground: 'past the window' });
}

// WS-9: owed back, and repaid.
function owedBack(r, T, params, env, acts, c) {
  if (c.u) return ans('unchecked', c.rule, [], { ground: c.ground, oo: 'unchecked' });
  let rule = 'WS-9', what = 'owed back, by the receiver';
  if (c.cls === 'purchase') {
    const rf = refund(r, T, params, env, acts, c);
    if (rf.answer !== 'valid') return ans('not valid', 'WS-8', c.q, { ground: 'a purchase: nothing owed back' });
    rule = 'WS-10'; what = 'a refund owed, by the receiver';
  } else if (c.cls === 'tip') return ans('not valid', c.rule, c.q, { ground: 'a tip: nothing owed back' });
  else if (c.cls === 'outside') return ans('not valid', 'WS-1', c.q, { ground: 'nothing owed back under these Terms' });
  else if (c.cls === 'nothing') return ans('not valid', c.rule, c.q, { ground: c.ground });
  if (c.payer === null) return ans('not valid', 'WS-9', c.q, { ground: 'a gift: nothing owed back (Money rule 11)' });
  const owed = c.moved.value;
  const claim = Object.values(acts).find((x) => x.type === 'Money: payment claim' && x.proof === r.proof && x.signer === c.payer);
  let paid = 0, pending = false, wrongRail = false;
  for (const x of Object.values(acts)) {
    if (!x.type?.startsWith('Money:') || x.fulfils !== r.id || x.payee !== c.payer) continue;
    if (claim?.refund_rail && x.rail !== claim.refund_rail.module) { wrongRail = true; continue; }
    const a = env.payment_answers?.[x.id];
    if (!a || a.answer === 'unchecked') { pending = true; continue; }
    if (a.answer === 'valid' && a.moved.unit === c.moved.unit) paid += a.moved.value;
  }
  if (paid >= owed) return ans('not valid', rule, c.q, { ground: 'repaid', oo: 'repaid' });
  if (pending) return ans('unchecked', rule, [], { ground: "a repayment's payment answer is unchecked", oo: 'unchecked' });
  const ground = wrongRail ? "still owed: repaid to another rail than the payer's claim names (Money rule 17)" : paid > 0 ? `still owed: ${owed - paid} of ${owed}` : what;
  return ans('valid', rule, c.q, { ground, oo: 'owed' });
}

function run(cs) {
  const env = { ...V.env_defaults, ...cs.env };
  const acts = Object.fromEntries(cs.acts.map((a) => [a.id, a]));
  const q = cs.question, T = acts[q.terms], params = T.body.params || {};
  // Beneath: the grammar's, first.
  if (!isFp(T.body.cmip)) return ans('invalid', '5.2.1');
  const needsClock = (params.gives || []).some((g) => g.what === 'period' || g.what === 'until') || !!params.refund;
  if (needsClock && !T.clock) return ans('invalid', '5.8.6');
  if (T.clock && env.terms_anchored === false) return ans('not shown', '5.8.5', [], { ground: 'not yet anchored' });
  if (env.cmip_held === false) return ans('unchecked', '§6', [], { ground: 'this cMIP is not held' });
  const r = acts[q.record];
  const dq = (x) => (env.disputed.includes(r.id) && x.answer !== 'unchecked' ? { ...x, qualifiers: [...x.qualifiers, 'disputed'] } : x);
  if (q.ask === 'after_end') {
    const e = { ...V.env_defaults.ending, ...env.ending };
    if (e.answer === 'unchecked') return ans('unchecked', 'WS-7', [], { ground: 'whether the agreement is ended is unchecked (5.5.2(g))' });
    if (e.answer !== 'valid') return ans('not shown', 'WS-7', ['as shown'], { ground: e.answer === 'fork' ? 'the two endings are a fork: the agreement is not ended (5.5.5)' : 'the agreement is not shown ended' });
    const { o, q: oq } = order(r, e, acts);
    const qs = ['as shown', ...oq];
    if (o === 'after') return dq(ans('shown', 'WS-7', qs));
    if (o === 'unchecked') return ans('unchecked', 'WS-7', [], { ground: 'an act the order needs is named and not held (5.13.3)' });
    const ground = { before: 'the ending is shown after the payment', none: 'no order shown', 'not anchored': 'not anchored: its place against the ending is not shown' }[o];
    return dq(ans('not shown', 'WS-7', qs, { ground }));
  }
  const c = classify(r, T, params, env, acts);
  if (q.ask === 'refund') return dq(refund(r, T, params, env, acts, c));
  if (q.ask === 'owed_back') return dq(owedBack(r, T, params, env, acts, c));
  if (c.u) return ans('unchecked', c.rule, [], { ground: c.ground });
  if (q.ask === 'gives') {
    if (c.cls !== 'purchase') return dq(ans('not valid', 'WS-11', c.q, { ground: 'no purchase: nothing given' }));
    return dq(ans('valid', 'WS-11', c.q, { gives: params.gives || [] }));
  }
  if (q.ask === 'tip') {
    if (c.cls === 'tip') return dq(ans('valid', c.rule, c.q, { ground: c.ground }));
    if (c.cls === 'purchase') return dq(ans('not valid', 'WS-8', c.q, { ground: 'a purchase' }));
    return dq(ans('not valid', c.rule, c.q, { ground: c.ground }));
  }
  // purchase
  if (c.cls === 'purchase') {
    const extra = { for_spot: { terms_read: T.id, amount: c.moved, payer: c.payer, money_answer: 'settled' } };
    const ground = c.payer === null ? 'a gift: no payer named: no buyer for a spot (Money rule 11)' : c.note;
    if (ground) extra.ground = ground;
    return dq(ans('valid', 'WS-8', c.q, extra));
  }
  return dq(ans('not valid', c.rule, c.q, { ground: c.ground }));
}

const eq = (x, y) => JSON.stringify(x) === JSON.stringify(y);
let pass = 0, fail = 0;
const byRule = {}, byWord = {}, quals = {};
for (const cs of V.cases) {
  const got = run(cs), exp = cs.expected;
  const keys = ['answer', 'rule', 'qualifiers', ...['ground', 'for_spot', 'oo', 'gives'].filter((k) => k in exp)];
  const norm = (k, v) => (k === 'qualifiers' ? [...(v || [])].sort() : v);
  const ok = keys.every((k) => eq(norm(k, got[k]), norm(k, exp[k])));
  ok ? pass++ : fail++;
  byRule[cs.rule] = (byRule[cs.rule] || 0) + 1;
  byWord[got.answer] = (byWord[got.answer] || 0) + 1;
  for (const x of got.qualifiers) quals[x] = (quals[x] || 0) + 1;
  console.log(`${ok ? 'MATCH   ' : 'MISMATCH'} ${cs.id}: ${got.answer} (${got.rule}${got.qualifiers.length ? ', ' + got.qualifiers.join(', ') : ''})${got.ground ? ' — ' + got.ground : ''}${got.oo ? ' [open-obligation shape: ' + got.oo + ']' : ''}`);
  if (!ok) console.log('   expected:', JSON.stringify(exp), '\n   got:     ', JSON.stringify(got));
}
console.log(`\n${V.cases.length} cases: ${pass} match, ${fail} mismatch.`);
console.log('Cases by rule:', JSON.stringify(byRule));
console.log('Answers given:', JSON.stringify(byWord));
console.log('Qualifiers given:', JSON.stringify(quals));
process.exit(fail ? 1 : 0);
