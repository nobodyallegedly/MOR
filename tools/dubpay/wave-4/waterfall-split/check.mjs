// Checker for "Waterfall split, draft 1" (DubPay W4-B).
// It checks that the text and its vectors agree: it applies the text's rules W1 to W14 as code
// to each case of reports/dubsar/dubpay/wave-4/B/waterfall-split/vectors.json and prints each
// answer and whether it matches the expected one. It is NOT a verifier of the core, of Agreements
// draft 26 or of Money: the grammar's answers beneath (5.5.3, 5.7.1, 5.7.2, 5.12.6) are modelled
// only as far as the vectors need them. No dependency. Run: node check.mjs [vectors.json]
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dubpay/wave-4/B/waterfall-split/vectors.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const M = 1000000n;
const big = (x) => BigInt(x);

function build(c) {
  const b = c.base ? V.bases[c.base] : { acts: {}, given: {} };
  const acts = { ...structuredClone(b.acts), ...structuredClone(c.acts || {}) };
  for (const k of Object.keys(acts)) if (acts[k] === null) delete acts[k];
  const given = { ...structuredClone(b.given || {}), ...structuredClone(c.given || {}) };
  const held = new Set(Object.keys(acts).filter((k) => !(c.not_held || []).includes(k)));
  return { acts, given, held };
}
const isSplit = (a, cmip) => a && a.type === 'statement' && a.kind && a.kind.cmip === cmip;

// Largest-remainder division (W5): floors, then one unit each to the largest remainders, ties by order.
function divide(total, parts) {
  const sum = parts.reduce((s, [, p]) => s + big(p), 0n);
  const rows = parts.map(([id, p], i) => ({ id, i, q: (total * big(p)) / sum, r: (total * big(p)) % sum }));
  let left = total - rows.reduce((s, x) => s + x.q, 0n);
  [...rows].sort((a, b) => (b.r > a.r ? 1 : b.r < a.r ? -1 : a.i - b.i)).forEach((x) => { if (left > 0n) { x.q += 1n; left -= 1n; } });
  return rows.map((x) => [x.id, x.q]);
}

function computeLines(ctx, S, plan, R) {
  const { acts, held, given } = ctx;
  const out = []; // {label, to, amount, rule} or {label, unchecked}
  for (const t of plan.top || []) out.push({ label: 'top:' + t.line, to: t.to, amount: (R * big(t.share)) / M, rule: 'W2' });
  const stated = new Map(S.content.lines.map((l) => [l.line, l]));
  if (plan.fee) out.push({ label: 'fee', to: plan.fee.to, amount: big((stated.get('fee') || { value: 0 }).value), rule: 'W2' });
  let unchecked = false;
  for (const r of plan.roles || []) {
    // W4: the buyer's knot: an assent whose settlement names the payment in, relies_on an act signed by the payee.
    let filledBy = null;
    for (const [id, a] of Object.entries(acts)) {
      if (!held.has(id) || a.type !== 'statement' || a.kind !== 'assent' || a.settlement !== S.settlement) continue;
      for (const e of a.relies_on || []) {
        if (!held.has(e)) { unchecked = true; continue; }
        if (acts[e].kind_label === r.evidence.act_kind) filledBy = acts[e].signer;
      }
    }
    if (unchecked) { out.push({ label: 'role:' + r.line, unchecked: true }); continue; }
    if (filledBy) out.push({ label: 'role:' + r.line, to: filledBy, amount: (R * big(r.share)) / M, rule: 'W2' });
    // W3: unfilled: no line; it falls to the owners' line.
  }
  if (unchecked) { for (const [h] of given.stake.holders) out.push({ label: 'owners:' + h, unchecked: true }); return { out, unchecked }; }
  const O = R - out.reduce((s, l) => s + l.amount, 0n);
  for (const [h, q] of divide(O, given.stake.holders)) out.push({ label: 'owners:' + h, to: h, amount: q, rule: 'W5' });
  return { out, unchecked };
}

function lineAnswer(ctx, Sid, line, plan) {
  const { acts, held, given } = ctx;
  if (line.unchecked) return { answer: 'unchecked', rule: 'W13' };
  const pays = Object.entries(acts).filter(([id, a]) => held.has(id) && a.type === 'receipt' && a.fulfils === Sid && a.payee === line.to && a.signer === a.payee);
  for (const [, p] of pays) {
    const fee = plan.rail_fee === 'receiver' ? big(p.rail_fee || 0) : 0n;
    if (p.amount.unit === acts[acts[Sid].settlement].amount.unit && big(p.amount.value) + fee === line.amount) return { answer: 'valid', rule: 'W10' };
    return { answer: 'not valid', rule: 'W10' };
  }
  return { answer: 'not shown', rule: 'W11', qualifier: 'as shown', keepers: given.keepers || [] };
}

function beneath(ctx, Sid) {
  const { acts, held, given } = ctx; const S = acts[Sid];
  if (S.previous && held.has(S.previous) && (acts[S.previous].signer !== S.signer || acts[S.previous].terms !== S.terms)) return { answer: 'invalid', rule: '5.7.1' };
  const resolves = Object.values(acts).filter((a) => a.type === 'statement' && a.kind === 'resolve' && (a.resolves || []).includes(Sid));
  const rivals = Object.entries(acts).filter(([id, a]) => id !== Sid && held.has(id) && a.type === 'statement' && a.kind !== 'resolve' && a.signer === S.signer && a.terms === S.terms && a.previous === S.previous);
  if (rivals.length && !resolves.length) return { answer: 'fork', rule: '5.7.2' };
  if (resolves.length && resolves[0].continues !== Sid) return { setAside: true, branchSigners: [S.signer] };
  if ((given.shown_after_ending || []).includes(Sid)) return { answer: 'not shown', rule: '5.5.3' };
  return null;
}

function askSplit(ctx, Sid) {
  const { acts, held, given } = ctx; const S = acts[Sid];
  const b = beneath(ctx, Sid); if (b && b.answer) return b;
  const T = acts[S.terms]; const sp = T.body.socket.params.split; const plan = sp.params;
  if (!held.has(S.settlement)) return { answer: 'unchecked', rule: 'W13' };
  if (!given.stake) return { answer: 'unchecked', rule: 'W13' };
  const R = big(acts[S.settlement].amount.value);
  if (S.signer !== plan.service) return { answer: 'not valid', rule: 'W7' };
  const others = Object.entries(acts).filter(([id, a]) => id !== Sid && held.has(id) && isSplit(a, sp.cmip) && a.terms === S.terms);
  if (S.content.number == null || others.some(([, a]) => a.content.number === S.content.number)) return { answer: 'not valid', rule: 'W8' };
  if (others.some(([, a]) => a.settlement === S.settlement)) return { answer: 'not valid', rule: 'W9' };
  if (S.content.lines.reduce((s, l) => s + big(l.value), 0n) !== R) return { answer: 'not valid', rule: 'W6' };
  const statedFee = S.content.lines.find((l) => l.line === 'fee');
  if (plan.fee && statedFee && big(statedFee.value) > (R * big(plan.fee.max)) / M) return { answer: 'not valid', rule: 'W2' };
  const { out, unchecked } = computeLines(ctx, S, plan, R);
  const lines = {};
  if (unchecked) {
    for (const l of out) lines[l.label] = l.unchecked ? [null, 'unchecked'] : [Number(l.amount), 'computed'];
    return { answer: 'unchecked', rule: 'W4', lines };
  }
  const stated = new Map(S.content.lines.map((l) => [l.line, l]));
  for (const l of out) {
    const s = stated.get(l.label);
    if (!s || s.to !== l.to || big(s.value) !== l.amount) return { answer: 'not valid', rule: l.rule };
    stated.delete(l.label);
  }
  if (stated.size) return { answer: 'not valid', rule: 'W7' };
  const holdBelow = big((plan.hold_below || { value: 0 }).value);
  for (const l of out) {
    const a = l.amount < holdBelow ? { answer: 'not shown', rule: 'W11', qualifier: 'as shown' } : lineAnswer(ctx, Sid, l, plan);
    lines[l.label] = [Number(l.amount), a.answer + (a.qualifier ? ', ' + a.qualifier : '')];
  }
  return { answer: 'valid', rule: 'W7', by: 'waterfall split, draft 1', lines, beside: given.price_match ? 'price: ' + given.price_match + ' (stand-in: price matched with payment)' : undefined };
}

function askLine(ctx, Sid, label) {
  const b = beneath(ctx, Sid);
  if (b && b.answer) return b;
  let qualifier;
  if (b && b.setAside) {
    // 5.12.6: an act resting on a tip set aside, by one who signed none of its branch, stands, disputed.
    const pay = Object.values(ctx.acts).find((a) => a.type === 'receipt' && a.fulfils === Sid);
    if (!pay || b.branchSigners.includes(pay.signer)) return { answer: 'not shown', rule: '5.12.4' };
    for (const [id, a] of Object.entries(ctx.acts)) if (id !== Sid && a.type === 'statement' && a.signer === ctx.acts[Sid].signer && (a.kind === 'resolve' || a.previous === ctx.acts[Sid].previous)) ctx.held.delete(id);
    qualifier = 'disputed';
  }
  const r = askSplit(ctx, Sid);
  if (r.answer !== 'valid') return r;
  const [amount, ans] = r.lines[label];
  const [answer, q] = ans.split(', ');
  return { answer, rule: answer === 'valid' || answer === 'not valid' ? 'W10' : 'W11', qualifier: qualifier || q, amount };
}

function askPayout(ctx, Pid) {
  const P = ctx.acts[Pid]; const Sid = P.fulfils;
  const r = askSplit(ctx, Sid);
  if (r.answer !== 'valid') return r;
  const S = ctx.acts[Sid]; const plan = ctx.acts[S.terms].body.socket.params.split.params;
  const line = S.content.lines.find((l) => l.to === P.payee);
  if (!line || P.signer !== P.payee) return { answer: 'not valid', rule: 'W10' };
  const fee = plan.rail_fee === 'receiver' ? big(P.rail_fee || 0) : 0n;
  const ok = P.amount.unit === ctx.acts[S.settlement].amount.unit && big(P.amount.value) + fee === big(line.value);
  return { answer: ok ? 'valid' : 'not valid', rule: 'W10' };
}

let pass = 0, fail = 0; const rulesSeen = new Set(), wordsSeen = new Set();
for (const c of V.cases) {
  const ctx = build(c); const q = c.question;
  const got = q.split ? askSplit(ctx, q.split) : q.line ? askLine(ctx, q.line.split, q.line.label) : askPayout(ctx, q.payout);
  const e = c.expected;
  let ok = got.answer === e.answer && got.rule === e.rule && (e.qualifier ? got.qualifier === e.qualifier : true);
  if (e.lines) for (const [k, v] of Object.entries(e.lines)) { const g = (got.lines || {})[k]; if (!g || g[0] !== v[0] || g[1] !== v[1]) ok = false; }
  if (e.amount !== undefined && got.amount !== e.amount) ok = false;
  (c.rules || []).forEach((r) => rulesSeen.add(r)); wordsSeen.add(e.answer); if (e.qualifier) wordsSeen.add(e.qualifier);
  if (e.lines) Object.values(e.lines).forEach((v) => v[1].split(', ').forEach((w) => w !== 'computed' && wordsSeen.add(w)));
  ok ? pass++ : fail++;
  console.log(`${ok ? 'MATCH   ' : 'MISMATCH'} ${c.id.padEnd(5)} ${(got.answer + (got.qualifier ? ' (' + got.qualifier + ')' : '')).padEnd(22)} rule ${String(got.rule).padEnd(6)} ${c.title}`);
  if (!ok) console.log('         expected:', JSON.stringify(e), '\n         got:     ', JSON.stringify(got));
}
const want = ['W1', 'W2', 'W3', 'W4', 'W5', 'W6', 'W7', 'W8', 'W9', 'W10', 'W11', 'W12', 'W13', 'W14'];
const words = ['valid', 'not valid', 'unchecked', 'not shown', 'invalid', 'fork', 'as shown', 'disputed'];
console.log(`\n${V.cases.length} cases: ${pass} match, ${fail} mismatch.`);
console.log('Rules without a case:', want.filter((r) => !rulesSeen.has(r)).join(', ') || 'none');
console.log('Answer words without a case:', words.filter((w) => !wordsSeen.has(w)).join(', ') || 'none');
const steps = V.suite_steps || [];
const tally = steps.reduce((t, s) => ((t[s.verdict] = (t[s.verdict] || 0) + 1), t), {});
console.log(`Suite steps listed: ${steps.length}:`, Object.entries(tally).map(([k, v]) => `${k} ${v}`).join(', '));
process.exit(fail ? 1 : 0);
