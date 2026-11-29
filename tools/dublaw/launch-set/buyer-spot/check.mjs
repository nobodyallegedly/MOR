// The buyer's spot, draft 1: the vectors' checker.
// It checks that reports/dubsar/dublaw/wave-4/E/buyer-spot-draft-1.md and its vectors agree.
// It is NOT a verifier of the core: it applies that text's rules (BS-1 to BS-11) as code, with the
// few grammar rules beneath them (draft 26: 5.2.1, 5.7.1, 5.7.2, 5.8.5, 5.8.6, 5.10.6, 5.14.1, 5.5.2(e))
// written as shortcuts. Built on Agreements draft 26, a draft, not a frozen core. Not to be used bare.
// Usage: node check.mjs [path to buyer-spot.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dublaw/wave-4/E/vectors/buyer-spot.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const SPOT = 'fp:buyer-spot-draft-1';
const isFp = (x) => typeof x === 'string' && x.startsWith('fp:');
const ans = (answer, rule, qualifiers = [], extra = {}) => ({ answer, rule, qualifiers, ...extra });

function run(cs) {
  const env = { ...V.env_defaults, ...cs.env };
  const acts = Object.fromEntries(cs.acts.map((a) => [a.id, a]));
  const q = cs.question, T = acts[q.terms];
  const params = (T.parties[q.position ?? 1] || {}).role?.params || T.parties.find((p) => p.role)?.role.params || {};
  const count = params.holds === 'one' ? 1 : params.count;
  const needsClock = params.until != null || count != null;
  const knownSigners = T.parties.filter((p) => p.signer).map((p) => p.signer);

  // Beneath: the grammar's, first.
  for (const p of T.parties) if (p.role && !isFp(p.role.cmip)) return ans('invalid', '5.2.1');
  if (needsClock && !T.clock) return ans('invalid', '5.8.6');
  if (T.clock && env.terms_anchored === false) return ans('not shown', '5.8.5');
  if (env.keepers_unreachable) return ans('unchecked', '5.10.6');
  if (q.ask === 'ending_default') return endingDefault(env, T, knownSigners);
  if (q.ask === 'contest') return contest(q, acts, env, T, knownSigners);
  if (!env.cmip_held) return ans('unchecked', '5.10.2');
  if (needsClock && env.clock_answers_held === false) return ans('unchecked', '5.8.5');
  if (q.ask === 'takes_new') return takesNew(env, T, acts, params, count);
  return filling(q.signer, q.position, acts, env, T, params, count, knownSigners);
}

function ownAssents(signer, acts, T) {
  return Object.values(acts).filter((a) => a.type === 'Statement' && a.terms === T.id && a.kind === 'assent' && a.signer === signer);
}

// BS-1 to BS-6 for one signer, no count: returns {ok, assent} or an answer.
function base(signer, position, acts, env, T, params) {
  const mine = Object.values(acts).filter((a) => a.type === 'Statement' && a.terms === T.id && a.signer === signer);
  for (const a of mine) if (a.previous && acts[a.previous] && (acts[a.previous].signer !== signer || (acts[a.previous].terms ?? acts[a.previous].id) !== T.id || acts[a.previous].type !== 'Statement')) return ans('invalid', '5.7.1');
  const prevs = mine.map((a) => a.previous ?? null);
  if (new Set(prevs).size < prevs.length) return ans('fork', '5.7.2');
  const sameCmip = T.parties.filter((p) => p.role && p.role.cmip === SPOT).length;
  if (sameCmip > 1) return ans('not valid', 'BS-1');
  const a = ownAssents(signer, acts, T).find((s) => !s.for && !s.under);
  if (!a) return ans('not valid', 'BS-2', ['as shown']);
  if (T.amount) {
    if (!a.settlement) return ans('not valid', 'BS-3');
    const s = acts[a.settlement];
    if (!s) return ans('unchecked', 'BS-3');
    if (s.terms_read !== T.id || s.amount?.value !== T.amount.value || s.amount?.unit !== T.amount.unit || s.payer !== signer || s.money_answer === 'not settled') return ans('not valid', 'BS-3');
    if (s.money_answer === 'unchecked') return ans('unchecked', 'BS-3');
  }
  if (env.completion === 'unchecked') return ans('unchecked', 'BS-4');
  if (env.completion !== 'valid') return ans('not valid', 'BS-4', ['as shown']);
  const order = env.ending?.order?.[a.id];
  let note = null;
  if (env.ending?.answer === 'valid' && order === 'after') return ans('not valid', 'BS-5', ['as shown']);
  if (env.ending?.answer === 'unchecked' && order === 'after') return ans('unchecked', 'BS-5');
  if (env.ending?.answer === 'valid' && order === 'none') note = 'not shown before or after the ending';
  if (params.until != null) {
    const t = env.anchor?.[a.id];
    if (t == null || t > params.until) return ans('not valid', 'BS-6', ['per clock']);
  }
  return { ok: true, assent: a, note };
}

function filling(signer, position, acts, env, T, params, count, known) {
  const b = base(signer, position, acts, env, T, params);
  if (!b.ok) return b;
  const q = ['as shown'];
  if (params.until != null || count != null) q.push('per clock');
  if (count != null) {
    const mine = env.anchor?.[b.assent.id];
    if (mine == null) return ans('not valid', 'BS-7', ['per clock']);
    const others = [...new Set(Object.values(acts).filter((x) => x.type === 'Statement' && x.kind === 'assent' && x.terms === T.id && x.signer !== signer).map((x) => x.signer))]
      .map((s) => base(s, position, acts, env, T, params)).filter((r) => r.ok && env.anchor?.[r.assent.id] != null);
    const before = others.filter((r) => env.anchor[r.assent.id] < mine).length;
    const tied = others.filter((r) => env.anchor[r.assent.id] === mine).length;
    if (before >= count) return ans('not valid', 'BS-7', ['per clock']);
    if (before + tied >= count) return ans('not valid', 'BS-7', ['per clock']);
  }
  if ((env.tips_set_aside || []).some((t) => (b.assent.relies_on || []).includes(t))) q.push('disputed');
  const cls = known.includes(signer) ? 'known party' : 'unknown party';
  const rule = b.note ? 'BS-5' : 'BS-8';
  return ans('valid', rule, q, { class: cls, proof: [b.assent.id, b.assent.settlement].filter(Boolean), terms: T.id });
}

function takesNew(env, T, acts, params, count) {
  if (env.ending?.answer === 'valid') return ans('not valid', 'BS-9');
  if (params.until != null && env.clock_now > params.until) return ans('not valid', 'BS-9', ['per clock']);
  if (count != null) {
    const signers = [...new Set(Object.values(acts).filter((x) => x.type === 'Statement' && x.kind === 'assent' && x.terms === T.id).map((x) => x.signer))];
    const held = signers.filter((s) => filling(s, 1, acts, env, T, params, count, []).answer === 'valid').length;
    if (held >= count) return ans('not valid', 'BS-9', ['as shown']);
  }
  return ans('valid', 'BS-9', params.until != null ? ['as shown', 'per clock'] : ['as shown']);
}

function contest(q, acts, env, T, known) {
  const ct = acts[q.act];
  const who = ct.for || ct.signer;
  if (known.includes(who)) return ans('shown', '5.14.1');
  if (!env.cmip_held) return ans('unchecked', '5.14.1');
  const params = T.parties.find((p) => p.role)?.role.params || {};
  const count = params.holds === 'one' ? 1 : params.count;
  const f = filling(who, 1, acts, env, T, params, count, known);
  if (f.answer === 'valid') return ans('shown', '5.14.1');
  if (f.answer === 'unchecked') return ans('unchecked', '5.14.1');
  return ans('not shown', '5.14.1');
}

function endingDefault(env, T, known) {
  const knownParties = [...known, ...T.parties.filter((p) => p.agreement).map((p) => p.agreement)];
  const signed = env.ending_signed_by || [];
  if (knownParties.every((k) => signed.includes(k))) return ans('valid', '5.5.2(e)', ['by default', 'as shown']);
  return ans('not shown', '5.5.2(e)', ['by default']);
}

const same = (a, b) => [...a].sort().join('|') === [...b].sort().join('|');
let pass = 0;
for (const cs of V.cases) {
  const got = run(cs);
  const e = cs.expected;
  const ok = got.answer === e.answer && got.rule === e.rule && same(got.qualifiers, e.qualifiers || []) && (!e.class || got.class === e.class);
  if (ok) pass++;
  console.log(`${ok ? 'match   ' : 'MISMATCH'} ${cs.id.padEnd(30)} ${got.answer} (${got.rule}${got.qualifiers.length ? '; ' + got.qualifiers.join(', ') : ''}${got.class ? '; ' + got.class : ''})${ok ? '' : `  expected ${e.answer} (${e.rule}; ${(e.qualifiers || []).join(', ')})`}`);
}
console.log(`\n${pass} of ${V.cases.length} cases match.`);
process.exit(pass === V.cases.length ? 0 : 1);
