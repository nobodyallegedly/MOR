// Refund after a contest, draft 1: the vectors' checker.
// It checks that reports/dubsar/dubpay/wave-4/C/refund-after-contest/refund-after-contest-draft-1.md
// and its vectors agree. It is NOT a verifier of the core, and not a verifier of Money: it applies
// that text's rules (RC-1 to RC-13) as code, with the few grammar rules beneath them (Agreements
// draft 26: 5.2.1, 5.6.4, 5.7.1, 5.7.2, 5.8.6, 5.14.1) written as shortcuts, and reads every Money,
// Envelopes, clock and DubLaw answer from the case's `env`, as the stand-ins give them.
// Built on Agreements draft 26, a draft, not a frozen core. Agreements is not to be used bare.
// Usage: node check.mjs [path to refund-after-contest.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here,
  '../../../../reports/dubsar/dubpay/wave-4/C/refund-after-contest/vectors/refund-after-contest.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const RAC = V.cmip;
const isFp = (x) => typeof x === 'string' && x.startsWith('fp:');
const ans = (answer, rule, qualifiers = [], extra = {}) => ({ answer, rule, qualifiers, ...extra });

function makeCtx(cs) {
  const env = { ...V.env_defaults, ...cs.env };
  const acts = Object.fromEntries(cs.acts.map((a) => [a.id, a]));
  return { env, acts };
}

// The identity of a party named as a signer, by its position.
const partyId = (T, pos) => (T.parties[pos] || {}).signer;

// This cMIP's power entry in Terms T (the K3 socket), or null.
function powerOf(T) {
  return (T.powers || []).find((p) => p.sort === RAC) || null;
}

// RC-1 to RC-3: the power's own check (task K3, the Terms' side).
function checkPower(ctx, T) {
  const p = powerOf(T);
  if (!p) return ans('not shown', '5.14.1', ['as shown'], { reason: 'no power of this cMIP: the contest asks nothing of Money' });
  if (!isFp(p.socket.cmip)) return ans('invalid', '5.2.1');
  if (!ctx.env.cmip_held) return ans('unchecked', '§3.6', [], { reason: 'this cMIP not held' });
  const q = p.socket.params || {};
  if ((q.decide_by != null || q.release_by != null) && !T.clock) return ans('invalid', '5.8.6', [], { reason: 'a date and no clock stated' });
  const okPos = (n) => Number.isInteger(n) && T.parties[n] && T.parties[n].signer;
  const receiver = ((T.body || {}).params || {}).receiver;
  if (!['buyer', 'baker'].includes(q.reads) || !isFp(q.decided_by) || !okPos(q.holder) || !okPos(q.release_to)
      || (q.decide_by == null) !== (q.on_silence == null)
      || (q.on_silence != null && !['refund', 'release'].includes(q.on_silence)))
    return ans('not valid', 'RC-1', [], { reason: 'parameters' });
  if (!receiver || receiver.party !== q.holder)
    return ans('not valid', 'RC-1', [], { reason: 'the payment does not go to the holder' });
  const holder = partyId(T, q.holder);
  if ((q.judge === holder || q.decided_by === RAC) && q.holder_decides !== 'stated')
    return ans('not valid', 'RC-2', [], { reason: 'the holder decides, and the Terms do not say so' });
  return ans('valid', 'RC-1', [], { cmip: RAC });
}

// RC-6: does contest C count, and is it the contest this power reads?
function checkContest(ctx, C, q, settlementAsked) {
  const { env, acts } = ctx;
  const T = acts[C.terms];
  const known = T.parties.some((p) => p.signer === C.signer);
  if (!known) {
    const k5 = (env.k5 || {})[C.signer];
    if (k5 === 'unchecked') return ans('unchecked', '5.14.1', [], { reason: 'the spot\'s cMIP not held' });
    if (k5 !== 'valid') return ans('not shown', '5.14.1', [], { reason: 'no standing: shown as its signer\'s act only' });
  }
  if (q.reads === 'buyer') {
    const S = C.settlement;
    const own = Object.values(acts).find((a) => a.type === 'Statement' && a.kind === 'assent' && a.signer === C.signer && a.terms === C.terms);
    if (!S || !own || own.settlement !== S) return ans('not valid', 'RC-6', [], { reason: 'the contest does not name the settlement its signer\'s payment names' });
    const st = (env.settlements || {})[S] || {};
    if (st.held === false || st.check === 'unchecked') return ans('unchecked', 'RC-6', [], { reason: 'the settlement not held or not checked' });
    if (st.check !== 'valid') return ans('not valid', 'RC-6', [], { reason: 'the settlement is not valid' });
  } else {
    const b = (env.baker || {})[C.id];
    if (b === 'unchecked') return ans('unchecked', 'RC-6', [], { reason: 'the holder of the baker\'s rights not read' });
    if (b !== 'holder') return ans('not valid', 'RC-6', [], { reason: 'its signer does not hold the baker\'s rights at the act it relies on' });
    const st = (env.settlements || {})[settlementAsked] || {};
    if (!settlementAsked || st.check !== 'valid') return ans('not valid', 'RC-6', [], { reason: 'no valid settlement under the contested Terms' });
  }
  return null;
}

// The releases held for contest C, by the holder.
const releasesFor = (acts, C) => Object.values(acts).filter((a) => a.type === 'Statement'
  && a.kind && a.kind.cmip === RAC && (a.relies_on || []).includes(C.id));

// RC-7: the outcome the decision asks for: { outcome } or an answer.
function outcomeOf(ctx, C, q, holder) {
  const { env } = ctx;
  if (!env.contest_cmip_held) return ans('unchecked', 'RC-7', [], { reason: 'the contest\'s cMIP not held' });
  const d = (env.decision || {})[C.id] || { answer: 'none' };
  if (d.answer === 'unchecked') return ans('unchecked', 'RC-7', [], { reason: 'the decision unchecked' });
  if (d.judge && d.judge === holder && q.holder_decides !== 'stated')
    return ans('not valid', 'RC-2', [], { reason: 'the holder decided, and the Terms do not say so' });
  if (d.answer === 'upheld') return { outcome: 'refund', amount: d.amount, quals: ['as shown'] };
  if (d.answer === 'rejected') return { outcome: 'release', quals: ['as shown'] };
  if (q.decide_by != null && env.clock_latest > q.decide_by) return { outcome: q.on_silence, quals: ['per clock'], silence: true };
  return ans('not shown', 'RC-7', ['as shown'], { reason: 'no decision yet' });
}

// RC-9 (and RC-12): what is owed back on settlement S after contest C.
function owed(ctx, C, settlementAsked, toBaker) {
  const { env, acts } = ctx;
  const T = acts[C.terms];
  if (!(T.parties.some((p) => p.signer === C.signer)) && (env.k5 || {})[C.signer] !== 'valid' && (env.k5 || {})[C.signer] !== 'unchecked')
    return ans('not shown', '5.14.1', [], { reason: 'no standing: the contest asks nothing of anyone' });
  const pc = checkPower(ctx, T);
  if (pc.answer !== 'valid') return pc;
  const q = powerOf(T).socket.params;
  if (toBaker) return ans('not shown', 'RC-12', [], { reason: 'this cMIP pays nothing to the baker' });
  const S = q.reads === 'buyer' ? C.settlement : settlementAsked;
  const cc = checkContest(ctx, C, q, S);
  if (cc) return cc;
  const holder = partyId(T, q.holder);
  const rs = releasesFor(acts, C).filter((r) => r.signer === holder);
  for (const a of rs) for (const b of rs) if (a !== b && a.previous === b.previous)
    return ans('fork', '5.7.2', [], { reason: 'two releases name the same previous act' });
  const o = outcomeOf(ctx, C, q, holder);
  if (o.answer) return o;
  if (o.outcome === 'release') return ans('not shown', 'RC-9', o.quals, { reason: o.silence ? 'no decision by its date: released, per clock' : 'rejected: nothing owed back' });
  const st = (env.settlements || {})[S] || {};
  if (st.match === 'unknown') return ans('unchecked', 'RC-9', [], { reason: 'what the payment moved is not known' });
  const pay = acts[S];
  if (o.amount && o.amount.value > pay.amount.value) return ans('not valid', 'RC-9', [], { reason: 'the decision asks more than was paid' });
  const value = o.amount ? o.amount.value : pay.amount.value;
  return ans('shown', 'RC-9', o.quals, {
    owed: { value, unit: pay.amount.unit, to: pay.payer, by: holder, route: pay.refund_rail ? 'refund rail' : 'payee pointer' },
  });
}

// RC-4, RC-5, RC-7, RC-8, RC-10: does release R count in the parties' names (K3 under this cMIP)?
function release(ctx, R) {
  const { env, acts } = ctx;
  const prev = R.previous && acts[R.previous];
  if (prev && (prev.signer !== R.signer || prev.terms !== R.terms)) return ans('invalid', '5.7.1');
  const T = acts[R.terms];
  const pc = checkPower(ctx, T);
  if (pc.answer !== 'valid') return pc;
  const q = powerOf(T).socket.params;
  const C = acts[(R.relies_on || []).find((x) => acts[x] && acts[x].kind === 'contest')];
  const holder = partyId(T, q.holder), payee = partyId(T, q.release_to);
  if (!R.kind || R.kind.cmip !== RAC || !C || C.terms !== R.terms || !['refund', 'release'].includes((R.content || {}).outcome)
      || (q.reads === 'buyer' && R.settlement !== C.settlement))
    return ans('not valid', 'RC-4', [], { reason: 'form' });
  const sibling = releasesFor(acts, C).find((r) => r !== R && r.signer === R.signer && r.previous === R.previous);
  if (sibling) return ans('fork', '5.7.2', [], { reason: 'two releases name the same previous act' });
  if (R.signer !== holder) return ans('not valid', 'RC-5', [], { reason: 'not signed by the holder' });
  if (holder !== payee && (R.for !== payee || R.under !== T.id)) return ans('not valid', 'RC-5', [], { reason: 'not made for the one released to, under these Terms' });
  if (holder === payee && (R.for || R.under)) return ans('not valid', 'RC-5', [], { reason: 'the holder is the payee: its own name' });
  if (R.for && env.ended && R.after_ending) return ans('not valid', '5.6.4', ['as shown'], { reason: 'made through for after the agreement ended' });
  const cc = checkContest(ctx, C, q, R.settlement);
  if (cc) return cc;
  // RC-10: a release is final.
  for (let p = prev; p; p = p.previous && acts[p.previous])
    if (p.kind && p.kind.cmip === RAC && (p.relies_on || []).includes(C.id) && p.content.outcome !== R.content.outcome)
      return ans('not valid', 'RC-10', ['as shown'], { reason: 'a release is final' });
  const o = outcomeOf(ctx, C, q, holder);
  if (o.answer) return o;
  if (o.outcome !== R.content.outcome) return ans('not valid', 'RC-7', o.quals, { reason: 'the outcome is not the decision\'s' });
  const pay = acts[R.settlement];
  let want;
  if (o.outcome === 'refund') {
    const ow = owed(ctx, C, R.settlement);
    if (ow.answer !== 'shown') return ow;
    want = ow.owed.value;
  } else want = pay.amount.value;
  const a = R.content.amount || {};
  if (a.value !== want || a.unit !== pay.amount.unit) return ans('not valid', 'RC-8', [], { reason: 'the amount is not what is owed' });
  return ans('valid', 'RC-5', o.quals, { cmip: RAC });
}

// RC-11: is the refund owed paid?
function paid(ctx, C, settlementAsked) {
  const { env, acts } = ctx;
  const ow = owed(ctx, C, settlementAsked);
  if (ow.answer !== 'shown') return ow;
  const T = acts[C.terms];
  const q = powerOf(T).socket.params;
  const S = q.reads === 'buyer' ? C.settlement : settlementAsked;
  const refunds = Object.values(acts).filter((a) => a.type === 'Money act (stand-in)' && a.fulfils === S && a.amount.unit === ow.owed.unit);
  let sum = refunds.reduce((n, a) => n + a.amount.value, 0);
  if (ow.owed.route === 'refund rail' && env.payer_vault_limit != null) sum = Math.min(sum, env.payer_vault_limit);
  if (sum >= ow.owed.value) return ans('shown', 'RC-11', ['as shown'], { owed: ow.owed });
  if (q.release_by != null && env.clock_latest > q.release_by)
    return ans('not shown', 'RC-11', ['per clock'], { reason: 'owed and overdue: open and visible', by: ow.owed.by });
  if (refunds.length) return ans('not shown', 'RC-11', ['as shown'], { reason: 'the refunds held count for less than is owed (the payer\'s vault limit bounds a refund rail)' });
  return ans('not shown', 'RC-11', ['as shown'], { reason: 'no refund held' });
}

function run(cs) {
  const ctx = makeCtx(cs);
  const q = cs.question;
  if (q.ask === 'power') return checkPower(ctx, ctx.acts[q.terms]);
  if (q.ask === 'release') return release(ctx, ctx.acts[q.release]);
  if (q.ask === 'owed') return owed(ctx, ctx.acts[q.contest], q.settlement, q.to_baker);
  if (q.ask === 'paid') return paid(ctx, ctx.acts[q.contest], q.settlement);
  throw new Error('unknown question ' + q.ask);
}

const same = (got, exp) => got.answer === exp.answer && got.rule === exp.rule
  && JSON.stringify([...(got.qualifiers || [])].sort()) === JSON.stringify([...(exp.qualifiers || [])].sort())
  && (exp.owed == null || JSON.stringify(got.owed) === JSON.stringify(exp.owed));

let ok = 0, bad = 0;
const words = new Set(), rules = new Set();
for (const cs of V.cases) {
  const got = run(cs);
  const match = same(got, cs.expect);
  match ? ok++ : bad++;
  words.add(got.answer); rules.add(cs.rule);
  console.log(`${match ? 'match   ' : 'MISMATCH'} ${cs.id}: ${got.answer}, ${got.rule}${got.qualifiers.length ? ' (' + got.qualifiers.join(', ') + ')' : ''}${got.reason ? ': ' + got.reason : ''}${got.owed ? ' ' + JSON.stringify(got.owed) : ''}`);
  if (!match) console.log('         expected: ' + JSON.stringify(cs.expect));
}
console.log(`\n${V.cases.length} cases: ${ok} match, ${bad} do not.`);
console.log(`Answer words given: ${[...words].sort().join(', ')} (${words.size} of 7).`);
console.log(`Rules named by a case: ${[...rules].sort().join(', ')}.`);
process.exit(bad ? 1 : 0);
