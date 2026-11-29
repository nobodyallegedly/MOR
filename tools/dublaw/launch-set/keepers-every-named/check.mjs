// Checker for "Keepers: every one named (cross verification), draft 1" (DubLaw, wave 4, session D). Author: Nobody, allegedly.
// It checks that the cMIP's text and its vectors agree: it applies the text's rules EV-R1 to EV-R11
// as code to each case and compares with the expected answer. It is NOT a verifier of the MOR core,
// reads no bytes (encoding 3's K9 key is open, its open item 15), and decides nothing.
// Built on Agreements draft 26 (tagged hash c60cc43f...), a draft, not a frozen core.
// Usage: node check.mjs [path to vectors/keepers-every-named.json]   No dependency.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] ?? resolve(here, '../../../../reports/dubsar/dublaw/wave-4/D/vectors/keepers-every-named.json');
const doc = JSON.parse(readFileSync(file, 'utf8'));
const SELF = doc.cmip;
const DEFAULT = 'the default of 5.8.3, by default';
const sorted = (a) => [...a].sort();

// EV-R2: this cMIP takes no parameters; with the socket empty, the default of 5.8.3.
function rule(beside) {
  if (!beside) return { all: true, names: DEFAULT };
  const p = beside.parameters ?? {};
  return Object.keys(p).length ? null : { all: true, names: SELF };
}

// EV-R1 (5.8.6) and E18: faults of the Terms themselves.
function termsFault(t) {
  const kp = t.keeper;
  if (kp && Array.isArray(kp.keepers) && kp.keepers.length === 0)
    return { answer: 'not an Agreements act', rule: 'section 4.4 case 1; encoding 3, E18', words: 'no answer (section 3.6)' };
  const keepers = kp?.keepers ?? [];
  const b = kp?.beside;
  if (b && b.cmip === SELF && keepers.length === 0)
    return { answer: 'invalid', rule: '5.8.6', names: SELF, words: 'the Terms do not supply what this cMIP declares it needs (a keeper)' };
  return null;
}

// EV-R3 to EV-R7, EV-R11: is this act at enough of the keepers named?
function atEnough(c, actId) {
  const keepers = c.terms.keeper?.keepers ?? [];
  const f = c.fetched?.[actId] ?? {};
  const copies = (c.elsewhere?.[actId] ?? []).map((r) => `copy at ${r}`);
  const held = keepers.filter((k) => f[k] === 'holds');
  const refused = keepers.filter((k) => f[k] === 'not held' || f[k] === 'wrong bytes'); // a wrong fingerprint, as KN-R7
  const unreached = keepers.filter((k) => f[k] === 'unreachable');
  if (c.verifier_lacks_cmip) return { answer: 'unchecked', rule: 'section 3.6; 5.8.3', names: SELF, words: 'the verifier lacks the cMIP' };
  const r = rule(c.terms.keeper?.beside);
  if (!r) return { answer: 'not valid', rule: 'EV-R2', names: SELF, words: 'parameters this cMIP does not take' };
  let answer;                                                   // EV-R3 to EV-R5: every keeper named
  if (refused.length) answer = 'not valid';
  else if (unreached.length) answer = 'unchecked';
  else answer = 'valid';
  const out = { answer, rule: '5.8.3', names: r.names, counted: sorted(held), not_holding: sorted(refused), unreached: sorted(unreached) };
  if (answer === 'not valid') { out.qualifier = 'as shown'; out.words = 'no act of the agreement (5.8.2)'; }
  out.evidence = sorted([...(answer === 'unchecked' ? c.bearing?.[actId] ?? [] : []), ...copies]);
  return out;
}

// EV-R8: an answer of absence, the verifier's, resting on this cMIP's parameters.
function absence(c, q) {
  const keepers = c.terms.keeper?.keepers ?? [];
  const reached = keepers.filter((k) => q.keepers[k] === 'reached');
  const unreached = keepers.filter((k) => q.keepers[k] === 'unreachable');
  const r = rule(c.terms.keeper?.beside) ?? { names: SELF };
  const open = keepers.every((k) => unreached.includes(k));     // none reached
  if (open) return { answer: 'unchecked', rule: 'EV-R8; 5.5.3; 5.8.3', names: r.names, unreached: sorted(unreached), words: 'the keepers not reached could alone hold an act that counts' };
  return { answer: 'not shown', rule: 'EV-R8; 5.5.3; section 3.6', names: r.names, qualifier: 'as shown', rests_on: sorted(reached), rests_on_count: reached.length, unreached: sorted(unreached) };
}

function answer(c) {
  const fault = termsFault(c.terms);
  if (fault) return fault;
  const q = c.question;
  if (q.ask === 'terms') return { answer: 'no fault under 5.8.6' };
  if (q.ask === 'at-enough') return atEnough(c, q.act);
  if (q.ask === 'absence') return absence(c, q);
  if (q.ask === 'fork') { // EV-R10, 5.7.2
    const a = q.acts.map((id) => atEnough(c, id).answer);
    if (a.includes('not valid')) return { answer: 'not shown', rule: '5.7.2; 5.8.2', words: 'no fork: an act not at the stated where makes no fork' };
    if (a.includes('unchecked')) return { answer: 'unchecked', rule: '5.7.2; 5.8.3', words: 'whether it is a tip is unchecked' };
    return { answer: 'fork', rule: '5.7.2', words: 'two acts of one signer name the same previous' };
  }
  if (q.ask === 'filling') { // EV-R9, 5.10.6
    const w = atEnough(c, q.act);
    const lit = (c.terms.keeper?.keepers ?? []).some((k) => c.fetched?.[q.act]?.[k] === 'unreachable') ? 'unchecked' : w.answer;
    if (w.answer === 'unchecked') return { ...w, rule: '5.10.6; 5.8.3', words: 'stays under its Terms for as long as their words say', literal_5_10_6: lit };
    if (w.answer === 'valid') return { ...w, words: 'the where answered; whether the filling stands is the spot cMIP\'s (K5)', literal_5_10_6: lit };
    return { ...w, literal_5_10_6: lit };
  }
  throw new Error(`unknown question ${q.ask}`);
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
let pass = 0;
for (const c of doc.cases) {
  const got = answer(c);
  const bad = Object.keys(c.expected).filter((k) => !same(got[k], c.expected[k]));
  if (!bad.length) pass++;
  console.log(`${bad.length ? 'MISMATCH' : 'match   '} ${c.id}  ${got.answer}${got.qualifier ? ` (${got.qualifier})` : ''}  [${got.rule ?? ''}]${bad.length ? `  differs on: ${bad.join(', ')} got ${JSON.stringify(got)}` : ''}`);
}
const words = [...new Set(doc.cases.map((c) => c.expected.answer))].sort();
console.log(`\n${pass} of ${doc.cases.length} cases match. Answer words covered: ${words.join(', ')}.`);
process.exit(pass === doc.cases.length ? 0 : 1);
