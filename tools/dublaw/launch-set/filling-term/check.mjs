// What a filling gave, draft 1 (a part of a K1 cMIP's output): the vectors' checker.
// It checks that reports/dubsar/dublaw/wave-4/I/filling-term-draft-1.md and its vectors agree.
// It is NOT a verifier of the core: it applies that text's rules (FT-1 to FT-8) as code, with a few
// grammar rules beneath (5.8.5, 5.8.6, 5.10.6) as shortcuts. It reads JSON, never bytes.
// Built on Agreements draft 26, a draft, not a frozen core. Agreements is not to be used bare.
// Usage: node check.mjs [path to filling-term.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dublaw/wave-4/I/vectors/filling-term.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const ans = (answer, rule, qualifiers = [], ground) => ({ answer, rule, qualifiers, ground });

function term(q, acts, env) {
  const T = acts[q.terms];
  const p = T.body.params || {};
  const gives = p.gives || [];
  const conds = p.conditions || [];
  const g = gives[q.entry];
  const timed = gives.some((x) => x.what === 'period' || x.what === 'until') || conds.length > 0;
  // Beneath: the grammar's, before this part is asked.
  if (timed && !T.clock) return ans('invalid', '5.8.6');
  if (T.clock && env.terms_anchored === false) return ans('not shown', '5.8.5', [], 'not yet anchored');
  if (env.keepers_unreachable) return ans('unchecked', '5.10.6');
  if (env.part_held === false) return ans('unchecked', '§6 K1');
  // FT-1: only a filling K5 answers valid, of class unknown party.
  const f = env.k5?.[q.signer];
  if (!f || f.answer === 'unchecked') return ans('unchecked', 'FT-1');
  if (f.answer === 'not valid') return ans('not valid', 'FT-1', [], 'no filling');
  if (f.class === 'known party') return ans('not valid', 'FT-1', [], "a known party's filling: the known parties' rules apply (§3.2)");
  if (!g) return ans('not valid', 'FT-1', [], 'no such entry');
  const needsClock = g.what === 'period' || g.what === 'until' || conds.length > 0;
  if (needsClock && env.clock_answers_held === false) return ans('unchecked', '5.8.5');
  // FT-2: the Terms the proof names, and nothing else (later Terms, pointers, endings are never read).
  const assent = Object.values(acts).find((a) => a.type === 'Statement' && a.kind === 'assent'
    && a.signer === q.signer && a.terms === T.id && !a.for && !a.under);
  // FT-3: the start, the anchoring of the purchase.
  const from = p.from || 'assent';
  if (from === 'settlement' && !assent?.settlement) return ans('not valid', 'FT-3', [], 'parameters out of form: no settlement to start from');
  const startAct = from === 'assent' ? assent?.id : assent.settlement;
  const start = env.anchor?.[startAct];
  // FT-7: a withdrawal the spot set up, by the holder's own act, within its window.
  if (g.what !== 'owed_back') {
    for (const c of conds.filter((x) => x.what === 'withdrawal')) {
      const ws = Object.values(acts).filter((w) => w.type === 'Statement' && w.kind === c.kind
        && w.terms === T.id && w.signer === q.signer && !w.for && !w.under);
      if (ws.length && !(env.kinds_held || []).includes(c.kind)) return ans('unchecked', 'FT-7');
      for (const w of ws) {
        const wa = env.anchor?.[w.id];
        if (wa != null && start != null && wa <= start + c.within && wa <= env.clock_now) {
          return ans('not valid', 'FT-7', ['per clock'], { withdrawn_by: w.id, at: wa });
        }
      }
    }
  }
  switch (g.what) {
    case 'period': {
      if (start == null) return ans('valid', 'FT-4', ['per clock'], 'start not anchored: its end is not shown');
      const end = start + g.length;
      return ans(env.clock_now < end ? 'valid' : 'not valid', 'FT-4', ['per clock'], { start, end });
    }
    case 'until':
      return ans(env.clock_now < g.point ? 'valid' : 'not valid', 'FT-5', ['per clock'], { start: start ?? null, end: g.point });
    case 'delivery':
    case 'held':
    case 'owed_back':
      return ans('valid', 'FT-6', [], 'no term in time');
    default:
      return ans('not valid', 'FT-1', [], 'no such entry');
  }
}

function same(exp, got) {
  if (exp.answer !== got.answer || exp.rule !== got.rule) return false;
  if (exp.qualifiers && [...exp.qualifiers].sort().join('|') !== [...got.qualifiers].sort().join('|')) return false;
  if (exp.ground && typeof exp.ground === 'object') {
    for (const k of Object.keys(exp.ground)) if (exp.ground[k] !== got.ground?.[k]) return false;
  }
  return true;
}

let ok = 0;
const fails = [];
for (const c of V.cases) {
  const acts = Object.fromEntries(c.acts.map((a) => [a.id, a]));
  const env = { ...V.env_defaults, ...(c.env || {}) };
  const got = term(c.question, acts, env);
  const m = same(c.expect, got);
  if (m) ok++; else fails.push(c.id);
  const g = typeof got.ground === 'object' ? JSON.stringify(got.ground) : (got.ground || '');
  console.log(`${m ? 'ok  ' : 'FAIL'} ${c.id}: ${got.answer} (${got.rule}${got.qualifiers.length ? '; ' + got.qualifiers.join(', ') : ''}) ${g}`);
}
console.log(`\n${ok} of ${V.cases.length} cases match.${fails.length ? ' Mismatches: ' + fails.join(', ') : ''}`);
process.exit(fails.length ? 1 : 0);
