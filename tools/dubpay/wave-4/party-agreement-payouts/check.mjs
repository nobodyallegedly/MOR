// party-agreement-payouts, draft 1: the checker of its vectors.
// NOT A VERIFIER OF THE CORE. It checks that the cMIP's text and its vectors
// agree: it reads the vectors, applies the cMIP's rules PA-R1 to PA-R14 as code,
// and prints each case's answer and whether it matches. Everything the grammar
// of Agreements draft 26 or another cMIP answers (completion, endings, a
// party agreement's signature, forks, order, a rail's verification) is GIVEN in
// each case, never computed here. Built on Agreements draft 26 (tagged hash
// c60cc43f...), a draft, not a frozen core. "Agreements is not to be used bare."
// DubPay, wave 4, session D. Node, no dependency. Run from the repository root:
//   node tools/dubpay/wave-4/party-agreement-payouts/check.mjs
import { readFileSync } from 'node:fs';

const CMIP = 'party-agreement-payouts';
const VECTORS = 'reports/dubsar/dubpay/wave-4/D/party-agreement-payouts/vectors/party-agreement-payouts.json';
const path = process.argv[2] || VECTORS;
const doc = JSON.parse(readFileSync(path, 'utf8'));

const ans = (answer, rule, extra = {}) => ({ answer, checked_under: CMIP, rule, ...extra });

function run(c) {
  const acts = c.acts || [];
  const g = c.given || {};
  const byId = Object.fromEntries(acts.map(a => [a.id, a]));
  const B = byId[c.ask.terms];
  const ended = r => (g.ended && g.ended[r]) || 'not valid'; // absent: not ended, as shown
  const afterEnd = (id, root) => ((g.after_ending || {})[id] || []).includes(root);
  const forked = id => (g.forked_tips || []).includes(id);

  // PA-R14: the verifier lacks this cMIP.
  if (g.cmip_held === false) return ans('unchecked', 'PA-R14', { reason: 'the verifier lacks this cMIP' });

  // PA-R1: parameters out of form.
  const p = B && B.body && B.body.cmip === CMIP ? B.body.params : null;
  const form = () => {
    if (!p || typeof p !== 'object') return 'no parameters';
    if (!p.receiver || typeof p.receiver.agreement !== 'string') return 'no receiver naming an agreement';
    if (!B.parties.some(x => x.agreement === p.receiver.agreement)) return 'the receiver is not one of these Terms’ parties';
    if (!Number.isInteger(p.payer) || !B.parties[p.payer] || !B.parties[p.payer].signer) return 'no payer named as a signer';
    if (!Array.isArray(p.dues) || p.dues.length === 0) return 'no dues';
    for (const d of p.dues) if (!d.id || !d.amount || typeof d.amount.unit !== 'string' || !Number.isInteger(d.amount.value)) return 'a due out of form';
    if (B.amount) {
      if (p.dues.some(d => d.amount.unit !== B.amount.unit)) return 'a due in another unit than the price';
      if (p.dues.reduce((s, d) => s + d.amount.value, 0) !== B.amount.value) return 'the dues do not sum to the price';
    }
    if (!['hold', 'pay_receiver_as_named'].includes(p.after_party_end)) return 'after_party_end out of form';
    if (!['owed_back', 'pay_receiver_as_named'].includes(p.at_deal_end)) return 'at_deal_end out of form';
    if (p.hold) {
      if (!Array.isArray(p.hold.release_by) || p.hold.release_by.length === 0) return 'release_by empty';
      if (p.hold.holder !== null && !(B.parties[p.hold.holder] && B.parties[p.hold.holder].signer)) return 'a holder not named as a signer';
    }
    return null;
  };
  const bad = form();
  if (bad) return ans('not valid', 'PA-R1', { reason: bad });
  const A = p.receiver.agreement;
  const due = id => p.dues.find(d => d.id === id);
  const payerId = B.parties[p.payer].signer;

  // Acts that count in a position's name, within B (5.6.1, 5.1.2 given).
  const countsFor = (s, pos) => {
    const party = B.parties[pos];
    if (forked(s.id)) return false; // 5.7.2, 5.12.3: a tip counts for nothing while the fork stands
    if (party.signer) return !s.for && s.signer === party.signer;
    if (party.agreement) {
      if (s.for !== party.agreement) return false;
      if (afterEnd(s.id, party.agreement)) return false; // PA-R8: an ended agreement signs no more (5.1.2, 5.6.4)
      return (g.agreement_signature || {})[s.id] === 'valid';
    }
    return false; // a role never signs for B here
  };
  const within = kindName => acts.filter(s => s.act === 'Statement' && s.terms === B.id && s.kind && s.kind.cmip === kindName);
  const kindHeld = k => (g.kinds_held || []).includes(k);

  // PA-R2: the payee.
  function payee() {
    const At = byId[A];
    if (!At) return ans('unchecked', 'PA-R2', { reason: 'the party agreement’s Terms are not held' });
    const parts = (g.k1_parts || {})[A];
    if (parts === undefined) return ans('unchecked', 'PA-R2', { reason: 'the verifier lacks the party agreement’s K1 cMIP' });
    const r = parts.receiver;
    if (!r) return ans('not valid', 'PA-R2', { reason: 'the party agreement’s words name no receiver' });
    if (r.agreement) return ans('unchecked', 'PA-R2', { reason: 'its receiver is itself an agreement: one level' });
    if (!At.parties.some(x => x.signer === r.signer)) return ans('not valid', 'PA-R2', { reason: 'its receiver is not one of its signers' });
    return ans('valid', 'PA-R2', { to: r.signer });
  }

  // PA-R3: whether a due is due.
  function isDue(d) {
    const comp = (g.complete || {})[B.id] || 'valid';
    if (comp === 'unchecked') return ans('unchecked', 'PA-R3', { reason: 'the completion is unchecked' });
    if (comp !== 'valid') return ans('not shown', 'PA-R3', { qualifier: 'as shown', reason: 'the deal is not shown complete' });
    if (d.when === 'on_complete') return null;
    if (!kindHeld(d.when.kind)) return ans('unchecked', 'PA-R3', { reason: 'the verifier lacks the K7 kind that makes it due' });
    const ss = within(d.when.kind).filter(s => s.content && s.content.due === d.id && !afterEnd(s.id, B.id));
    const ok = d.when.by.every(pos => ss.some(s => countsFor(s, pos)));
    if (!ok) return ans('not shown', 'PA-R3', { qualifier: 'as shown', reason: 'the act that makes it due is not held in every name' });
    return null;
  }

  // PA-R7 (with R8, R10): whether a held sum is released, and to whom.
  function released(d) {
    if (!p.hold) return ans('not valid', 'PA-R7', { reason: 'nothing is held under these parameters' });
    const k = p.hold.release_kind;
    if (!kindHeld(k)) return ans('unchecked', 'PA-R7', { reason: 'the verifier lacks the release kind' });
    const all = within(k).filter(s => s.content && s.content.due === d.id);
    const inTime = all.filter(s => !afterEnd(s.id, B.id));
    const complete = [];
    for (const to of ['payee', 'payer']) {
      const grp = inTime.filter(s => s.content.to === to);
      if (grp.length && p.hold.release_by.every(pos => grp.some(s => countsFor(s, pos)))) complete.push({ to, grp });
    }
    if (complete.length > 1) return ans('fork', 'PA-R7', { reason: 'two releases, each signed in every name, no order shown' });
    if (complete.length === 1) {
      const { to, grp } = complete[0];
      const disputed = grp.some(s => (g.rests_on_set_aside || []).includes(s.id));
      let target;
      if (to === 'payer') target = payerId;
      else { const pe = payee(); if (pe.answer !== 'valid') return pe; target = pe.to; }
      return ans('valid', 'PA-R7', { qualifier: disputed ? 'disputed' : 'as shown', to: target, released_to: to });
    }
    if (all.length && !inTime.length) return ans('not valid', 'PA-R10', { reason: 'made within the deal after its ending: counts for nothing (5.5.3)' });
    const needsA = p.hold.release_by.some(pos => B.parties[pos].agreement === A);
    const aHas = inTime.some(s => s.for === A && countsFor(s, B.parties.findIndex(x => x.agreement === A)));
    if (needsA && !aHas && ended(A) === 'valid') return ans('not valid', 'PA-R8', { qualifier: 'as shown', reason: 'the party agreement has ended and signs no more; its release cannot be given' });
    return ans('not shown', 'PA-R7', { qualifier: 'as shown', reason: 'a signature the release needs is not held' });
  }

  // PA-R4, R5, R6, R8, R10: to whom the payer pays a due now.
  function pay(d) {
    if (ended(B.id) === 'valid') return ans('not valid', 'PA-R10', { reason: 'the deal has ended; where a due goes is PA-R10’s, not a new payment' });
    if (ended(B.id) === 'unchecked') return ans('unchecked', 'PA-R10', { reason: 'whether the deal has ended is unchecked' });
    const nd = isDue(d); if (nd) return nd;
    if (p.hold && p.hold.holder !== null) return ans('valid', 'PA-R6', { qualifier: 'as shown', to: B.parties[p.hold.holder].signer, into: 'hold' });
    if (p.hold && p.hold.holder === null) {
      const r = released(d);
      if (!(r.answer === 'valid' && r.released_to === 'payee')) return ans('not valid', 'PA-R6', { reason: 'held by the payer until released to the payee' });
    }
    return direct(d);
  }
  function direct(d) {
    const pe = payee(); if (pe.answer !== 'valid') return pe;
    const accepted = p.accept_party_conditions || [];
    const cond = byId[A].condition ? byId[A].condition.cmip : 'default';
    if (accepted.length && !accepted.includes(cond)) return ans('not valid', 'PA-R4', { reason: 'the party agreement’s ending condition is not one the payer accepts' });
    const e = ended(A);
    if (e === 'unchecked') return ans('unchecked', 'PA-R5', { reason: 'whether the party agreement has ended is unchecked' });
    if (e === 'valid') {
      if (p.after_party_end === 'hold') return ans('not valid', 'PA-R8', { qualifier: 'as shown', reason: 'the party agreement has ended; the due is held' });
      return ans('valid', 'PA-R8', { qualifier: 'as shown', to: pe.to });
    }
    return ans('valid', 'PA-R6', { qualifier: 'as shown', to: pe.to });
  }

  // PA-R10, R8, R11: where a held or owed sum goes now.
  function goes(d) {
    const eB = ended(B.id), eA = ended(A);
    if (eB === 'unchecked' || eA === 'unchecked') return ans('unchecked', 'PA-R5', { reason: 'an ending is unchecked' });
    if (p.hold) { const r = released(d); if (r.answer === 'valid' || r.answer === 'fork' || r.answer === 'unchecked') return r; }
    if (eB === 'valid') {
      if (p.at_deal_end === 'owed_back') return ans('valid', 'PA-R10', { qualifier: 'as shown', to: payerId, reason: 'owed back to the payer' });
      const pe = payee(); if (pe.answer !== 'valid') return pe;
      return ans('valid', 'PA-R10', { qualifier: 'as shown', to: pe.to });
    }
    if (eA === 'valid') {
      if (p.after_party_end === 'pay_receiver_as_named') { const pe = payee(); if (pe.answer !== 'valid') return pe; return ans('valid', 'PA-R8', { qualifier: 'as shown', to: pe.to }); }
      if (!B.condition) return ans('not shown', 'PA-R11', { qualifier: 'as shown', reason: 'held; the deal cannot end by its default without the ended agreement’s act' });
      return ans('not shown', 'PA-R8', { qualifier: 'as shown', reason: 'held until the deal ends' });
    }
    if (p.hold) return ans('not shown', 'PA-R7', { qualifier: 'as shown', reason: 'held, not released' });
    return pay(d);
  }

  // PA-R12, R9, R13: whether a Money act is a payment of a due under this cMIP.
  function payout(id, d) {
    const m = byId[id];
    const payerOf = m.act === 'Claim' ? m.signer : m.payer;
    if ((g.fillings || []).some(f => f.signer === payerOf)) return ans('not valid', 'PA-R13', { reason: 'an unknown party’s payment, under the Terms its proof names', fillings_not_reached: true });
    if (m.fulfils !== B.id) return ans('not valid', 'PA-R12', { reason: 'it names other Terms in fulfils' });
    const v = (g.verification || {})[id] || 'valid';
    if (v === 'pending' || v === 'unknown') return ans('unchecked', 'PA-R12', { reason: 'its verification answer is ' + v });
    if (v !== 'valid') return ans('not valid', 'PA-R12', { reason: 'its verification answer is ' + v });
    const successor = acts.find(t => t.act === 'Terms' && (t.closing_pointer || []).includes(A) && ((g.k1_parts || {})[t.id] || {}).receiver && g.k1_parts[t.id].receiver.signer === m.payee);
    if (successor) return ans('not valid', 'PA-R9', { reason: 'paid to the receiver of an agreement that closed the party agreement: a closing pointer is no continuation' });
    if (m.amount.unit !== d.amount.unit) return ans('not valid', 'PA-R12', { reason: 'another unit' });
    const holder = p.hold && p.hold.holder !== null ? B.parties[p.hold.holder].signer : null;
    if (holder && payerOf === payerId && m.payee === holder) {
      return m.amount.value === d.amount.value ? ans('valid', 'PA-R12', { into: 'hold' }) : ans('not valid', 'PA-R12', { reason: 'not the due’s amount' });
    }
    let target;
    if (holder && payerOf === holder) { const r = goes(d); if (r.answer !== 'valid') return ans(r.answer === 'unchecked' ? 'unchecked' : 'not valid', 'PA-R12', { reason: 'the hold is not released: ' + r.reason }); target = r.to; }
    else { const r = pay(d); if (r.answer !== 'valid') return ans(r.answer === 'unchecked' ? 'unchecked' : 'not valid', 'PA-R12', { reason: 'not payable now: ' + r.reason }); target = r.to; }
    if (m.payee !== target) return ans('not valid', 'PA-R12', { reason: 'paid to another than the one this cMIP names' });
    const fee = (g.rail_fee || {})[id] || 0;
    const net = holder && payerOf === holder ? d.amount.value - fee : d.amount.value;
    if (m.amount.value !== net) return ans('not valid', 'PA-R12', { reason: 'not the due’s amount' });
    return ans('valid', 'PA-R12', { qualifier: 'as shown', to: target });
  }

  const q = c.ask;
  const d = due(q.due);
  if (!d) return ans('not valid', 'PA-R1', { reason: 'no such due' });
  if ('payee' in q) return payee();
  if ('pay' in q) return pay(d);
  if ('released' in q) return released(d);
  if ('goes' in q) return goes(d);
  if ('payout' in q) return payout(q.payout, d);
  throw new Error('unknown question in ' + c.id);
}

let match = 0, miss = 0;
const words = {}, rules = new Set(), quals = new Set();
for (const c of doc.cases) {
  const got = run(c);
  const ok = Object.keys(c.expect).every(k => JSON.stringify(c.expect[k]) === JSON.stringify(got[k]));
  ok ? match++ : miss++;
  words[got.answer] = (words[got.answer] || 0) + 1;
  rules.add(got.rule); if (got.qualifier) quals.add(got.qualifier);
  console.log(`${ok ? 'match   ' : 'MISMATCH'} ${c.id}  ${got.answer}${got.qualifier ? ', ' + got.qualifier : ''}  (${got.rule})${got.to ? ' to ' + got.to : ''}${ok ? '' : '\n         expected ' + JSON.stringify(c.expect) + '\n         got      ' + JSON.stringify(got)}`);
}
const all = Array.from({ length: 14 }, (_, i) => 'PA-R' + (i + 1));
const uncovered = all.filter(r => !rules.has(r));
console.log(`\n${doc.cases.length} cases, ${match} match, ${miss} mismatch`);
console.log('answer words: ' + Object.entries(words).map(([w, n]) => `${w} ${n}`).join(', '));
console.log('qualifiers: ' + [...quals].join(', '));
console.log('rules named: ' + all.filter(r => rules.has(r)).length + ' of 14' + (uncovered.length ? '; not named: ' + uncovered.join(', ') : ''));
process.exit(miss || uncovered.length ? 1 : 0);
