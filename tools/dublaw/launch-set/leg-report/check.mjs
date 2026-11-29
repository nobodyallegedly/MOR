// The leg report, draft 1: a checker of its vectors.
// It checks that the text (reports/dubsar/dublaw/wave-4/H/leg-report-draft-1.md) and its
// vectors agree. It is NOT a verifier of the core: it applies this kind's rules (LR-1 to
// LR-10) to acts written as JSON, with the other tasks' answers given. It reads the legs
// of the Terms through the legs and calls part's checker, as the text says (LR-1).
// Built on Agreements draft 26 (tagged hash c60cc43f...), a draft, not a frozen core.
// Run from the repository root: node tools/dublaw/launch-set/leg-report/check.mjs [vectors.json]
import { readFileSync } from 'node:fs';
import { legsOf, resolve, same } from '../legs-calls-part/check.mjs';

const DOER_LINES = ['received', 'passed_on', 'own_part', 'kept', 'owed'];
const RECEIVING_LINES = ['received'];

function answersCall(c) {
  const { acts, given = {}, question: q } = c;
  const S = acts.find((a) => a.id === q.statement);
  if ((given.forked || []).includes(S.id)) return { answer: 'fork', rule: '5.7.2', reason: 'the report is a tip of its signer\'s forked line: answered by the verifier first' };
  const T = acts.find((a) => a.id === S.terms && a.type === 'Terms');
  if (!T || (given.not_held || []).includes(S.terms)) return { answer: 'unchecked', rule: 'LR-1', reason: 'the Terms its `terms` names are not held' };
  if ((given.cmips_not_held || []).includes(T.body.cmip)) return { answer: 'unchecked', rule: 'LR-1', reason: 'the K1 cMIP that carries the legs part is not held' };
  const end = (given.ending || {})[T.id];
  if (end && end.ended) {
    if (end.order === 'after') return { answer: 'not valid', rule: 'LR-9', reason: 'shown after the ending: it counts under nothing (5.5.3, 5.13.4)' };
    if (end.order === 'none') return { answer: 'not shown', rule: 'LR-9', reason: 'no order shown against the ending (5.13.4)' };
  }
  const legs = legsOf(T, given);
  const { leg, side, lines = [] } = S.content || {};
  const l = legs[leg];
  if (!l) return { answer: 'not valid', rule: 'LR-1', reason: `no leg ${leg} in the legs part of ${T.id}` };
  const call = l.call || (l.what === 'pay' ? 'receiving' : 'none');
  if (!(call === side || (call === 'both' && ['doer', 'receiving'].includes(side)))) return { answer: 'not valid', rule: 'LR-2', reason: `the call of leg ${leg} does not ask the ${side} side (${call})` };
  const r = resolve(T, side === 'doer' ? l.doer : l.to, acts, given);
  if (r.unchecked) return { answer: 'unchecked', rule: 'LR-3', reason: r.unchecked };
  if (r.none) return { answer: 'not valid', rule: 'LR-3', reason: r.none };
  const ok = r.side.some((s) => {
    if (s.signer || s.holder) return !S.for && (s.signer || s.holder) === S.signer;
    if (s.agreement) return S.for === s.agreement && S.under === s.agreement;
    return false;
  });
  if (!ok) return { answer: 'not valid', rule: 'LR-3', reason: 'signed by another than the side its content names' };
  const agr = r.side.find((s) => s.agreement && S.for === s.agreement);
  if (agr) {
    const sig = (given.agreement_signature || {})[S.id];
    if (sig === 'unchecked' || sig === undefined) return { answer: 'unchecked', rule: 'LR-3', reason: 'whether the agreement signed it (5.1.2) is unchecked' };
    if (sig !== 'valid') return { answer: 'not valid', rule: 'LR-3', reason: 'not the agreement\'s signature (5.1.2)' };
  }
  const allowed = side === 'doer' ? DOER_LINES : RECEIVING_LINES;
  for (const x of lines) if (!allowed.includes(x.line)) return { answer: 'not valid', rule: 'LR-4', reason: `a ${side} report carries a line "${x.line}": each side reports its own half` };
  const fields = new Set([...(S.relies_on || []), ...(S.settlement ? [S.settlement] : [])]);
  for (const x of lines) if (x.by && !fields.has(x.by)) return { answer: 'not valid', rule: 'LR-5', reason: `line "${x.line}" names ${x.by} in content only: no knot` };
  for (const x of lines) if (x.by && (!acts.some((a) => a.id === x.by) || (given.not_held || []).includes(x.by))) return { answer: 'unchecked', rule: 'LR-6', reason: `${x.by}, named by line "${x.line}", is not held` };
  return { answer: 'valid', rule: 'LR-2', ground: { leg, side } };
}

export function evaluate(c) {
  const { acts, given = {}, question: q } = c;
  if (q.ask === 'sums') return { answer: 'unchecked', rule: 'LR-7', reason: 'the amounts are DubPay\'s: stand-ins/leg-report-money-lines.md' };
  const a = answersCall(c);
  if (q.ask === 'answers_call' || a.answer !== 'valid') return a;
  if (q.ask === 'confirmation') {
    const S = acts.find((x) => x.id === q.statement);
    const T = acts.find((x) => x.id === S.terms);
    const l = legsOf(T, given)[S.content.leg];
    if (l.what !== 'pay' || S.content.side !== 'receiving') return { answer: 'not valid', rule: 'LR-8', reason: 'not a receiving side\'s report on a paying leg' };
    if (!S.settlement) return { answer: 'not valid', rule: 'LR-8', reason: 'it names no settlement in `settlement`' };
    const R = acts.find((x) => x.id === S.settlement);
    if (!R || (given.not_held || []).includes(S.settlement)) return { answer: 'unchecked', rule: 'LR-8', reason: 'the settlement it names is not held' };
    if (R.fulfils !== T.id) return { answer: 'not valid', rule: 'LR-8', reason: `the settlement fulfils ${R.fulfils}, not these Terms (DubPay S5)` };
    return { answer: 'valid', rule: 'LR-8', ground: { settlement: R.id } };
  }
  return { answer: 'unchecked', rule: 'none', reason: `unknown question ${q.ask}` };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const file = process.argv[2] || 'reports/dubsar/dublaw/wave-4/H/vectors/leg-report.json';
  const V = JSON.parse(readFileSync(file, 'utf8'));
  let ok = 0;
  for (const c of V.cases) {
    const g = evaluate(c);
    const m = same(c.expected, g);
    if (m) ok++;
    console.log(`${m ? 'match' : 'MISMATCH'}  ${c.id}  ${g.answer} (${g.rule})${g.reason ? ' — ' + g.reason : ''}`);
  }
  console.log(`\n${ok} of ${V.cases.length} cases match`);
  process.exit(ok === V.cases.length ? 0 : 1);
}
