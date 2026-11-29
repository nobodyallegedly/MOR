#!/usr/bin/env node
// Checker for "The ending by clock, draft 1" (DubLaw wave 4, session C).
// NOT a verifier of the core. It checks only that the cMIP's text and its vectors agree:
// it reads the vectors, applies the cMIP's rules (EC-1 to EC-9) as code, and prints each
// case's answer and whether it matches the expected one. The answers of other tasks
// (K2, K3, K9, forks, the clock's layer) are given to it as inputs in each case, as
// stand-ins; it computes none of them. Built on Agreements draft 26 (tagged hash
// c60cc43f...), a draft, not a frozen core. No dependency. Usage:
//   node check.js [path/to/ending-by-clock.json]
'use strict';
const fs = require('fs');
const path = require('path');

const CMIP = 'cmip:test-ending-by-clock-draft-1';
const file = process.argv[2] ||
  path.join(__dirname, '../../../../reports/dubsar/dublaw/wave-4/C/vectors/ending-by-clock.json');

const ans = (answer, rule, reason, qualifiers = [], extra = {}) =>
  Object.assign({ answer, rule, reason, qualifiers: qualifiers.slice().sort() }, extra);

// The stand-in clock (stand-ins/clock-and-anchoring.md): one point per act per clock;
// two records giving different points for one act on one clock contradict.
function anchorOf(g, act, clock) {
  const pts = [...new Set((g.clock.anchorings || []).filter(a => a.act === act && a.clock === clock).map(a => a.point))];
  if (pts.length > 1) return { contradicts: true };
  return pts.length ? { point: pts[0] } : null;
}

// In whose name a Statement counts, for this cMIP (EC-6): a party named as a signer, at an
// allowed position, in its own name; or for one under a power whose K3 answer is given valid.
function countedName(T, act, allowed, g) {
  let name = act.signer;
  if (act.for) {
    if (!(g.power_valid || []).includes(act.id)) return { no: 'for/under: no power answered valid (5.6.1(b))' };
    name = act.for;
  }
  const pos = T.parties.findIndex(p => p.signer === name);
  if (pos < 0) return { no: 'not a known party: a filling holder or a stranger has no say in the ending (5.10.6, 5.6.1(c))' };
  if (allowed !== 'known_parties' && !allowed.includes(pos)) return { no: 'party not among those the parameters name' };
  return { name, pos };
}

function evaluate(c, clockOverride) {
  const g = c.given;
  const acts = Object.fromEntries(c.acts.map(a => [a.id, a]));
  const T = acts[g.root];
  if (!g.verifier_holds_cmip) return ans('unchecked', '5.5.2(g)', 'verifier lacks the cMIP');
  const cond = T.condition;
  if (!cond || cond.cmip !== CMIP) return ans('unchecked', '5.5.2(g)', 'condition names another cMIP');
  const p = cond.params || {};
  // EC-1, EC-2: the need for a clock (5.8.6, case 8).
  if (!T.clock) return ans('invalid', '5.8.6; §4.4 case 8', T.keeper ? 'a keeper is not a clock' : 'no clock stated');
  if (p.clock && p.clock !== T.clock) return ans('invalid', '5.8.6; §4.4 case 8', 'another clock than theirs');
  // EC-3: parameters it cannot read.
  const int = v => Number.isInteger(v) && v >= 0;
  const okShape =
    (p.shape === 'fixed_point' && int(p.point)) ||
    (p.shape === 'notice' && int(p.period) && typeof p.notice_kind === 'string' &&
      (p.notice_by === 'known_parties' || Array.isArray(p.notice_by))) ||
    (p.shape === 'minimum_term' && int(p.point) && typeof p.ending_kind === 'string' && p.after &&
      (p.after.who === 'known_parties' || Array.isArray(p.after.who)) &&
      (p.after.k === undefined || (int(p.after.k) && p.after.k > 0)));
  if (!okShape) return ans('not valid', 'EC-3', 'parameters unreadable');
  const clock = clockOverride || T.clock;
  // EC-4: the clock's answers (5.8.5).
  if (!g.clock || !g.clock.answered) return ans('unchecked', '5.8.5; §3.6', 'no answer of the clock');
  const ta = anchorOf(g, T.id, T.clock);
  if (ta && ta.contradicts) return ans('unchecked', '5.8.5', 'anchorings contradict');
  if (!ta) return ans('not shown', '5.8.5', 'not yet anchored');
  const now = g.clock.now;
  const where = g.where || {};
  const keepers = (where.keepers || []).slice().sort();
  const asShown = (answer, rule, reason, extra = {}) =>
    ans(answer, rule, reason, ['as shown', 'per clock'], Object.assign({ keepers }, extra));
  const notes = [];

  if (p.shape === 'fixed_point') {
    return now >= p.point ? ans('valid', 'EC-7; 5.5.2(d)', 'point reached', ['per clock'])
                          : ans('not valid', 'EC-7; 5.5.2(c)', 'point not reached', ['per clock']);
  }

  // EC-5: which acts it reads (5.8.2, 5.8.3, 5.12.3).
  const kindWanted = p.shape === 'notice' ? p.notice_kind : p.ending_kind;
  const readable = a => {
    if ((g.stopped || []).includes(a.id)) { notes.push(a.id + ': left out, a tip of a standing fork (5.12.3)'); return false; }
    if ((where.absent || []).includes(a.id)) { notes.push(a.id + ': left out, not at the stated where (5.8.2)'); return false; }
    return true;
  };
  const unreachable = a => (where.unreachable || []).includes(a.id);

  if (p.shape === 'notice') {
    const cands = c.acts.filter(a => a.type === 'Statement' && a.terms === T.id && a.kind === p.notice_kind);
    if (cands.some(unreachable)) return ans('unchecked', '5.8.3', 'a keeper cannot be reached');
    let start = null;
    for (const n of cands.filter(readable)) {
      const who = countedName(T, n, p.notice_by, g);
      if (who.no) { notes.push(n.id + ': ' + who.no); continue; }
      const na = anchorOf(g, n.id, clock);
      if (na && na.contradicts) return ans('unchecked', '5.8.5', 'anchorings contradict');
      if (!na) { notes.push(n.id + ': not shown as anchored: not yet anchored (5.8.5)'); continue; }
      const s = Math.max(na.point, ta.point); // EC-6(b): from the later of the two
      if (start === null || s < start) start = s;
    }
    if (start === null) return asShown('not valid', 'EC-6; 5.5.2(c)', 'no notice anchored', { notes });
    return now >= start + p.period ? asShown('valid', 'EC-6; 5.5.2(d)', 'period passed', { notes })
                                   : asShown('not valid', 'EC-6; 5.5.2(c)', 'period not passed', { notes });
  }

  // minimum_term (EC-8): sets of acts that would end it.
  const sets = [];
  const ending = c.acts.filter(a => a.type === 'Statement' && a.terms === T.id && a.kind === p.ending_kind);
  if (ending.length) sets.push({ id: 'statements of ' + p.ending_kind, acts: ending });
  for (const X of c.acts.filter(a => a.type === 'Terms' && (a.closing_pointer || []).includes(T.id))) {
    if (!(g.complete || []).includes(X.id)) { notes.push(X.id + ': closing pointer counts once its Terms are complete (5.5.4)'); continue; }
    const assents = c.acts.filter(a => a.type === 'Statement' && a.terms === X.id && a.kind === 'assent');
    sets.push({ id: 'closing pointer in ' + X.id, acts: [Object.assign({}, X, { signer: X.signer })].concat(assents) });
  }
  if (sets.some(s => s.acts.some(unreachable))) return ans('unchecked', '5.8.3', 'a keeper cannot be reached');
  const who = p.after.who;
  const pool = who === 'known_parties'
    ? T.parties.map((q, i) => (q.signer ? i : -1)).filter(i => i >= 0) : who;
  const need = p.after.k === undefined ? pool.length : p.after.k;
  let before = false, unanchored = false;
  const met = [];
  for (const s of sets) {
    const ok = new Set();
    for (const a of s.acts.filter(readable)) {
      const w = countedName(T, a, pool, g);
      if (w.no) { notes.push(a.id + ': ' + w.no); continue; }
      const aa = anchorOf(g, a.id, clock);
      if (aa && aa.contradicts) return ans('unchecked', '5.8.5', 'anchorings contradict');
      if (!aa) { unanchored = true; notes.push(a.id + ': not shown as after the point: not yet anchored (5.8.5)'); continue; }
      if (aa.point < p.point) { before = true; notes.push(a.id + ': anchored before the point'); continue; }
      ok.add(w.pos);
    }
    if (ok.size >= need) met.push(s);
  }
  if (met.length > 1) {
    const ids = met.map(s => s.acts.map(a => a.id));
    const ordered = (g.shown_after || []).some(([l, e]) =>
      ids.some((A, i) => ids.some((B, j) => i !== j && A.includes(l) && B.includes(e))));
    if (!ordered) return ans('fork', '5.5.5', 'two endings, neither shown after the other', [], { notes });
  }
  if (met.length) return asShown('valid', 'EC-8; 5.5.2(d)', 'signatures after the point', { notes });
  const reason = before ? 'ending anchored before the point' : unanchored ? 'ending not yet anchored' : 'signatures lacking';
  return asShown('not valid', 'EC-8; 5.5.2(c)', reason, { notes });
}

function same(e, got) {
  const q = x => JSON.stringify((x || []).slice().sort());
  if (e.answer !== got.answer || e.rule !== got.rule || e.reason !== got.reason) return false;
  if (q(e.qualifiers) !== q(got.qualifiers)) return false;
  if (e.keepers && q(e.keepers) !== q(got.keepers)) return false;
  return true;
}

const v = JSON.parse(fs.readFileSync(file, 'utf8'));
let pass = 0, fail = 0;
const words = new Set(), rules = new Set();
for (const c of v.cases) {
  const got = evaluate(c);
  let ok = same(c.expected, got);
  if (c.expected.readers_answer) {
    const r = evaluate(c, c.given.reader_clock);
    ok = ok && r.answer === c.expected.readers_answer.answer;
    got.readers_answer = r.answer + ' (per anchoring ' + c.given.reader_clock + ', the reader\'s, not the Terms\')';
  }
  ok ? pass++ : fail++;
  words.add(got.answer); (c.rules || []).forEach(r => rules.add(r));
  console.log(`${ok ? 'MATCH   ' : 'MISMATCH'} ${c.id}  ${got.answer} [${got.qualifiers.join(', ')}] ${got.rule}: ${got.reason}` +
    (got.readers_answer ? `; reader: ${got.readers_answer}` : ''));
  if (!ok) console.log('         expected: ' + JSON.stringify(c.expected));
}
console.log(`\n${v.cases.length} cases, ${pass} match, ${fail} mismatch.`);
console.log('answer words given: ' + [...words].sort().join(', '));
console.log('rules covered: ' + [...rules].sort().join(', '));
process.exit(fail ? 1 : 0);
