#!/usr/bin/env node
// Fork resolver, draft 1: the checker of its text against its vectors.
//
// THIS IS NOT A VERIFIER OF THE CORE. It does not check Agreements draft 26,
// reads no bytes and checks no signature. It checks that the cMIP's text
// (reports/dubsar/dublaw/wave-4/F/fork-resolver-draft-1.md) and its vectors
// agree: it applies the cMIP's rules FR-1 to FR-9 as code, inside a small frame
// of draft 26's fork rules (5.4.5, 5.5.5, 5.6.1(b), 5.6.4, 5.7.1, 5.7.2,
// 5.12.3 to 5.12.8, 5.13.3) as this session reads them, to made-up acts written
// in draft 26's field names. Where the frame rests on a lean, the text marks it
// INFERRED. Stand-ins (the ending condition, a spot's filling, anchoring, the
// stated where) are read from the case's "facts", never computed.
// Built on Agreements draft 26 (tagged hash c60cc43f...), a draft, not a frozen core.
//
// Run: node tools/dublaw/launch-set/fork-resolver/check.mjs [vectors.json]
// No dependency. Exit code 0 when every case matches, 1 otherwise.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const FILE = process.argv[2] ||
  resolve(here, '../../../../reports/dubsar/dublaw/wave-4/F/vectors/fork-resolver-vectors.json');
const CMIP = 'test:fork-resolver-d1';
const NAME = 'fork resolver, draft 1';
const KOFN = 'stand-in:ending-k-of-known';

// ---------- the world of one case ----------
function world(c, bases) {
  const acts = new Map();
  let facts = {};
  // a case, or a base, may stand on a base; a later act of the same id replaces
  const layer = (x) => {
    if (x.base) {
      if (!bases[x.base]) throw new Error(`unknown base ${x.base}`);
      layer(bases[x.base]);
    }
    for (const a of x.acts || []) acts.set(a.id, a);
    for (const id of x.remove || []) acts.delete(id);
    for (const [k, v] of Object.entries(x.facts || {})) {
      if (Array.isArray(v)) facts[k] = [...(facts[k] || []), ...v];
      else if (v && typeof v === 'object') facts[k] = { ...(facts[k] || {}), ...v };
      else facts[k] = v;
    }
  };
  layer(c);
  const away = new Set(facts.not_at_where || []); // stand-in: the K9 answer (5.8.2)
  const W = {
    facts,
    get: (id) => (acts.has(id) && !away.has(id) ? acts.get(id) : undefined),
    all: () => [...acts.values()].filter((a) => !away.has(a.id)),
  };
  return W;
}

const isTerms = (a) => a && a.type === 'Terms';
const agreementOf = (a) => (isTerms(a) ? a.id : a.terms);
const signerParties = (T) => (T.parties || []).filter((p) => p.signer).map((p) => p.signer);
const posOf = (T, s) => (T.parties || []).findIndex((p) => p.signer === s);

// Knots (5.13.1): every fingerprint in a field. `body` is left out: the Text acts
// are not in the vectors (stand-in: Text), and the frame does not follow them.
function namings(a) {
  const one = ['terms', 'under', 'previous', 'continues'].map((f) => a[f]).filter(Boolean);
  const many = ['relies_on', 'closing_pointer', 'resolves'].flatMap((f) => a[f] || []);
  const below = a.layer_below && a.layer_below.prev ? [].concat(a.layer_below.prev) : [];
  return [...one, ...many, ...below];
}

// "Shown after" (5.13.3): true, false, or 'unchecked' where a named act is not held.
function shownAfter(W, b, a) {
  const seen = new Set([b]);
  const stack = [b];
  let missing = false;
  while (stack.length) {
    const act = W.get(stack.pop());
    if (!act) { missing = true; continue; }
    for (const n of namings(act)) {
      if (n === a) return true;
      if (!seen.has(n)) { seen.add(n); stack.push(n); }
    }
  }
  return missing ? 'unchecked' : false;
}

function assentsTo(W, T) {
  return [T, ...W.all().filter((a) => a.type === 'Statement' && a.kind === 'assent' && a.terms === T.id)];
}
function assentOf(W, T, s) {
  return assentsTo(W, T).find((a) => a.signer === s);
}

// ---------- the three forks draft 26 sees (5.12.2) ----------
function lineForks(W, X) {
  const groups = new Map();
  for (const a of W.all().filter((a) => agreementOf(a) === X)) {
    const k = `${a.signer}|${a.previous ?? ''}`;
    if (!groups.has(k)) groups.set(k, []);
    groups.get(k).push(a);
  }
  const out = [];
  for (const [k, g] of groups) {
    if (g.length < 2) continue;
    const own = (a) => a.kind === 'resolve' && !a.for;
    const plain = g.filter((a) => !own(a));
    const tips = [...plain];
    // a signer's own resolve that does not name every other act is one more tip (5.12.4)
    for (const r of g.filter(own)) if (!plain.every((t) => (r.resolves || []).includes(t.id))) tips.push(r);
    if (tips.length >= 2) {
      const [signer, prev] = k.split('|');
      out.push({ cls: 'line', agreement: X, signer, shared: prev || null, tips: tips.map((t) => t.id) });
    }
  }
  return out;
}

function endingSigners(W, X, Ti) {
  const known = new Set(signerParties(W.get(X)));
  return assentsTo(W, Ti).filter((a) => known.has(a.signer));
}
function meets(W, X, list) {
  const T = W.get(X);
  const got = new Set(list.map((a) => a.signer));
  if (!T.condition) return signerParties(T).every((s) => got.has(s)); // 5.5.2(e), by default
  if (T.condition.cmip === KOFN) return got.size >= T.condition.params.k; // stand-in K4
  return null;
}
const endingActs = (W, X) => W.all().filter((a) => isTerms(a) && (a.closing_pointer || []).includes(X));

// B is shown after acts enough for A to meet X's ending condition (5.5.5)
function laterThan(W, X, B, A) {
  const after = [];
  let unc = false;
  for (const a of endingSigners(W, X, A)) {
    const s = shownAfter(W, B.id, a.id);
    if (s === true) after.push(a);
    else if (s === 'unchecked') unc = true;
  }
  if (meets(W, X, after) === true) return true;
  return unc ? 'unchecked' : false;
}

function endingsFork(W, X) {
  const T = W.get(X);
  if (!isTerms(T)) return {};
  const E = endingActs(W, X).filter((Ti) => meets(W, X, endingSigners(W, X, Ti)) === true);
  if (E.length < 2) return { first: E[0] ? E[0].id : null };
  const later = new Set();
  let unc = false;
  for (const A of E) for (const B of E) {
    if (A === B) continue;
    const r = laterThan(W, X, B, A);
    if (r === true) later.add(B.id);
    else if (r === 'unchecked') unc = true;
  }
  const tips = E.filter((e) => !later.has(e.id)).map((e) => e.id);
  if (tips.length >= 2) return { fork: { cls: 'endings', agreement: X, tips }, unchecked: unc };
  if (unc) return { unchecked: true };
  return { first: tips[0], ordered: true };
}

function completionForks(W, X) {
  const T = W.get(X);
  if (!isTerms(T)) return [];
  const out = [];
  for (const cs of W.all().filter((a) => a.kind === 'counter_signature' && a.terms === X)) {
    const others = signerParties(T).filter((s) => s !== cs.signer).map((s) => assentOf(W, T, s)).filter(Boolean);
    const un = [];
    let after = 0;
    for (const o of others) {
      if (shownAfter(W, cs.id, o.id) === true) continue; // before the counter signature
      if (shownAfter(W, o.id, cs.id) === true) after++;
      else un.push(o.id);
    }
    if (un.length) out.push({ cls: 'completion', agreement: X, cs: cs.id, tips: [cs.id, ...un] });
    else if (after) out.push({ cancels: cs.id });
  }
  return out;
}

// ---------- the completion (5.4.1, default only) and the ending (5.5.2) ----------
function complete(W, X, opts = {}) {
  const T = W.get(X);
  if (!T) return 'unchecked';
  if (T.clock && (W.facts.anchoring || {})[T.id] == null) return 'not shown: not yet anchored (5.8.5)';
  for (const c of completionForks(W, X)) {
    if (c.cancels) return 'not shown: an assent it needs is cancelled (5.4.5)';
    if (opts.noResolve) return 'fork';
    const r = resolution(W, c);
    if (r.status !== 'resolved') return 'fork';
    if (r.continues === c.cs) return 'not shown: an assent it needs is cancelled (5.4.5)';
  }
  const lf = lineForks(W, X);
  for (const s of signerParties(T)) {
    const a = assentOf(W, T, s);
    if (!a) return `not shown: no assent of ${s} held`;
    const f = lf.find((f) => f.signer === s && f.tips.includes(a.id));
    if (f && (opts.noResolve || resolution(W, f).status !== 'resolved'))
      return 'not shown: an assent in a forked line counts for nothing (5.7.2)';
  }
  return 'valid';
}

function ended(W, X) {
  const T = W.get(X);
  if (T.condition && T.condition.cmip !== KOFN)
    return { answer: 'unchecked', rule: '5.5.2(g)', reason: 'the verifier lacks the ending condition cMIP' };
  const by = T.condition ? 'stand-in: ending by k of the known parties' : 'the default, by default';
  const ef = endingsFork(W, X);
  if (ef.unchecked) return { answer: 'unchecked', rule: '5.13.3, 5.5.5', reason: 'the order needs an act named and not held' };
  let endAct = ef.first || null;
  if (ef.fork) {
    const r = resolution(W, ef.fork);
    if (r.status === 'unchecked') return { answer: 'unchecked', rule: '§6, 5.12.5', reason: r.reason };
    if (r.status !== 'resolved')
      return { answer: 'fork', rule: '5.5.5, 5.12.3', tips: ef.fork.tips, qualifiers: ['as shown'],
        reason: 'two endings, no order shown: not ended' };
    endAct = r.continues;
  }
  if (!endAct)
    return { answer: T.condition ? 'not valid' : 'not shown', rule: T.condition ? '5.5.2(c)' : '5.5.2(e)',
      reason: 'no act ending it held', qualifiers: ['as shown'], by };
  const E = W.get(endAct);
  const counted = endingSigners(W, X, E);
  for (const f of lineForks(W, E.id)) {
    const mine = counted.find((a) => f.tips.includes(a.id));
    if (!mine) continue;
    const rr = resolution(W, f);
    if (rr.status === 'resolved' && rr.continues === mine.id) continue;
    const post = f.tips.filter((t) => t !== mine.id).every((t) => laterThan(W, X, W.get(t), E) === true);
    if (!post)
      return { answer: 'not shown', rule: '5.12.3', qualifiers: ['as shown'],
        reason: 'a line whose act it counts forked, no order being shown' };
  }
  return { answer: 'valid', rule: T.condition ? '5.5.2(d)' : '5.5.2(e)', by, ending: endAct, qualifiers: ['as shown'] };
}

// an ending of X by acts outside fork F (for 5.6.4)
function endedOutside(W, X, F) {
  const E = endingActs(W, X).filter((Ti) => !F.tips.includes(Ti.id) && meets(W, X, endingSigners(W, X, Ti)) === true);
  return E.length === 1 ? E[0] : null;
}

// ---------- the cMIP: FR-1 to FR-9 ----------
function cmipCheck(W, R, F, P, q) {
  const C = (answer, rule, reason, quals = []) => ({ answer, rule, reason, cmip: NAME, qualifiers: quals });
  if (R.kind !== 'resolve') return C('not valid', 'FR-1', 'not a resolve: this power is for Statements of kind resolve only');
  const cls = F.cls === 'resolves' ? F.parent.cls : F.cls;
  if (!(q.forks || []).includes(cls)) return C('not valid', 'FR-2', `this power is not given for a fork of class ${cls}`);
  if (cls === 'line') {
    if (q.lines_of && !q.lines_of.includes(posOf(P, F.signer)))
      return C('not valid', 'FR-3', `the line of party ${posOf(P, F.signer)} is not among lines_of`);
    if (R.for !== F.signer || R.under !== P.id) return C('not valid', 'FR-4', 'for and under not as this cMIP asks');
  } else if (R.for !== F.agreement || R.under !== F.agreement) {
    return C('not valid', 'FR-4', 'for and under not as this cMIP asks');
  }
  if (q.shape === 'named') {
    const p = (P.parties || [])[q.resolver];
    if (!p || !p.signer) return C('not valid', 'FR-5', `the position ${q.resolver} holds no signer`);
    return p.signer === R.signer
      ? C('valid', 'FR-5', `signed by party ${q.resolver}`)
      : C('not valid', 'FR-5', `not signed by party ${q.resolver}`);
  }
  if (q.shape === 'k_of_n') {
    const among = q.among.map((i) => (P.parties[i] || {}).signer).filter(Boolean);
    if (!among.includes(R.signer)) return C('not valid', 'FR-6', 'its signer is not among the parties named');
    const same = (a) => a.kind === 'resolve' && ['terms', 'for', 'under', 'continues', 'settlement'].every((f) => a[f] === R[f]) &&
      [...(a.resolves || [])].sort().join() === [...(R.resolves || [])].sort().join();
    const signers = new Set(W.all().filter((a) => same(a) && among.includes(a.signer)).map((a) => a.signer));
    return signers.size >= q.k
      ? C('valid', 'FR-6', `${signers.size} of the ${q.k} signatures it needs are held`, ['as shown'])
      : C('not valid', 'FR-6', `${signers.size} of the ${q.k} signatures it needs are held`, ['as shown']);
  }
  if (q.shape === 'computed') {
    const tips = F.tips;
    let scores;
    let quals = [];
    if (q.rule === 'first_anchored') {
      const an = W.facts.anchoring || {};
      const missing = tips.filter((t) => an[t] == null);
      if (missing.length) return C('unchecked', 'FR-7', `no anchoring held for ${missing.join(', ')}`, ['per clock']);
      scores = tips.map((t) => [t, -an[t]]); // earlier anchoring is the higher score
      quals = ['per clock'];
    } else if (q.rule === 'most_assents') {
      if (cls !== 'endings') return C('not valid', 'FR-8', 'most_assents reads two endings only');
      const named = new Set([...(R.relies_on || []), ...tips]);
      const unheld = [...named].filter((id) => !W.get(id));
      if (unheld.length) return C('unchecked', 'FR-8', `named and not held: ${unheld.join(', ')}`);
      scores = tips.map((t) => [t, new Set(endingSigners(W, F.agreement, W.get(t)).filter((a) => named.has(a.id)).map((a) => a.signer)).size]);
    } else return C('not valid', 'FR-7', 'unknown rule');
    const best = Math.max(...scores.map((s) => s[1]));
    let firsts = scores.filter((s) => s[1] === best).map((s) => s[0]);
    if (firsts.length > 1) {
      if (q.tie !== 'lowest_id') return C('not valid', 'FR-9', 'no tip computed: a tie', quals);
      firsts = [firsts.sort()[0]];
    }
    const rule = q.rule === 'first_anchored' ? 'FR-7' : 'FR-8';
    return R.continues === firsts[0]
      ? C('valid', rule, `computes ${firsts[0]}, which it continues`, quals)
      : C('not valid', rule, `computes ${firsts[0]}; it continues ${R.continues}`, quals);
  }
  return C('not valid', 'FR-5', 'unknown shape');
}

// ---------- the grammar around the power (5.12.4, 5.12.5, 5.6.1(b), 5.6.4, 5.7.1) ----------
function judgeResolve(W, R, F) {
  const no = (answer, rule, reason) => ({ ok: false, answer, rule, reason });
  if (!F.tips.every((t) => (R.resolves || []).includes(t))) return no('not shown', '5.12.4', 'not naming every tip');
  if (F.cls === 'line' && !R.for) {
    if (R.signer !== F.signer) return no('not shown', '5.12.4', 'not signed as this rule asks');
    if ((R.previous ?? null) !== F.shared) return no('not shown', '5.12.4', 'not signed as this rule asks: its previous is not the shared act');
    return { ok: true, answer: 'shown', rule: '5.12.4' };
  }
  if (!R.for || !R.under) return no('not shown', '5.12.4, 5.6.3', 'not signed as this rule asks: an act with no for and no under is made in its signer\'s own name, and no power is read');
  if (R.previous) {
    const p = W.get(R.previous);
    if (p && (p.signer !== R.signer || agreementOf(p) !== R.terms))
      return no('invalid', '5.7.1 (§4.4, case 6)', 'its previous names an act of another signer');
  }
  const P = W.get(R.under);
  if (!P) return no('unchecked', '5.6.1(b)', 'the Terms its under names are not held');
  const cls = F.cls === 'resolves' ? F.parent.cls : F.cls;
  if (cls !== 'line' && R.under !== F.agreement) return no('not shown', '5.12.4', 'not made under a power the agreement\'s own Terms give');
  const pw = (P.powers || []).filter((p) => p.sort === 'resolves');
  if (!pw.length) return no('not shown', '5.12.4', 'no power to resolve: the fork stands');
  if (cls === 'line') {
    const s = F.cls === 'resolves' ? F.parent.signer : F.signer;
    if (R.for !== s) return no('not shown', '5.12.5', 'its for does not name the signer whose line forked');
    if ((W.facts.fillings || {})[s] === P.id) return no('not shown', '5.6.1(b), 5.10.7', 'an assent that fills an unknown party\'s spot gives no power');
    if (!signerParties(P).includes(s)) return no('not shown', '5.6.1(b)', 'the Terms its under names do not carry that signer\'s assent as a known party');
    const a = assentOf(W, P, s);
    const tips = F.cls === 'resolves' ? F.parent.tips : F.tips;
    if (!a || tips.includes(a.id)) return no('not shown', '5.6.1(b), 5.7.2', 'that signer\'s assent to the power\'s Terms is in the fork');
  }
  const comp = complete(W, P.id, { noResolve: true });
  if (comp !== 'valid') return no('not shown', '5.6.1(b), 5.1.2', `the power's Terms are not complete (${comp})`);
  const e = endedOutside(W, P.id, F);
  if (e && laterThan(W, P.id, R, e) === true) return no('not shown', '5.6.4', 'made after the power\'s Terms ended');
  let last = null;
  for (const p of pw) {
    if (p.socket.cmip !== CMIP) { last = { answer: 'unchecked', reason: 'a power whose cMIP this checker lacks' }; continue; }
    if ((W.facts.lacks || []).includes(CMIP)) return { ...no('unchecked', '§6, 5.12.5', 'the verifier lacks the cMIP in the power\'s socket'), unchecked: true };
    const c = cmipCheck(W, R, F, P, p.socket.params);
    if (c.answer === 'valid') return { ok: true, answer: 'shown', rule: '5.12.4', power: c };
    last = c;
  }
  if (last.answer === 'unchecked') return { ...no('unchecked', '5.12.5', last.reason), unchecked: true };
  return { ...no('not shown', '5.12.4, 5.12.5', `not signed as this rule asks: ${last.reason}`), power: last };
}

function resolution(W, F) {
  const cands = W.all().filter((a) => a.type === 'Statement' && a.kind === 'resolve' && a.terms === F.agreement &&
    (a.resolves || []).some((t) => F.tips.includes(t)));
  const results = cands.map((R) => ({ R, ...judgeResolve(W, R, F) }));
  const ok = results.filter((r) => r.ok);
  if (!ok.length) {
    const u = results.find((r) => r.unchecked);
    return u ? { status: 'unchecked', reason: u.reason, results } : { status: 'standing', results };
  }
  // 5.12.8, and the lean for two resolves one shown after the other (INFERRED)
  const first = ok.filter((r) => !ok.some((o) => o.R.continues !== r.R.continues && shownAfter(W, r.R.id, o.R.id) === true));
  const conts = new Set(first.map((r) => r.R.continues));
  if (conts.size === 1)
    return { status: 'resolved', continues: [...conts][0], by: first.map((r) => r.R.id),
      later: ok.filter((r) => !first.includes(r)).map((r) => r.R.id), results };
  const F2 = { cls: 'resolves', agreement: F.agreement, tips: first.map((r) => r.R.id), parent: F };
  const r2 = resolution(W, F2);
  if (r2.status === 'resolved')
    return { status: 'resolved', continues: W.get(r2.continues).continues, by: r2.by, via: F2, results };
  return { status: 'standing', resolvesFork: F2, results };
}

function allForks(W) {
  const out = [];
  for (const T of W.all().filter(isTerms)) {
    out.push(...lineForks(W, T.id));
    const ef = endingsFork(W, T.id);
    if (ef.fork) out.push(ef.fork);
    out.push(...completionForks(W, T.id).filter((c) => c.cls));
  }
  return out;
}

function builtOn(W, t) {
  const S = new Set();
  let changed = true;
  while (changed) {
    changed = false;
    for (const a of W.all()) {
      if (a.id === t || S.has(a.id) || a.kind === 'resolve') continue;
      const n = [a.terms, a.under, a.previous, ...(a.relies_on || [])].filter(Boolean);
      if (n.some((x) => x === t || S.has(x))) { S.add(a.id); changed = true; }
    }
  }
  return S;
}

// ---------- the questions ----------
function forkAnswer(W, f, rule) {
  const r = resolution(W, f);
  if (r.status === 'resolved') return { answer: 'shown', rule: '5.12.4', reason: `resolved: ${r.continues} continues` };
  if (r.status === 'unchecked') return { answer: 'unchecked', rule: '§6, 5.12.5', reason: r.reason };
  return { answer: 'fork', rule, tips: f.tips, qualifiers: ['as shown'] };
}

function askFork(W, q) {
  const X = q.agreement;
  if (q.class === 'endings') {
    const ef = endingsFork(W, X);
    if (ef.unchecked) return { answer: 'unchecked', rule: '5.13.3, 5.5.5', reason: 'the order needs an act named and not held' };
    if (ef.fork) return forkAnswer(W, ef.fork, '5.5.5');
    return { answer: 'not shown', rule: '5.5.5', qualifiers: ['as shown'],
      reason: ef.ordered ? 'no fork: one ending is shown after the other' : 'no fork shown' };
  }
  if (q.class === 'line') {
    const f = lineForks(W, X).find((f) => !q.signer || f.signer === q.signer);
    return f ? forkAnswer(W, f, '5.7.2') : { answer: 'not shown', rule: '5.7.2', reason: 'no fork shown', qualifiers: ['as shown'] };
  }
  const f = completionForks(W, X).find((c) => c.cls);
  return f ? forkAnswer(W, f, '5.4.5') : { answer: 'not shown', rule: '5.4.5', reason: 'no fork shown', qualifiers: ['as shown'] };
}

function forkOf(W, R) {
  return allForks(W).find((f) => f.tips.some((t) => (R.resolves || []).includes(t)));
}

function askResolve(W, id) {
  const R = W.get(id);
  const forks = allForks(W);
  const asTip = forks.find((f) => f.cls === 'line' && f.tips.includes(id));
  if (asTip) return { answer: 'fork', rule: '5.12.4', tips: asTip.tips, reason: 'it resolves nothing and is one more tip of the line' };
  const F = forkOf(W, R);
  if (F) {
    const r = resolution(W, F);
    if (r.resolvesFork && r.resolvesFork.tips.includes(id))
      return { answer: 'fork', rule: '5.12.8', tips: r.resolvesFork.tips, reason: 'two resolves that continue different tips' };
    if ((r.by || []).includes(id)) {
      const m = r.results.find((x) => x.R.id === id);
      return { answer: 'shown', rule: '5.12.4', reason: `resolves: ${R.continues} continues`, power: m && m.power };
    }
    if ((r.later || []).includes(id))
      return { answer: 'not shown', rule: '5.12.8', reason: 'nothing to resolve: the fork was resolved before it (INFERRED)' };
    const m = r.results.find((x) => x.R.id === id);
    if (m) return { answer: m.answer, rule: m.rule, reason: m.reason };
  }
  for (const f of forks) {
    const rr = resolution(W, f);
    const F2 = rr.resolvesFork || rr.via;
    if (F2 && F2.tips.some((t) => (R.resolves || []).includes(t))) {
      const r2 = resolution(W, F2);
      if ((r2.by || []).includes(id)) return { answer: 'shown', rule: '5.12.8, 5.12.4', reason: `resolves the fork of resolves: ${R.continues} continues` };
      const m = r2.results.find((x) => x.R.id === id);
      if (m) return { answer: m.answer, rule: m.rule, reason: m.reason };
    }
  }
  return { answer: 'not shown', rule: '5.12.4', reason: 'nothing to resolve' };
}

function askPower(W, id) {
  const R = W.get(id);
  const P = W.get(R.under);
  if (!P) return { answer: 'unchecked', rule: '5.6.1(b)', reason: 'the Terms its under names are not held' };
  const pw = (P.powers || []).find((p) => p.sort === 'resolves' && p.socket.cmip === CMIP);
  if (!pw) return { answer: 'not shown', rule: '5.12.4', reason: 'no power of sort resolves names this cMIP' };
  if ((W.facts.lacks || []).includes(CMIP)) return { answer: 'unchecked', rule: '§6, 5.12.5', reason: 'the verifier lacks the cMIP in the power\'s socket' };
  if (pw.socket.params.shape === 'computed' && pw.socket.params.rule === 'first_anchored' && !P.clock)
    return { answer: 'invalid', rule: '5.8.6', reason: 'the Terms do not supply the clock this cMIP declares it needs' };
  if (R.previous) {
    const p = W.get(R.previous);
    if (p && (p.signer !== R.signer || agreementOf(p) !== R.terms))
      return { answer: 'invalid', rule: '5.7.1 (§4.4, case 6)', reason: 'its previous names an act of another signer' };
  }
  const F = forkOf(W, R) || { cls: R.for === R.terms ? 'endings' : 'line', agreement: R.terms, signer: R.for, tips: R.resolves || [] };
  return cmipCheck(W, R, F, P, pw.socket.params);
}

function askCounts(W, id) {
  const Y = W.get(id);
  for (const F of allForks(W)) {
    const sets = F.tips.map((t) => [t, builtOn(W, t)]);
    if (!sets.some(([, s]) => s.has(id))) continue;
    const r = resolution(W, F);
    if (r.status !== 'resolved')
      return { answer: 'fork', rule: '5.12.3', reason: 'built on a tip of a standing fork: it counts for nothing while the fork stands' };
    const onAside = sets.filter(([t, s]) => t !== r.continues && s.has(id)).map(([t]) => t);
    if (!onAside.length) continue;
    // 5.12.6: "the acts of a branch". For two endings, the ending's signatures are read as acts of the branch (INFERRED).
    const branch = new Set();
    for (const t of onAside) {
      const tip = W.get(t);
      branch.add(tip.signer);
      if (F.cls === 'endings') for (const a of assentsTo(W, tip)) branch.add(a.signer);
    }
    if (branch.has(Y.signer))
      return { answer: 'not shown', rule: '5.12.6, 5.12.4', reason: 'it rests on a tip set aside, and its signer signed that branch' };
    return { answer: 'shown', rule: '5.12.6', qualifiers: ['disputed'], reason: 'what others relied on stands' };
  }
  return { answer: 'shown', rule: '5.12.3', reason: 'built on no tip of a fork' };
}

function askComplete(W, X) {
  const c = complete(W, X);
  if (c === 'valid') return { answer: 'valid', rule: '5.4.1', by: 'the default, by default' };
  if (c === 'fork') return { answer: 'fork', rule: '5.4.5', reason: 'the completion against a counter signature' };
  return { answer: 'not shown', rule: '5.4.1', reason: c, by: 'the default, by default' };
}

function askTerms(W, X) {
  const T = W.get(X);
  for (const p of T.powers || [])
    if (p.socket.cmip === CMIP && p.socket.params.shape === 'computed' && p.socket.params.rule === 'first_anchored' && !T.clock)
      return { answer: 'invalid', rule: '5.8.6', reason: 'the Terms do not supply the clock this cMIP declares it needs' };
  return { answer: 'shown', rule: '5.8.6', reason: 'no fault under 5.8.6 found by this checker' };
}

function ask(W, q) {
  switch (q.ask) {
    case 'fork': return askFork(W, q);
    case 'client': return { ...askFork(W, q), client: '5.12.9: show the fork as unresolved; no tip as the act that counts, an ending, or the latest (client conformance, not checkable by a verifier)' };
    case 'resolve': return askResolve(W, q.act);
    case 'power': return askPower(W, q.act);
    case 'counts': return askCounts(W, q.act);
    case 'ended': return ended(W, q.agreement);
    case 'complete': return askComplete(W, q.agreement);
    case 'terms': return askTerms(W, q.agreement);
    default: throw new Error(`unknown question ${q.ask}`);
  }
}

function compare(exp, got) {
  const e = [];
  if (exp.answer !== got.answer) e.push(`answer "${got.answer}", expected "${exp.answer}"`);
  if (exp.rule && !(got.rule || '').includes(exp.rule)) e.push(`rule "${got.rule}", expected to name "${exp.rule}"`);
  if (exp.reason && !(got.reason || '').includes(exp.reason)) e.push(`reason "${got.reason}", expected "${exp.reason}"`);
  for (const q of exp.qualifiers || []) if (!(got.qualifiers || []).includes(q)) e.push(`qualifier "${q}" missing`);
  if (exp.by && !(got.by || '').includes(exp.by)) e.push(`"${exp.by}" missing`);
  if (exp.names && got.cmip !== exp.names) e.push(`names "${got.cmip}", expected "${exp.names}"`);
  if (exp.tips) {
    const a = [...exp.tips].sort().join();
    const b = [...(got.tips || [])].sort().join();
    if (a !== b) e.push(`tips [${b}], expected [${a}]`);
  }
  return e;
}

// ---------- run ----------
const V = JSON.parse(readFileSync(FILE, 'utf8'));
console.log(`${NAME}: checker of the text against its vectors. Not a verifier of the core.`);
console.log(`vectors: ${FILE}\n`);
let pass = 0;
const words = new Map(), quals = new Map(), frs = new Map(), rules = new Set();
for (const c of V.cases) {
  const W = world(c, V.bases || {});
  let got;
  try { got = ask(W, c.question); } catch (err) { got = { answer: 'error', reason: String(err) }; }
  const errs = compare(c.expected, got);
  if (!errs.length) pass++;
  words.set(got.answer, (words.get(got.answer) || 0) + 1);
  for (const q of got.qualifiers || []) quals.set(q, (quals.get(q) || 0) + 1);
  if (got.by && got.by.includes('by default')) quals.set('by default', (quals.get('by default') || 0) + 1);
  for (const m of `${got.rule || ''} ${(got.power && got.power.rule) || ''}`.match(/FR-\d/g) || []) frs.set(m, (frs.get(m) || 0) + 1);
  for (const r of c.rules || []) rules.add(r);
  const what = c.question.act || c.question.agreement;
  const tips = got.tips ? ` tips [${got.tips.join(', ')}]` : '';
  const qs = (got.qualifiers || []).length ? `, ${got.qualifiers.join(', ')}` : '';
  const by = got.by ? `, ${got.by}` : '';
  const named = got.cmip ? `, naming ${got.cmip}` : '';
  console.log(`${errs.length ? 'FAIL' : 'ok  '} ${c.id} ${c.question.ask} ${what} -> ${got.answer} (${got.rule}${qs}${by}${named})${tips}${got.reason ? ': ' + got.reason : ''}`);
  if (got.client) console.log(`       client: ${got.client}`);
  for (const x of errs) console.log(`       ${x}`);
}
const fmt = (m) => [...m].sort().map(([k, v]) => `${k} ${v}`).join('; ');
console.log(`\n${pass} of ${V.cases.length} cases match.`);
console.log(`answer words given: ${fmt(words)}`);
console.log(`qualifiers given: ${fmt(quals)}`);
console.log(`cMIP rules reached: ${fmt(frs)}`);
console.log(`draft 26 rules the cases name: ${[...rules].sort().join(', ')}`);
process.exit(pass === V.cases.length ? 0 : 1);
