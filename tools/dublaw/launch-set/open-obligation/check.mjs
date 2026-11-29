// The open-obligation part, draft 1 (a part of a K1 cMIP's output): the vectors' checker.
// It checks that reports/dubsar/dublaw/wave-4/E/open-obligation-part-draft-1.md and its vectors agree.
// It is NOT a verifier of the core: it applies that text's rules (OO-1 to OO-9) as code, with the
// dissolution of 5.5.3 and a few grammar rules beneath (5.8.5, 5.8.6, 5.10.6, 5.12.3) as shortcuts.
// Built on Agreements draft 26, a draft, not a frozen core. Not to be used bare.
// Usage: node check.mjs [path to open-obligation.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dublaw/wave-4/E/vectors/open-obligation.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const ans = (answer, rule, qualifiers = [], ground) => ({ answer, rule, qualifiers, ground });

function applies(signer, acts, env, T) {
  const gives = T.body.params.gives || [];
  const timed = gives.some((g) => g.what === 'period' || g.what === 'until');
  if (timed && !T.clock) return ans('invalid', '5.8.6');
  if (env.keepers_unreachable) return ans('unchecked', '5.10.6');
  if (env.part_held === false) return ans('unchecked', '§6 K1');
  const f = env.k5?.[signer];
  if (!f || f.answer === 'unchecked') return ans('unchecked', 'OO-1');
  if (timed && env.clock_answers_held === false) return ans('unchecked', '5.8.5');
  const known = T.parties.filter((p) => p.signer).map((p) => p.signer);
  const assent = Object.values(acts).find((a) => a.type === 'Statement' && a.kind === 'assent' && a.signer === signer && a.terms === T.id);
  const tips = env.tips || [];
  const st = gives.map((g) => {
    switch (g.what) {
      case 'delivery': {
        const d = Object.values(acts).find((x) => x.type === 'stand-in: delivery' && known.includes(x.signer)
          && !tips.includes(x.id) && x.names.some((n) => n === assent?.id || n === assent?.settlement));
        return d ? { s: 'done', rule: 'OO-3', q: ['as shown'] } : { s: 'owed', rule: 'OO-3', q: ['as shown'] };
      }
      case 'period': {
        const start = env.anchor?.[assent?.id];
        if (start == null) return { s: 'owed', rule: 'OO-4', q: ['per clock'] };
        return env.clock_now < start + g.length ? { s: 'owed', rule: 'OO-4', q: ['per clock'] } : { s: 'done', rule: 'OO-4', q: ['per clock'] };
      }
      case 'until':
        return env.clock_now < g.point ? { s: 'owed', rule: 'OO-5', q: ['per clock'] } : { s: 'done', rule: 'OO-5', q: ['per clock'] };
      case 'owed_back': {
        const v = env.owed_back?.[signer];
        return { s: v === 'owed' ? 'owed' : v === 'repaid' ? 'done' : 'unchecked', rule: 'OO-6', q: [] };
      }
      case 'held':
        return { s: 'done', rule: 'OO-9', q: [] };
      default:
        return { s: 'unchecked', rule: 'OO-8', q: [] };
    }
  });
  const owed = st.find((x) => x.s === 'owed');
  if (owed) return ans('valid', owed.rule, owed.q);
  const un = st.find((x) => x.s === 'unchecked');
  if (un) return ans('unchecked', un.rule, un.q);
  return ans('not valid', 'OO-8', [...new Set(st.flatMap((x) => x.q))]);
}

function dissolved(acts, env, T) {
  if (env.ending?.answer !== 'valid') return ans('not shown', '5.5.3', [], 'not ended');
  for (const [signer, f] of Object.entries(env.k5 || {})) {
    if (f.answer === 'unchecked') return ans('not shown', '5.5.3', [], `${signer}: filling unchecked`);
    if (f.answer !== 'valid' || f.class === 'known party') continue; // OO-1
    const a = applies(signer, acts, env, T);
    if (a.answer !== 'not valid') return ans('not shown', '5.5.3', [], `${signer}: ${a.answer}`);
  }
  return ans('shown', '5.5.3', ['as shown'], `keepers: ${(env.keepers_asked || ['none named']).join(', ')}`);
}

function run(cs) {
  const env = { ...V.env_defaults, ...cs.env };
  const acts = Object.fromEntries(cs.acts.map((a) => [a.id, a]));
  const T = acts[cs.question.terms];
  return cs.question.ask === 'dissolved' ? dissolved(acts, env, T) : applies(cs.question.signer, acts, env, T);
}

const same = (a, b) => [...a].sort().join('|') === [...b].sort().join('|');
let pass = 0;
for (const cs of V.cases) {
  const got = run(cs);
  const e = cs.expected;
  const ok = got.answer === e.answer && got.rule === e.rule && same(got.qualifiers, e.qualifiers || []);
  if (ok) pass++;
  console.log(`${ok ? 'match   ' : 'MISMATCH'} ${cs.id.padEnd(28)} ${got.answer} (${got.rule}${got.qualifiers.length ? '; ' + got.qualifiers.join(', ') : ''})${got.ground ? ' — ' + got.ground : ''}${ok ? '' : `  expected ${e.answer} (${e.rule}; ${(e.qualifiers || []).join(', ')})`}`);
}
console.log(`\n${pass} of ${V.cases.length} cases match.`);
process.exit(pass === V.cases.length ? 0 : 1);
