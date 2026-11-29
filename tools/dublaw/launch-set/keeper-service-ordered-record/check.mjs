// Checker for "Keeper service: the ordered record, draft 1" (DubLaw, wave 4, session D). Author: Nobody, allegedly.
// It checks that the text and its vectors agree: it applies the text's rules OR-R1 to OR-R13 as code
// to each case and compares with the expected answer. It is NOT a verifier of the MOR core, reads no
// bytes (encoding 3's K9 key is open, its open item 15), and decides nothing. The K3 power that reads
// the record is a test cMIP doing only what its parameters say (a proposal of the text, section 1).
// Built on Agreements draft 26 (tagged hash c60cc43f...), a draft, not a frozen core.
// Usage: node check.mjs [path to vectors/keeper-service-ordered-record.json]   No dependency.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] ?? resolve(here, '../../../../reports/dubsar/dublaw/wave-4/D/vectors/keeper-service-ordered-record.json');
const doc = JSON.parse(readFileSync(file, 'utf8'));
const FIELDS = ['previous', 'terms', 'under', 'relies_on', 'resolves', 'continues', 'settlement'];
const list = (v) => (v == null ? [] : Array.isArray(v) ? v : [v]);

// 5.13.3: B is shown after A when acts held, each naming the one before, lead from B back to A.
// Records are not read here (OR-R4): a record's own knots lead from the record, never from one named act to another.
function shownAfter(acts, b, a) {
  const byId = Object.fromEntries(acts.map((x) => [x.id, x]));
  const seen = new Set(); const todo = [b];
  while (todo.length) {
    const cur = byId[todo.pop()]; if (!cur) continue;
    for (const f of FIELDS) for (const n of list(cur[f])) {
      if (n === a) return true;
      if (!seen.has(n)) { seen.add(n); todo.push(n); }
    }
  }
  return false;
}

// The service's word on x against y: 'before', 'after', 'contradicts' (OR-R8) or null.
function recordSays(c, service, x, y) {
  const says = new Set();
  for (const r of c.records ?? []) {
    if (r.signer !== service) continue;
    const i = r.order.indexOf(x), j = r.order.indexOf(y);
    if (i >= 0 && j >= 0) says.add(i < j ? 'before' : 'after');
  }
  return says.size > 1 ? 'contradicts' : [...says][0] ?? null;
}

// A K3 power whose cMIP the Terms name with the service in its parameters (OR-R5), or null.
const reader = (c, sort) => (c.terms.powers ?? []).find((p) => (!sort || p.sort === sort) && p.socket?.parameters?.ordered_record_service);

// OR-R3: the evidence a verifier shows beside the acts, labelled.
function evidence(c, ids) {
  const out = [];
  for (const r of c.records ?? []) {
    if (!ids.some((id) => r.order.includes(id))) continue;
    const read = reader(c);
    const by = read && read.socket.parameters.ordered_record_service === r.signer
      ? `read by ${read.socket.cmip}` : "labelled as this reader's";
    out.push(`${r.id}: the record of keeper service ${r.signer}, its answer, not the Terms'; ${by}`);
  }
  return out.sort();
}

// K9 or its default (OR-R1, OR-R9, OR-R10): counted by fetches, never by records.
function atWhere(c, id) {
  const kp = c.terms.keeper; const keepers = kp.keepers;
  const f = c.fetched?.[id] ?? {};
  const held = keepers.filter((k) => f[k] === 'holds');
  const unreached = keepers.filter((k) => f[k] === 'unreachable');
  const k = kp.beside?.parameters?.k ?? keepers.length;
  const names = kp.beside ? kp.beside.cmip : 'the default of 5.8.3, by default';
  const answer = held.length >= k ? 'valid' : held.length + unreached.length < k ? 'not valid' : 'unchecked';
  return { answer, rule: '5.8.3', names, counted: held.sort(), unreached: unreached.sort(), evidence: evidence(c, [id]) };
}

function answer(c) {
  const q = c.question;
  if (q.ask === 'order') { // OR-R4, OR-R7; 5.13.3, 5.13.4
    const shown = shownAfter(c.acts, q.b, q.a);
    const ev = evidence(c, [q.a, q.b]);
    const s = c.records?.length ? recordSays(c, c.records[0].signer, q.b, q.a) : null;
    const out = shown ? { answer: 'shown', rule: '5.13.3', words: `${q.b} shown after ${q.a}` }
                      : { answer: 'not shown', rule: '5.13.3; 5.13.4', words: 'no order shown from the acts' };
    out.evidence = ev; out.record_contradicted = shown && s === 'before';
    return out;
  }
  if (q.ask === 'fork') { // OR-R4; 5.7.2
    const [x, y] = q.acts.map((id) => c.acts.find((a) => a.id === id));
    const fork = x.signer === y.signer && x.terms === y.terms && JSON.stringify(list(x.previous)) === JSON.stringify(list(y.previous));
    return { answer: fork ? 'fork' : 'not shown', rule: '5.7.2', evidence: evidence(c, q.acts) };
  }
  if (q.ask === 'power') { // OR-R5, OR-R6, OR-R8, OR-R13: does the act beat the revocation?
    if (q.revocation_is_ending) { // 5.6.4: from knots only
      if (shownAfter(c.acts, q.against, q.act)) return { answer: 'shown', rule: '5.6.4', words: 'counts: the ending is shown after it' };
      return { answer: 'not shown', rule: '5.6.4', words: 'nothing shows their order; the record is evidence only', evidence: evidence(c, [q.act, q.against]) };
    }
    const p = (c.terms.powers ?? [])[0];
    if (c.verifier_lacks_cmip) return { answer: 'unchecked', rule: 'section 3.6', names: p.socket.cmip, evidence: evidence(c, [q.act, q.against]) };
    const service = p.socket.parameters?.ordered_record_service;
    const byKnots = shownAfter(c.acts, q.against, q.act);
    const says = service ? recordSays(c, service, q.act, q.against) : null;
    const ok = byKnots || says === 'before';
    return { answer: ok ? 'valid' : 'not valid', rule: '5.6.1(b); K3', names: p.socket.cmip,
             rests_on: byKnots ? 'knots' : says === 'before' ? `the record of ${service}` : 'nothing', evidence: evidence(c, [q.act, q.against]) };
  }
  if (q.ask === 'resolve') { // OR-R5: a power of sort resolves reading the record; 5.12.4, 5.12.5
    const p = reader(c, 'resolves'); const r = c.acts.find((a) => a.id === q.resolve);
    const [t1, t2] = r.resolves; const first = recordSays(c, p.socket.parameters.ordered_record_service, t1, t2) === 'before' ? t1 : t2;
    const ok = r.continues === first;
    return { answer: ok ? 'shown' : 'not shown', rule: '5.12.4', power_check: ok ? 'valid' : 'not valid', names: p.socket.cmip, set_aside: ok ? r.resolves.filter((t) => t !== r.continues) : [] };
  }
  if (q.ask === 'disputed') { // 5.12.6, after a resolve that set a tip aside
    const r = c.acts.find((a) => a.id === q.resolve); const act = c.acts.find((a) => a.id === q.act);
    const aside = r.resolves.filter((t) => t !== r.continues);
    const branchSigners = c.acts.filter((a) => aside.includes(a.id)).map((a) => a.signer);
    const rests = list(act.relies_on).some((x) => aside.includes(x));
    return rests && !branchSigners.includes(act.signer)
      ? { answer: 'shown', qualifier: 'disputed', rule: '5.12.6', words: 'it stands, as if the tip had stood alone' }
      : { answer: 'not shown', rule: '5.12.3' };
  }
  if (q.ask === 'at-where') return atWhere(c, q.act);
  if (q.ask === 'k9-order') return { answer: 'not shown', rule: '5.8.3', words: 'K9 gives a count or a set, never an order (5.8.3)' }; // OR-R12
  throw new Error(`unknown question ${q.ask}`);
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
let pass = 0;
for (const c of doc.cases) {
  const got = answer(c);
  const bad = Object.keys(c.expected).filter((k) => !same(got[k], c.expected[k]));
  if (!bad.length) pass++;
  console.log(`${bad.length ? 'MISMATCH' : 'match   '} ${c.id}  ${got.answer}${got.qualifier ? ` (${got.qualifier})` : ''}  [${got.rule}]${bad.length ? `  differs on: ${bad.join(', ')} got ${JSON.stringify(got)}` : ''}`);
}
const words = [...new Set(doc.cases.map((c) => c.expected.answer))].sort();
console.log(`\n${pass} of ${doc.cases.length} cases match. Answer words covered: ${words.join(', ')}.`);
process.exit(pass === doc.cases.length ? 0 : 1);
