// Checker for "Play-count split, draft 1" (DubPay W4-B).
// It checks that the text and its vectors agree: it applies the text's rules P1 to P12 as code
// to each case of reports/dubsar/dubpay/wave-4/B/play-count-split/vectors.json and prints each
// answer and whether it matches the expected one. It is NOT a verifier of the core, of Agreements
// draft 26, of Money or of Development: the use record and the anchorings are given as the
// stand-ins say, and the grammar's answers beneath (5.7.1, 5.7.2) are modelled only as far as the
// vectors need them. No dependency. Run: node check.mjs [vectors.json]
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dubpay/wave-4/B/play-count-split/vectors.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const M = 1000000n;
const big = (x) => BigInt(x);

function build(c) {
  const b = c.base ? V.bases[c.base] : { acts: {}, given: {} };
  const acts = { ...structuredClone(b.acts), ...structuredClone(c.acts || {}) };
  for (const k of Object.keys(acts)) if (acts[k] === null) delete acts[k];
  const given = { ...structuredClone(b.given || {}), ...structuredClone(c.given || {}) };
  for (const k of Object.keys(given.anchorings || {})) if (given.anchorings[k] === null) delete given.anchorings[k];
  const held = new Set(Object.keys(acts).filter((k) => !(c.not_held || []).includes(k)));
  return { acts, given, held };
}

// The integer rule (P4): floors, then one unit each to the largest remainders, ties by the plan's order.
function divide(total, parts) {
  const sum = parts.reduce((s, [, p]) => s + big(p), 0n);
  if (sum === 0n) return divide(total, parts.map(([id]) => [id, 1]));
  const rows = parts.map(([id, p], i) => ({ id, i, q: (total * big(p)) / sum, r: (total * big(p)) % sum }));
  let left = total - rows.reduce((s, x) => s + x.q, 0n);
  [...rows].sort((a, b) => (b.r > a.r ? 1 : b.r < a.r ? -1 : a.i - b.i)).forEach((x) => { if (left > 0n) { x.q += 1n; left -= 1n; } });
  return rows.map((x) => [x.id, x.q]);
}

function compute(plan, receipts, record) {
  const plays = (l) => plan.creators.map((cr) => [cr, record.plays.filter(([li, c]) => c === cr && (l === undefined || li === l)).reduce((s, [, , n]) => s + n, 0)]);
  let cut = 0n; const net = new Map();
  for (const r of receipts) {
    const v = big(r.amount.value); const c = (v * big(plan.cut.share)) / M; cut += c;
    net.set(r.payer, (net.get(r.payer) || 0n) + v - c);
  }
  const tot = new Map(plan.creators.map((c) => [c, 0n]));
  const add = (rows) => rows.forEach(([c, q]) => tot.set(c, tot.get(c) + q));
  if (plan.model === 'pro_rata') add(divide([...net.values()].reduce((s, x) => s + x, 0n), plays()));
  else {
    let pool = 0n;
    for (const l of [...net.keys()].sort()) {
      const p = plays(l);
      if (p.every(([, n]) => n === 0)) pool += net.get(l); else add(divide(net.get(l), p));
    }
    if (pool > 0n) add(divide(pool, plays()));
  }
  const rule = plan.model === 'pro_rata' ? 'P4' : 'P5';
  return [{ label: 'cut', to: plan.cut.to, amount: cut, rule: 'P3' }, ...plan.creators.map((c) => ({ label: 'creator:' + c, to: c, amount: tot.get(c), rule }))];
}

function beneath(ctx, Sid) {
  const { acts, held } = ctx; const S = acts[Sid];
  if (S.previous && held.has(S.previous) && (acts[S.previous].signer !== S.signer || acts[S.previous].terms !== S.terms)) return { answer: 'invalid', rule: '5.7.1' };
  const rivals = Object.entries(acts).filter(([id, a]) => id !== Sid && held.has(id) && a.type === 'statement' && a.signer === S.signer && a.terms === S.terms && a.previous === S.previous);
  if (rivals.length) return { answer: 'fork', rule: '5.7.2' };
  return null;
}

function askSplit(ctx, Sid) {
  const { acts, held, given } = ctx; const S = acts[Sid];
  const b = beneath(ctx, Sid); if (b) return b;
  const T = acts[S.terms]; const plan = T.body.socket.params.split.params;
  if (!T.clock) return { answer: 'not valid', rule: 'P2' };
  const named = S.relies_on || [];
  const recName = named.filter((id) => !held.has(id) || acts[id].type === 'use-record');
  if (named.some((id) => !held.has(id))) return { answer: 'unchecked', rule: named.find((id) => !held.has(id)).startsWith('U') ? 'P6' : 'P1' };
  const records = recName.map((id) => acts[id]);
  if (records.length !== 1 || records[0].signer !== plan.module || records[0].month !== S.content.month) return { answer: 'not valid', rule: 'P6' };
  const rival = Object.entries(acts).find(([id, a]) => held.has(id) && a.type === 'use-record' && a.signer === plan.module && a.month === S.content.month && JSON.stringify(a.plays) !== JSON.stringify(records[0].plays));
  if (rival) return { answer: 'unchecked', rule: 'P7' };
  const receipts = named.filter((id) => acts[id].type === 'receipt');
  for (const id of receipts) {
    const an = (given.anchorings || {})[id];
    if (!an || an.clock !== T.clock) return { answer: 'unchecked', rule: 'P1', qualifier: 'per clock' };
    if (an.month !== S.content.month) return { answer: 'not valid', rule: 'P1', qualifier: 'per clock' };
  }
  if (S.signer !== plan.service) return { answer: 'not valid', rule: 'P9' };
  const R = receipts.reduce((s, id) => s + big(acts[id].amount.value), 0n);
  if (S.content.lines.reduce((s, l) => s + big(l.value), 0n) !== R) return { answer: 'not valid', rule: 'P8' };
  const out = compute(plan, receipts.map((id) => acts[id]), records[0]);
  const stated = new Map(S.content.lines.map((l) => [l.line, l]));
  for (const l of out) {
    const s = stated.get(l.label);
    if (!s || s.to !== l.to || big(s.value) !== l.amount) return { answer: 'not valid', rule: l.rule };
  }
  const lines = {};
  for (const l of out) {
    const p = Object.entries(acts).find(([id, a]) => held.has(id) && a.type === 'receipt' && a.fulfils === Sid && a.payee === l.to && a.signer === a.payee);
    const ok = p && big(p[1].amount.value) + big(p[1].rail_fee || 0) === l.amount;
    lines[l.label] = [Number(l.amount), p ? (ok ? 'valid' : 'not valid') : 'not shown, as shown'];
  }
  return { answer: 'valid', rule: 'P9', qualifier: 'per clock', by: 'play-count split, draft 1', lines };
}

function askReceipt(ctx, Rid) {
  const { acts, held } = ctx; const R = acts[Rid];
  const covered = Object.entries(acts).some(([id, a]) => held.has(id) && a.type === 'statement' && a.terms === R.fulfils && (a.relies_on || []).includes(Rid));
  return covered ? { answer: 'shown', rule: 'P10' } : { answer: 'not shown', rule: 'P10', qualifier: 'as shown' };
}

let pass = 0, fail = 0; const rulesSeen = new Set(), wordsSeen = new Set();
for (const c of V.cases) {
  const ctx = build(c); const q = c.question;
  const got = q.split ? askSplit(ctx, q.split) : askReceipt(ctx, q.receipt);
  const e = c.expected;
  let ok = got.answer === e.answer && got.rule === e.rule && (e.qualifier ? got.qualifier === e.qualifier : true);
  if (e.lines) for (const [k, v] of Object.entries(e.lines)) { const g = (got.lines || {})[k]; if (!g || g[0] !== v[0] || g[1] !== v[1]) ok = false; }
  (c.rules || []).forEach((r) => rulesSeen.add(r)); wordsSeen.add(e.answer); if (e.qualifier) wordsSeen.add(e.qualifier);
  if (e.lines) Object.values(e.lines).forEach((v) => v[1].split(', ').forEach((w) => wordsSeen.add(w)));
  ok ? pass++ : fail++;
  console.log(`${ok ? 'MATCH   ' : 'MISMATCH'} ${c.id.padEnd(5)} ${(got.answer + (got.qualifier ? ' (' + got.qualifier + ')' : '')).padEnd(22)} rule ${String(got.rule).padEnd(6)} ${c.title}`);
  if (!ok) console.log('         expected:', JSON.stringify(e), '\n         got:     ', JSON.stringify(got));
}
const want = ['P1', 'P2', 'P3', 'P4', 'P5', 'P6', 'P7', 'P8', 'P9', 'P10', 'P11', 'P12'];
const words = ['valid', 'not valid', 'unchecked', 'not shown', 'invalid', 'fork', 'as shown', 'per clock'];
console.log(`\n${V.cases.length} cases: ${pass} match, ${fail} mismatch.`);
console.log('Rules without a case:', want.filter((r) => !rulesSeen.has(r)).join(', ') || 'none');
console.log('Answer words without a case:', words.filter((w) => !wordsSeen.has(w)).join(', ') || 'none');
const steps = V.suite_steps || [];
const tally = steps.reduce((t, s) => ((t[s.verdict] = (t[s.verdict] || 0) + 1), t), {});
console.log(`Suite steps listed: ${steps.length}:`, Object.entries(tally).map(([k, v]) => `${k} ${v}`).join(', '));
process.exit(fail ? 1 : 0);
