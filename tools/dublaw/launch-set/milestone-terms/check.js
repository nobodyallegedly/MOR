#!/usr/bin/env node
// Checker for "The milestone terms, draft 1" (DubLaw wave 4, session C).
// NOT a verifier of the core. It checks only that the cMIP's text and its vectors agree:
// it reads the vectors, applies the cMIP's rules (MT-1 to MT-9) as code, and prints each
// case's answer and whether it matches the expected one. The answers of other tasks
// (K3, K9, forks, the clock's layer) are given to it as inputs in each case, as stand-ins;
// it computes none of them. Built on Agreements draft 26 (tagged hash c60cc43f...), a
// draft, not a frozen core. No dependency. Usage:
//   node check.js [path/to/milestone-terms.json]
'use strict';
const fs = require('fs');
const path = require('path');

const CMIP = 'cmip:test-milestone-terms-draft-1';
const file = process.argv[2] ||
  path.join(__dirname, '../../../../reports/dubsar/dublaw/wave-4/C/vectors/milestone-terms.json');

const ans = (answer, rule, reason, qualifiers = [], extra = {}) =>
  Object.assign({ answer, rule, reason, qualifiers: qualifiers.slice().sort() }, extra);

// The stand-in clock (stand-ins/clock-and-anchoring.md).
function anchorOf(g, act, clock) {
  const pts = [...new Set((g.clock.anchorings || []).filter(a => a.act === act && a.clock === clock).map(a => a.point))];
  if (pts.length > 1) return { contradicts: true };
  return pts.length ? { point: pts[0] } : null;
}

function evaluate(c, clockOverride) {
  const g = c.given;
  const acts = Object.fromEntries(c.acts.map(a => [a.id, a]));
  const T = acts[g.root];
  // MT-9: where the verifier lacks the cMIP (§6, opening; §3.6).
  if (!g.verifier_holds_cmip) return ans('unchecked', '§6; §3.6', 'verifier lacks the cMIP');
  const sock = T.body; // the lean of MT-0: a part of K1's output, the cMIP in `body`'s socket
  if (!sock || sock.cmip !== CMIP) return ans('unchecked', '§6; §3.6', 'body names another cMIP');
  const p = sock.params || {};
  // MT-1, MT-2: the need for a clock (5.8.6).
  if (!T.clock) return ans('invalid', '5.8.6; §4.4 case 8', T.keeper ? 'a keeper is not a clock' : 'no clock stated');
  if (p.clock && p.clock !== T.clock) return ans('invalid', '5.8.6; §4.4 case 8', 'another clock than theirs');
  // MT-3: parameters it cannot read.
  const int = v => Number.isInteger(v) && v >= 0;
  if (!(int(p.deadline) && typeof p.delivery_kind === 'string' && Array.isArray(p.by) && p.by.every(int)))
    return ans('not valid', 'MT-3', 'parameters unreadable');
  const clock = clockOverride || T.clock;
  // MT-4: the clock's answers, provisional Terms (5.8.5).
  if (!g.clock || !g.clock.answered) return ans('unchecked', '5.8.5; §3.6', 'no answer of the clock');
  const ta = anchorOf(g, T.id, T.clock);
  if (ta && ta.contradicts) return ans('unchecked', '5.8.5', 'anchorings contradict');
  if (!ta) return ans('not shown', '5.8.5', 'not yet anchored');
  const where = g.where || {};
  const keepers = (where.keepers || []).slice().sort();
  const notes = [];
  // MT-5: which deliveries it reads.
  const cands = c.acts.filter(a => a.type === 'Statement' && a.terms === T.id && a.kind === p.delivery_kind);
  if (cands.some(a => (where.unreachable || []).includes(a.id))) return ans('unchecked', '5.8.3', 'a keeper cannot be reached');
  let met = false;
  for (const d of cands) {
    if ((g.stopped || []).includes(d.id)) { notes.push(d.id + ': left out, a tip of a standing fork (5.12.3)'); continue; }
    if ((where.absent || []).includes(d.id)) { notes.push(d.id + ': left out, not at the stated where (5.8.2)'); continue; }
    let name = d.signer;
    if (d.for) { if (!(g.power_valid || []).includes(d.id)) { notes.push(d.id + ': for/under, no power answered valid (5.6.1(b))'); continue; } name = d.for; }
    const pos = T.parties.findIndex(q => q.signer === name);
    if (pos < 0 || !p.by.includes(pos)) { notes.push(d.id + ': not in the name of a party the parameters name'); continue; }
    const da = anchorOf(g, d.id, clock);
    if (da && da.contradicts) return ans('unchecked', '5.8.5', 'anchorings contradict');
    if (!da) { notes.push(d.id + ': not shown as before the deadline: not yet anchored (5.8.5)'); continue; }
    if (da.point > p.deadline) { notes.push(d.id + ': anchored after the deadline'); continue; }
    met = true;
  }
  // MT-6, MT-7, MT-8.
  if (met) return ans('valid', 'MT-6', 'met', ['per clock'], { label: 'met', notes });
  if (g.clock.now > p.deadline)
    return ans('not valid', 'MT-7; 5.5.3', 'missed', ['as shown', 'per clock'], { label: 'missed', keepers, notes });
  return ans('not shown', 'MT-8', 'deadline not passed', ['per clock'], { label: 'unknown', notes });
}

function same(e, got) {
  const q = x => JSON.stringify((x || []).slice().sort());
  if (e.answer !== got.answer || e.rule !== got.rule || e.reason !== got.reason) return false;
  if (q(e.qualifiers) !== q(got.qualifiers)) return false;
  if (e.keepers && q(e.keepers) !== q(got.keepers)) return false;
  if (e.label && e.label !== got.label) return false;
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
  console.log(`${ok ? 'MATCH   ' : 'MISMATCH'} ${c.id}  ${got.answer}${got.label ? ' (' + got.label + ')' : ''} [${got.qualifiers.join(', ')}] ${got.rule}: ${got.reason}` +
    (got.readers_answer ? `; reader: ${got.readers_answer}` : ''));
  if (!ok) console.log('         expected: ' + JSON.stringify(c.expected));
}
console.log(`\n${v.cases.length} cases, ${pass} match, ${fail} mismatch.`);
console.log('answer words given: ' + [...words].sort().join(', '));
console.log('rules covered: ' + [...rules].sort().join(', '));
process.exit(fail ? 1 : 0);
