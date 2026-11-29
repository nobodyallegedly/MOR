// A judge, draft 1 (task K3, an entry of `powers` whose sort is a decision's K7 kind): the vectors' checker.
// It checks that reports/dubsar/dublaw/wave-4/I/judge-draft-1.md and its vectors agree.
// It is NOT a verifier of the core: it applies that text's rules (J-0 to J-10) as code, with
// 5.1.2, 5.6.4, 5.7.2, 5.8.5, 5.8.6, 5.10.7, 5.13.3 and 5.14.1 beneath as shortcuts. It reads JSON, never bytes.
// Built on Agreements draft 26, a draft, not a frozen core. Agreements is not to be used bare.
// Usage: node check.mjs [path to judge.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dublaw/wave-4/I/vectors/judge.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const THIS = V.cmip;
const ans = (answer, rule, qualifiers = [], ground) => ({ answer, rule, qualifiers, ground });

const entryOf = (T, kind) => (T.powers || []).find((e) => e.sort === kind && e.cmip === THIS);
const outOfForm = (prm) => !Array.isArray(prm.chain) || prm.chain.length === 0
  || prm.chain.some((l) => !l.judge || !(l.within > 0)) || !Array.isArray(prm.outcomes) || prm.outcomes.length === 0;
const authorsOf = (T) => [...new Set([T.parties.findIndex((p) => p.signer === T.signer), ...(T.authors || [])])];

// 5.14.1: does the contest count as an act of the agreement?
function standing(C, T, env) {
  const who = C.for || C.signer;
  if (T.parties.some((p) => p.signer === who)) return 'yes';
  const f = env.k5?.[who];
  if (f?.answer === 'valid') return 'yes';
  if (f?.answer === 'unchecked') return 'unchecked';
  return 'no';
}

// J-1, J-2, J-4, J-5, J-6: what a decision must be, whatever its turn.
function form(D, T, acts, env, prm) {
  if (D.for !== T.id || D.under !== T.id || !Array.isArray(D.relies_on) || D.relies_on.length !== 1) return ans('not valid', 'J-1', [], 'not a decision made for the agreement under its Terms, naming one contest');
  const C = acts[D.relies_on[0]];
  if (!C) return ans('unchecked', 'J-2', [], 'the contest it names is not held (5.13.3)');
  if (C.type !== 'Statement' || C.kind !== 'contest' || C.terms !== T.id) return ans('not valid', 'J-1', [], 'what it names is no contest within these Terms');
  const s = standing(C, T, env);
  if (s === 'unchecked') return ans('unchecked', 'J-2', [], "the contest's standing is unchecked (5.14.1)");
  if (s === 'no') return ans('not valid', 'J-2', [], 'no matter: the contest is not an act of the agreement (5.14.1)');
  if (D.signer === C.signer) return ans('not valid', 'J-4', [], 'a judge does not decide its own contest');
  const o = D.content?.outcome;
  if (o !== 'declined') {
    if (!prm.outcomes.includes(o)) return ans('not valid', 'J-5', [], 'an outcome the parameters do not give');
    const fav = D.content?.favours;
    if (!Number.isInteger(fav) || fav < 0 || fav >= T.parties.length) return ans('not valid', 'J-5', [], 'it favours no party of these Terms');
    if (D.content?.grounds === 'words_unclear' && authorsOf(T).includes(fav)) return ans('not valid', 'J-6', [], 'the words are unclear: the authors bear it');
  }
  return null;
}

// J-3, J-8, J-9: whose turn, from when to when, per clock.
function schedule(C, T, acts, env, prm) {
  const s0 = env.anchor?.[C.id];
  if (s0 == null) return null;
  const turns = [];
  let start = s0;
  prm.chain.forEach((link, i) => {
    const last = start + link.within;
    const declines = Object.values(acts).filter((d) => d.kind === T.powers.find((e) => e.cmip === THIS).sort
      && d.signer === link.judge && d.relies_on?.[0] === C.id && d.content?.outcome === 'declined'
      && env.anchor?.[d.id] != null && env.anchor[d.id] >= start && env.anchor[d.id] < last
      && !form(d, T, acts, env, prm)).map((d) => env.anchor[d.id]);
    const end = declines.length ? Math.min(...declines) : last;
    turns.push({ i, judge: link.judge, start, last, end });
    start = end;
  });
  return turns;
}

function decision(q, acts, env) {
  const D = acts[q.act];
  const T = acts[D.terms];
  const entry = entryOf(T, D.kind);
  if (!entry) return ans('not valid', '5.6.1(b)', [], 'these Terms give no power for this kind under this cMIP');
  if (!(env.kinds_held || []).includes(D.kind)) return ans('unchecked', '§3.6', [], "the decision kind's K7 cMIP is not held");
  const prm = entry.params || {};
  if (outOfForm(prm)) return ans('not valid', 'J-0', [], 'parameters out of form');
  if (!T.clock) return ans('invalid', '5.8.6');
  if (env.clock_answers_held === false) return ans('unchecked', '5.8.5');
  if ((env.forks || []).includes(D.id)) return ans('fork', '5.7.2', ['as shown']);
  if (env.ended?.after?.includes(D.id)) return ans('not valid', '5.6.4', ['as shown'], 'made after the ending');
  if (env.ended?.none?.includes(D.id)) return ans('not shown', '5.6.4', ['as shown'], 'no order shown against the ending');
  const f = form(D, T, acts, env, prm);
  if (f) return f;
  const C = acts[D.relies_on[0]];
  const turns = schedule(C, T, acts, env, prm);
  if (!turns) return ans('not valid', 'J-3', ['per clock'], 'the contest is not anchored: no period has started');
  const a = env.anchor?.[D.id];
  if (a == null) return ans('not valid', 'J-3', ['per clock'], 'not anchored: its place against the period is not shown');
  const declined = D.content.outcome === 'declined';
  const turn = turns.find((t) => t.judge === D.signer && a >= t.start && a < (declined ? t.last : t.end));
  if (!turn) return ans('not valid', 'J-3', ['per clock'], "not this judge's turn");
  if (declined) return ans('valid', 'J-9', ['per clock'], { declined_by: D.signer, at: a });
  // J-7: one decision per matter.
  const earlier = Object.values(acts).filter((x) => x.id !== D.id && x.kind === D.kind && x.relies_on?.[0] === C.id
    && x.content?.outcome !== 'declined' && env.anchor?.[x.id] != null && env.anchor[x.id] < a
    && !form(x, T, acts, env, prm)
    && turns.some((t) => t.judge === x.signer && env.anchor[x.id] >= t.start && env.anchor[x.id] < t.end));
  if (earlier.length) return ans('not valid', 'J-7', ['per clock'], { already: earlier[0].id });
  return ans('valid', 'J-3', ['per clock'], { judge: D.signer, outcome: D.content.outcome, favours: D.content.favours });
}

function matter(q, acts, env) {
  const C = acts[q.contest];
  const T = acts[C.terms];
  const entry = (T.powers || []).find((e) => e.cmip === THIS);
  if (!entry) return ans('not shown', '5.14.1', [], 'these Terms name no judge');
  const prm = entry.params || {};
  if (outOfForm(prm)) return ans('not shown', 'J-0', [], 'parameters out of form');
  if (!T.clock) return ans('invalid', '5.8.6');
  if (env.clock_answers_held === false) return ans('unchecked', '5.8.5');
  const s = standing(C, T, env);
  if (s === 'unchecked') return ans('unchecked', '5.14.1');
  if (s === 'no') return ans('not shown', '5.14.1', [], 'not an act of the agreement');
  const turns = schedule(C, T, acts, env, prm);
  if (!turns) return ans('not shown', 'J-8', ['per clock'], 'the contest is not anchored: no period has started');
  const valid = Object.values(acts).filter((d) => d.kind === entry.sort && d.relies_on?.[0] === C.id)
    .map((d) => ({ d, r: decision({ act: d.id }, acts, env) }))
    .filter((x) => x.r.answer === 'valid' && x.r.rule === 'J-3');
  if (valid.length) return ans('shown', 'J-7', ['per clock'], { decided_by: valid[0].d.id, outcome: valid[0].r.ground.outcome });
  const now = env.clock_now;
  const cur = turns.find((t) => now >= t.start && now < t.end);
  if (cur) return ans('not shown', 'J-8', ['per clock'], { pending_with: cur.judge, until: cur.end });
  return ans('not shown', 'J-8', ['per clock'], { silent: true, since: turns[turns.length - 1].end });
}

function reaches(q, acts, env) {
  const r = decision({ act: q.act }, acts, env);
  if (r.answer !== 'valid' || r.rule !== 'J-3') return ans('not valid', r.rule, r.qualifiers, 'no decision to reach anyone');
  const D = acts[q.act];
  const T = acts[D.terms];
  if (T.parties.some((p) => p.signer === q.signer)) return ans('valid', 'J-10', [], "counts in the agreement's name, toward its known parties (5.1.2)");
  return ans('not valid', '5.10.7', [], "a filling has what its Terms give; no power reaches its holder but one they gave");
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
  const fn = { decision, matter, reaches }[c.question.ask];
  const got = fn(c.question, acts, env);
  const m = same(c.expect, got);
  if (m) ok++; else fails.push(c.id);
  const g = typeof got.ground === 'object' ? JSON.stringify(got.ground) : (got.ground || '');
  console.log(`${m ? 'ok  ' : 'FAIL'} ${c.id}: ${got.answer} (${got.rule}${got.qualifiers.length ? '; ' + got.qualifiers.join(', ') : ''}) ${g}`);
}
console.log(`\n${ok} of ${V.cases.length} cases match.${fails.length ? ' Mismatches: ' + fails.join(', ') : ''}`);
process.exit(fails.length ? 1 : 0);
