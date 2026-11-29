// A power to assent, draft 1 (task K3, an entry of `powers` of sort `assent`): the vectors' checker.
// It checks that reports/dubsar/dublaw/wave-4/I/power-to-assent-draft-1.md and its vectors agree.
// It is NOT a verifier of the core: it applies that text's rules (PA-1 to PA-6) as code, with
// 5.6.1(b), 5.6.4, 5.10.7 and 5.13.3 beneath as shortcuts. It reads JSON, never bytes.
// Each "pointer" case is answered twice: on the lean of question 9 of questions-mor-lead.md (the
// vectors' "expect"), and as draft 26's 5.5.4 is written (the vectors' "as_written").
// Built on Agreements draft 26, a draft, not a frozen core. Agreements is not to be used bare.
// Usage: node check.mjs [path to power-to-assent.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dublaw/wave-4/I/vectors/power-to-assent.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const THIS = V.cmip;
const ans = (answer, rule, qualifiers = [], ground) => ({ answer, rule, qualifiers, ground });

function power(q, acts, env) {
  const A = acts[q.act];
  if (!A || A.type !== 'Statement' || A.kind !== 'assent' || !A.under || !A.for) return ans('not valid', 'PA-1', [], 'not an assent made for another under Terms');
  const prev = A.previous && acts[A.previous];
  if (prev && (prev.signer !== A.signer || (prev.terms ?? prev.id) !== A.terms)) return ans('invalid', '5.7.1', [], '`previous` names an act of another signer or agreement');
  if ((env.forks || []).includes(A.id)) return ans('fork', '5.7.2', ['as shown'], "a tip of a fork in the agent's line");
  const P = acts[A.under];
  if (!P) return ans('unchecked', '5.13.3', [], 'the Terms its `under` names are not held');
  const entry = (P.powers || []).find((e) => e.sort === 'assent' && e.cmip === THIS);
  if (!entry) return ans('not valid', '5.6.1(b)', [], 'those Terms give no power of sort assent under this cMIP');
  // Beneath: 5.6.1(b), 5.10.7, 5.6.4 (the grammar's, before this cMIP is asked).
  if (String(A.for).startsWith('root:')) return ans('not valid', 'PA-1', [], 'this power is for signers, not agreements');
  const signers = P.parties.filter((p) => p.signer).map((p) => p.signer);
  const pos = P.parties.findIndex((p) => p.signer === A.for);
  if (pos < 0) {
    if (env.holders_of_P?.includes(A.for)) return ans('not valid', '5.6.1(b)', [], 'a filling gives no power (5.10.7)');
    return ans('not valid', '5.6.1(b)', [], 'not a known party of the Terms that give the power');
  }
  if (!(env.p_assented ?? signers).includes(A.for)) return ans('not valid', '5.6.1(b)', [], 'those Terms carry no assent of the one `for` names');
  if (env.p_complete === false) return ans('not shown', '5.6.1(b)', [], 'the Terms that give the power are not shown complete');
  if (env.p_ended?.answer === 'valid') {
    if (env.p_ended.order === 'after') return ans('not valid', '5.6.4', ['as shown'], 'made after the ending of the agreement that gives the power');
    if (env.p_ended.order === 'none') return ans('not shown', '5.6.4', ['as shown'], 'no order shown against that ending');
  }
  // This cMIP's rules.
  const prm = entry.params || {};
  if (!(prm.agents || []).includes(A.signer)) return ans('not valid', 'PA-2', [], 'the signer is not one of the agents');
  if (prm.grantors && !prm.grantors.includes(pos)) return ans('not valid', 'PA-3', [], 'the power does not reach this grantor');
  const T = acts[A.terms];
  if (!T) return ans('unchecked', 'PA-4', [], 'the Terms the assent names are not held');
  const pointers = prm.pointers ?? 'none';
  for (const root of T.closing_pointer || []) {
    let reached;
    if (pointers === 'any') reached = root !== P.id;
    else if (Array.isArray(pointers)) reached = pointers.includes(root);
    else reached = false;
    if (!reached) return ans('not valid', 'PA-5', [], { pointer: root });
  }
  return ans('valid', 'PA-6', [], { grantor: A.for, agent: A.signer });
}

function pointer(q, acts, env) {
  const r = power(q, acts, env);
  const T = acts[acts[q.act]?.terms];
  if (r.answer !== 'valid') {
    const s = r.answer === 'unchecked' ? 'unchecked' : 'not shown';
    return { lean: ans(s, r.rule, r.qualifiers, r.ground), as_written: ans(s, r.rule, r.qualifiers, r.ground) };
  }
  if (!(T.closing_pointer || []).includes(q.pointer)) {
    const n = ans('not shown', '5.5.4', [], 'those Terms carry no such pointer');
    return { lean: n, as_written: n };
  }
  return {
    lean: ans('shown', 'PA-6', [], { signs_for: acts[q.act].for, pointer: q.pointer }),
    as_written: ans('not shown', '5.5.4', [], "counted in its signer's name, which 5.6.3 never counts it in"),
  };
}

function same(exp, got) {
  if (!exp) return true;
  if (exp.answer !== got.answer || exp.rule !== got.rule) return false;
  if (exp.qualifiers && [...exp.qualifiers].sort().join('|') !== [...got.qualifiers].sort().join('|')) return false;
  if (exp.ground && typeof exp.ground === 'object') {
    for (const k of Object.keys(exp.ground)) if (exp.ground[k] !== got.ground?.[k]) return false;
  }
  return true;
}
const show = (g) => `${g.answer} (${g.rule}${g.qualifiers.length ? '; ' + g.qualifiers.join(', ') : ''})`;

let ok = 0;
const fails = [];
for (const c of V.cases) {
  const acts = Object.fromEntries(c.acts.map((a) => [a.id, a]));
  const env = { ...V.env_defaults, ...(c.env || {}) };
  let m;
  let line;
  if (c.question.ask === 'pointer') {
    const g = pointer(c.question, acts, env);
    m = same(c.expect, g.lean) && same(c.as_written, g.as_written);
    line = `${show(g.lean)}; as written: ${show(g.as_written)}`;
  } else {
    const g = power(c.question, acts, env);
    m = same(c.expect, g);
    line = `${show(g)} ${typeof g.ground === 'object' ? JSON.stringify(g.ground) : g.ground || ''}`;
  }
  if (m) ok++; else fails.push(c.id);
  console.log(`${m ? 'ok  ' : 'FAIL'} ${c.id}: ${line}`);
}
console.log(`\n${ok} of ${V.cases.length} cases match.${fails.length ? ' Mismatches: ' + fails.join(', ') : ''}`);
process.exit(fails.length ? 1 : 0);
