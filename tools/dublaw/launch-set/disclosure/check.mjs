// Disclosure, draft 1: a checker of its vectors.
// It checks that the text (reports/dubsar/dublaw/wave-4/H/disclosure-draft-1.md) and its
// vectors agree. It is NOT a verifier of the core: it applies this cMIP's rules (DS-1 to
// DS-9) to acts written as JSON, with the other tasks' answers given. It answers consent
// only; whether a reader may in fact read a report is the MICS's (stand-ins/data-path-gate.md).
// Built on Agreements draft 26 (tagged hash c60cc43f...), a draft, not a frozen core.
// Run from the repository root: node tools/dublaw/launch-set/disclosure/check.mjs [vectors.json]
import { readFileSync } from 'node:fs';
import { same } from '../legs-calls-part/check.mjs';

const KIND = 'disclosure';
const isDisclosure = (a) => a.type === 'Statement' && a.kind && a.kind.cmip === KIND;
const reportsOf = (D, acts) => (D.relies_on || []).filter((id) => acts.some((a) => a.id === id && a.type === 'Statement' && a.kind && a.kind.cmip === 'leg-report')).sort();
const key = (D, acts) => JSON.stringify([reportsOf(D, acts), (D.content || {}).readers]);

// K3: does this disclosure, made for an agreement under its Terms, count in its parties' names?
function counts(D, acts, given) {
  if ((given.forked || []).includes(D.id)) return { answer: 'fork', rule: '5.7.2', reason: 'a tip of its signer\'s forked line: answered by the verifier first' };
  if (!isDisclosure(D)) return { answer: 'not valid', rule: 'DS-9', reason: 'not a Statement of this kind' };
  if (!reportsOf(D, acts).length) return { answer: 'not valid', rule: 'DS-1', reason: 'it names no report in `relies_on`' };
  const x = D.for;
  const T = acts.find((a) => a.id === x && a.type === 'Terms');
  if (!T || (given.not_held || []).includes(x)) return { answer: 'unchecked', rule: '5.6.1(b)', reason: `the Terms of ${x} are not held` };
  if (D.under !== x) return { answer: 'not valid', rule: '5.1.2', reason: 'made for an agreement under other Terms than its own' };
  const state = (given.terms_state || {})[x] || 'complete';
  if (state === 'not complete') return { answer: 'not valid', rule: '5.6.1(b)', reason: 'the Terms that give the power are not complete' };
  if (state === 'ended_before') return { answer: 'not valid', rule: '5.6.4', reason: 'made after the agreement that gives the power ended' };
  const power = (T.powers || []).find((p) => p.sort === KIND && p.cmip === KIND);
  if (!power) return { answer: 'not valid', rule: '5.6.1(b)', reason: 'these Terms give no power for this kind' };
  if ((given.cmips_not_held || []).includes(KIND)) return { answer: 'unchecked', rule: 'DS-2', reason: 'this cMIP is not held' };
  const signers = T.parties.map((q, i) => (q.signer ? i : -1)).filter((i) => i >= 0);
  const members = (power.params.members || signers).filter((i) => T.parties[i] && T.parties[i].signer).map((i) => T.parties[i].signer);
  const k = key(D, acts);
  const support = new Set(acts.filter((a) => isDisclosure(a) && a.for === x && a.under === x && key(a, acts) === k && !(given.forked || []).includes(a.id) && members.includes(a.signer)).map((a) => a.signer));
  const n = members.length, s = support.size, rule = power.params.rule;
  const need = rule === 'every' ? n : rule === 'majority' ? Math.floor(n / 2) + 1 : power.params.k;
  if (s >= need) return { answer: 'valid', rule: 'DS-2', qualifier: 'as shown', ground: { support: s, of: n } };
  return { answer: 'not valid', rule: 'DS-2', qualifier: 'as shown', reason: `${s} of ${n} members, ${need} needed`, ground: { support: s, of: n } };
}

function consent(R, P, acts, given) {
  const cls = (given.class || {})[P];
  const own = acts.filter((a) => isDisclosure(a) && a.signer === P && !a.for && reportsOf(a, acts).includes(R));
  if (own.some((a) => (given.forked || []).includes(a.id))) return { answer: 'fork', rule: '5.7.2', reason: 'its own disclosure is a tip of a forked line' };
  if (own.length) return { answer: 'valid', rule: cls === 'holder' ? 'DS-5' : 'DS-4', ground: { by: 'own act' } };
  if (cls === 'holder') {
    const given_power = (given.holder_power || {})[P];
    const madeFor = acts.filter((a) => isDisclosure(a) && a.for === P && reportsOf(a, acts).includes(R));
    if (given_power && madeFor.length) return { answer: 'valid', rule: 'DS-5', ground: { by: 'a power the holder gave in an act of their own' } };
    return { answer: 'not valid', rule: 'DS-5', qualifier: 'as shown', reason: 'a filling\'s holder consents only by an act of their own, or under a power they gave (5.6.1(b), 5.10.7)' };
  }
  let unchecked = null;
  for (const D of acts.filter((a) => isDisclosure(a) && a.for && reportsOf(a, acts).includes(R))) {
    const T = acts.find((a) => a.id === D.for && a.type === 'Terms');
    if (T && !T.parties.some((q) => q.signer === P)) continue;
    const c = counts(D, acts, given);
    if (c.answer === 'valid') {
      const voted = acts.some((a) => isDisclosure(a) && a.signer === P && a.for === D.for && key(a, acts) === key(D, acts));
      return { answer: 'valid', rule: 'DS-4', qualifier: 'as shown', ground: { by: voted ? 'the power, with an act of their own' : 'the power, with no act of their own' } };
    }
    if (c.answer === 'unchecked' || c.answer === 'fork') unchecked = c;
  }
  if (unchecked) return { answer: 'unchecked', rule: 'DS-4', reason: unchecked.reason };
  return { answer: 'not valid', rule: 'DS-7', qualifier: 'as shown', reason: 'no act that counts in their name consents' };
}

export function evaluate(c) {
  const { acts, given = {}, question: q } = c;
  if (q.ask === 'counts') return counts(acts.find((a) => a.id === q.statement), acts, given);
  if (q.ask === 'consent') return consent(q.report, q.person, acts, given);
  if (q.ask === 'may_read') return { answer: 'unchecked', rule: 'DS-8', reason: 'whether a reader may read is the MICS\'s, not this cMIP\'s: stand-ins/data-path-gate.md' };
  if (q.ask === 'beyond_leg') {
    const rs = ((given.sides || {})[q.report] || []).map((p) => consent(q.report, p, acts, given));
    if (rs.some((r) => r.answer === 'not valid')) return { answer: 'not valid', rule: 'DS-6', qualifier: 'as shown', reason: 'not every side asked consents' };
    if (rs.some((r) => r.answer !== 'valid')) return { answer: 'unchecked', rule: 'DS-6', reason: 'a side\'s consent is unchecked' };
    return { answer: 'valid', rule: 'DS-6', qualifier: 'as shown', ground: { sides: rs.length } };
  }
  return { answer: 'unchecked', rule: 'none', reason: `unknown question ${q.ask}` };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const file = process.argv[2] || 'reports/dubsar/dublaw/wave-4/H/vectors/disclosure.json';
  const V = JSON.parse(readFileSync(file, 'utf8'));
  let ok = 0;
  for (const c of V.cases) {
    const g = evaluate(c);
    const m = same(c.expected, g);
    if (m) ok++;
    console.log(`${m ? 'match' : 'MISMATCH'}  ${c.id}  ${g.answer}${g.qualifier ? ', ' + g.qualifier : ''} (${g.rule})${g.reason ? ' — ' + g.reason : ''}`);
  }
  console.log(`\n${ok} of ${V.cases.length} cases match`);
  process.exit(ok === V.cases.length ? 0 : 1);
}
