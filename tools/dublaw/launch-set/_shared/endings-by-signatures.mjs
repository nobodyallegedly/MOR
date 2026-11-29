// DubLaw, wave 4, session B: the rules of three ending conditions by signatures, as code.
// Built on Agreements draft 26 (commit 6b058a9a, tagged hash c60cc43f...), a draft, not a frozen core.
// "Agreements is not to be used bare." (draft 26, section 0)
//
// THIS IS NOT A VERIFIER OF THE CORE. It checks that each cMIP's text and its vectors agree.
// It reads no bytes and checks no signature. Every answer another socket gives (the completion,
// K2; a power, K3; a kind, K7; the keepers, K9; a filling, K5) and every grammar answer the cMIP
// is given (5.5.2(a)) is taken as stated in the case's "given". What it computes is only what the
// three texts say: who is counted, how many are needed, which acts are counted, and the answer word.
// Shared by the three checkers under tools/dublaw/launch-set/<cmip-name>/check.mjs (a proposal).

export const DEFAULT_LABEL = 'the default of 5.5.2(e), by default';

const known = (parties) =>
  parties
    .map((p, pos) => ({ p, pos }))
    .filter(({ p }) => !p.role)
    .map(({ p, pos }) => ({ pos, name: p.signer ?? p.agreement, isAgreement: !!p.agreement }));

const noParams = (params) => params === null || params === undefined;

export const MODES = {
  'ending-every-known-party': {
    prefix: 'EK', label: 'ending-every-known-party', notValidByBytes: false,
    select(parties, params) {
      if (!noParams(params)) return { error: 'parameters out of form: this cMIP takes none (null)' };
      const named = known(parties);
      return { named, k: named.length };
    },
  },
  'ending-majority-known-parties': {
    prefix: 'MJ', label: 'ending-majority-known-parties', notValidByBytes: true,
    select(parties, params) {
      if (!noParams(params)) return { error: 'parameters out of form: this cMIP takes none (null)' };
      const named = known(parties);
      return { named, k: Math.floor(named.length / 2) + 1 }; // more than half; a half is no majority
    },
  },
  'ending-k-of-n-named': {
    prefix: 'KN', label: 'ending-k-of-n-named', notValidByBytes: true,
    select(parties, params) {
      const bad = (why) => ({ error: 'parameters out of form: ' + why });
      if (!params || typeof params !== 'object' || Array.isArray(params)) return bad('not a map of named and k');
      const keys = Object.keys(params).sort().join(',');
      if (keys !== 'k,named') return bad('keys other than named and k');
      const { named, k } = params;
      if (!Array.isArray(named) || named.length === 0) return bad('named is not a list of positions');
      if (new Set(named).size !== named.length) return bad('a position named twice');
      for (const i of named) {
        if (!Number.isInteger(i) || i < 0 || i >= parties.length) return bad(`position ${i} is not in parties`);
        if (parties[i].role) return bad(`position ${i} names a role`);
      }
      if (!Number.isInteger(k) || k < 1 || k > named.length) return bad(`k = ${k} is not between 1 and ${named.length}`);
      const all = known(parties);
      return { named: named.map((i) => all.find((x) => x.pos === i)), k };
    },
  },
};

const DEFAULT_MODE = { ...MODES['ending-every-known-party'], prefix: 'D', label: DEFAULT_LABEL, select: (parties) => {
  const named = known(parties); return { named, k: named.length };
} };

// Every fingerprint field the vectors use (5.13.1). `for` is a knot only where it names an act (a root).
const refsOf = (a) => [a.terms, a.previous, a.under, a.for, a.continues,
  ...(a.relies_on ?? []), ...(a.closing_pointer ?? []), ...(a.resolves ?? [])].filter(Boolean);

export function evaluate(c, forceDefault = false) {
  const acts = new Map(c.acts.map((a) => [a.id, a]));
  const g = c.given ?? {};
  const trace = new Set();
  const rootId = c.ask.ended ?? c.ask.closes;
  const R = acts.get(rootId);
  // Only an unknown party's filling is protected by 5.10.6; a known party who fills a spot stays known (3.2).
  const knownNames = new Set(R ? known(R.parties).map((x) => x.name) : []);
  const fillings = (g.fillings ?? []).filter((f) => f.terms === rootId && !knownNames.has(f.holder)).map((f) => f.holder);
  const out = (o) => {
    if (fillings.length && o.answer !== 'unchecked' && mode) { trace.add(r(12)); o.fillings_not_reached = fillings; }
    return { checked_under: mode?.label ?? o.checked_under, qualifier: null, ...o, trace: [...trace].sort() };
  };
  let mode = null;
  if (!R) return out({ answer: 'unchecked', rule: '5.5.2(a)', reason: 'the Terms asked about are not held' });
  const cond = forceDefault ? null : (R.condition ?? null);
  if (cond === null) mode = DEFAULT_MODE;
  else if (MODES[cond.cmip] && g.cmip_held !== false) mode = MODES[cond.cmip];
  else return out({ answer: 'unchecked', checked_under: cond.cmip, rule: '5.5.2(g)', reason: 'the verifier lacks the cMIP in condition' });
  const CORE = { 1: '5.5.2(e)', 2: '5.5.2(e)', 3: '5.5.2(e)', 4: '5.5.2(a)', 5: '5.6.1', 6: '5.5.2(a)', 7: '5.5.2(e)', 8: '5.5.5', 9: '5.5.2(e)', 10: '5.5.2(e)', 11: '3.6', 12: '5.10.6' };
  const r = (n) => mode.prefix === 'D' ? CORE[n] : `${mode.prefix}-R${n}`;

  const sel = mode.select(R.parties, cond?.params);
  if (sel.error) { trace.add(r(3)); return out({ answer: 'not valid', rule: r(3), reason: sel.error }); }
  const { named, k } = sel;
  trace.add(r(2));
  const namedNames = new Set(named.map((x) => x.name));
  const isAgreementName = (n) => R.parties.some((p) => p.agreement === n) || acts.get(n)?.act === 'Terms';

  // "Shown after" (5.13.3): a path of namings from b back to a; a named act not held makes it unchecked.
  const memo = new Map();
  const shownAfter = (b, a) => {
    const key = b + '>' + a;
    if (memo.has(key)) return memo.get(key);
    const seen = new Set(); let missing = false; const stack = [...refsOf(acts.get(b) ?? {})];
    let res = false;
    while (stack.length) {
      const id = stack.pop();
      if (id === a) { res = true; break; }
      if (seen.has(id)) continue; seen.add(id);
      const x = acts.get(id);
      if (!x) { if (!R.parties.some((p) => p.signer === id)) missing = true; continue; }
      stack.push(...refsOf(x));
    }
    const v = res ? true : (missing ? 'unchecked' : false);
    memo.set(key, v); return v;
  };

  // A signer's line within one agreement forks where two of its acts name the same previous (5.7.2).
  const tipsIn = (agr) => {
    const within = c.acts.filter((a) => a.id === agr || (a.act === 'Statement' && a.terms === agr));
    const groups = new Map();
    for (const a of within) {
      const key = a.signer + '|' + (a.previous ?? 'none');
      groups.set(key, [...(groups.get(key) ?? []), a.id]);
    }
    return [...groups.values()].filter((ids) => ids.length > 1);
  };

  const countCandidate = (cand) => {
    const res = { ...cand, definite: new Map(), maybe: new Map(), notes: [], stopped: [] };
    const agr = cand.agreement;
    const forks = tipsIn(agr);
    const tips = new Set(forks.flat());
    const Tp = cand.type === 'pointer' ? acts.get(cand.id) : null;
    const tpNames = Tp ? new Set(known(Tp.parties).map((x) => x.name)) : null;
    const byAgreement = new Map();
    const credit = (name, id, unsure) => {
      if (!namedNames.has(name)) {
        if (fillings.includes(name)) { trace.add(r(6)); res.notes.push(`${name} holds a filling: never counted (5.6.1(c), 5.10.6)`); }
        else { trace.add(r(1)); res.notes.push(`${name} is not among the parties counted`); }
        return;
      }
      if (unsure) { if (!res.definite.has(name)) res.maybe.set(name, id); }
      else { res.definite.set(name, id); res.maybe.delete(name); }
    };
    for (const s of cand.sigActs) {
      let unsure = false;
      const w = g.at_where?.[s.id] ?? 'valid';
      if (w === 'not valid') { trace.add(r(6)); res.notes.push(`${s.id} is not at the stated where (5.8.2)`); continue; }
      if (w === 'unchecked') unsure = true;
      if (cand.type === 'pool') {
        const e = g.kind_ends?.[s.kind.cmip];
        if (e === 'does not end') { trace.add(r(4)); continue; }
        if (e !== 'ends') { trace.add(r(4)); unsure = true; res.notes.push(`the K7 cMIP of ${s.id}'s kind is lacking`); }
      }
      if (tips.has(s.id)) { trace.add(r(6)); res.stopped.push(s); res.notes.push(`${s.id} is a tip of ${s.signer}'s forked line (5.7.2)`); continue; }
      let name = s.signer;
      if (s.for) {
        if (isAgreementName(s.for)) { byAgreement.set(s.for, [...(byAgreement.get(s.for) ?? []), { s, unsure }]); continue; }
        const p = g.power?.[s.id];
        trace.add(r(5));
        if (p === 'not valid') { res.notes.push(`${s.id} is made for ${s.for} and its power answers not valid: it counts in no name (5.6.3)`); continue; }
        if (p !== 'valid') unsure = true;
        name = s.for;
      }
      if (Tp && !tpNames.has(name)) { trace.add(r(5)); res.notes.push(`${name} is no party the pointer's Terms name: no signature on the pointer`); continue; }
      if (Tp) {
        const cs = c.acts.filter((x) => x.act === 'Statement' && x.terms === agr && x.kind === 'counter_signature' && (x.for ?? x.signer) === name);
        if (cs.length) {
          trace.add(r(6));
          const others = cand.sigActs.filter((o) => o.id !== s.id);
          const after = cs.map((x) => others.map((o) => shownAfter(x.id, o.id)));
          if (after.some((row) => row.every((v) => v === true))) res.notes.push(`${name}'s counter signature comes after the completion and cancels nothing (5.4.5)`);
          else if (after.some((row) => row.some((v) => v === 'unchecked'))) unsure = true;
          else { res.notes.push(`${name}'s assent is cancelled by a counter signature (5.4.5)`); continue; }
        }
      }
      credit(name, s.id, unsure);
    }
    for (const [x, list] of byAgreement) {
      trace.add(r(5));
      if (Tp && !tpNames.has(x)) { res.notes.push(`${x} is no party the pointer's Terms name`); continue; }
      const xT = acts.get(x);
      if (!xT) { credit(x, list[0].s.id, true); res.notes.push(`${x}'s Terms are not held (5.1.2)`); continue; }
      if (g.ended?.[x] === 'valid') { res.notes.push(`${x} is ended: it no longer signs (5.1.2)`); if (namedNames.has(x)) continue; }
      const sort = cand.type === 'pointer' ? 'assent' : list[0].s.kind.cmip;
      const viaPower = (xT.powers ?? []).some((p) => p.sort === sort) && list.filter((e) => g.power?.[e.s.id] === 'valid');
      if (viaPower && viaPower.length) { credit(x, viaPower[0].s.id, viaPower.every((e) => e.unsure)); continue; }
      const signers = known(xT.parties).filter((y) => !y.isAgreement).map((y) => y.name);
      const groups = new Map();
      for (const e of list) {
        const key = JSON.stringify([e.s.terms, e.s.kind, e.s.content ?? null, e.s.for, e.s.under, e.s.settlement ?? null]);
        groups.set(key, [...(groups.get(key) ?? []), e]);
      }
      const whole = [...groups.values()].find((grp) => signers.every((sg) => grp.some((e) => e.s.signer === sg)));
      if (whole) credit(x, whole[0].s.id, whole.some((e) => e.unsure));
      else res.notes.push(`${x} has not signed: not every one of its signers made the act (5.1.2)`);
    }
    // A fork of a line made after the ending does not reach back (5.12.3).
    if (cand.type === 'pool' && res.definite.size < k) {
      for (const t of res.stopped) {
        const rivals = forks.find((f) => f.includes(t.id)).filter((id) => id !== t.id);
        const trial = new Map(res.definite); if (namedNames.has(t.signer)) trial.set(t.signer, t.id);
        const lateAll = rivals.every((rv) => {
          const before = [...trial].filter(([, id]) => shownAfter(rv, id) === true).map(([n]) => n);
          return new Set(before).size >= k;
        });
        if (lateAll && trial.size >= k) {
          res.definite = trial; res.notes.push(`the fork of ${t.signer}'s line is made after the ending and does not reach back (5.12.3)`);
          res.stopped = res.stopped.filter((x) => x !== t);
        }
      }
    }
    return res;
  };

  // The candidate endings (5.5.2(a), 5.5.4): each closing pointer alone; and the Statements of a kind that ends.
  const pointers = c.acts.filter((a) => a.act === 'Terms' && (a.closing_pointer ?? []).includes(rootId));
  const candidates = pointers.map((T) => ({
    type: 'pointer', id: T.id, agreement: T.id,
    sigActs: [T, ...c.acts.filter((a) => a.act === 'Statement' && a.terms === T.id && a.kind === 'assent')],
  }));
  const poolActs = c.acts.filter((a) => a.act === 'Statement' && a.terms === rootId && typeof a.kind === 'object');
  if (poolActs.length) candidates.push({ type: 'pool', id: 'statements', agreement: rootId, sigActs: poolActs });

  const counted = candidates.map((cand) => {
    const res = countCandidate(cand);
    if (cand.type === 'pointer') {
      const T = acts.get(cand.id);
      const comp = g.complete?.[cand.id] ?? 'valid';
      const tw = g.at_where?.[cand.id] ?? 'valid';
      if (tw === 'not valid') { trace.add(r(6)); res.blocked = `${cand.id} is not at its own stated where (5.8.2)`; }
      else if (comp === 'fork') { trace.add(r(4)); res.blocked = `the completion of ${cand.id} is a fork with a counter signature (5.4.5)`; }
      else if (comp === 'not shown') { trace.add(r(4)); res.blocked = `${cand.id} is not shown as complete (5.4.1): its pointer does not count yet (5.5.4)`; }
      else if (comp === 'unchecked') { trace.add(r(4)); for (const [n, id] of res.definite) res.maybe.set(n, id); res.definite = new Map(); }
      const inT = known(T.parties).filter((x) => namedNames.has(x.name));
      res.tooFew = new Set(inT.map((x) => x.name)).size < k;
    }
    res.met = !res.blocked && res.definite.size >= k;
    res.maybeMet = !res.blocked && !res.met && res.definite.size + res.maybe.size >= k;
    return res;
  });
  const names = (x) => [...x.definite.keys()].sort();
  const noteAll = (xs) => xs.flatMap((x) => x.blocked ? [x.blocked, ...x.notes] : x.notes);

  if (c.ask.pointer) {
    const x = counted.find((y) => y.id === c.ask.pointer);
    if (!x) return out({ answer: 'not shown', qualifier: 'as shown', rule: r(9), reason: 'no such pointer held' });
    if (x.met) { trace.add(r(7)); return out({ answer: 'valid', qualifier: 'as shown', rule: r(7), ending: x.id, names: names(x), reason: noteAll([x]).join('; ') }); }
    if (x.tooFew && mode.notValidByBytes) { trace.add(r(10)); return out({ answer: 'not valid', rule: r(10), ending: x.id, reason: `the Terms carrying the pointer name fewer than ${k} of the parties counted: no act not held can add one` }); }
    if (x.tooFew) trace.add(r(10)); // under every known party, as the default: still not shown (EK-R10)
    if (x.maybeMet) { trace.add(r(11)); return out({ answer: 'unchecked', rule: r(11), ending: x.id, reason: noteAll([x]).join('; ') }); }
    trace.add(r(9));
    return out({ answer: 'not shown', qualifier: 'as shown', rule: r(9), ending: x.id, names: names(x), reason: noteAll([x]).join('; ') || 'signatures lacking' });
  }

  // Two endings (5.5.5): B comes after A's ending where B cannot meet the condition counting only
  // those of its signature acts not shown after acts of A enough for the condition (5.13.4).
  const order = (A, B) => {
    let unsure = false;
    const remaining = [...B.definite].filter(([, sid]) => {
      const hits = [...A.definite].map(([n, aid]) => [n, shownAfter(sid, aid)]);
      const sure = new Set(hits.filter(([, v]) => v === true).map(([n]) => n)).size;
      const maybe = new Set(hits.filter(([, v]) => v !== false).map(([n]) => n)).size;
      if (sure >= k) return false;
      if (maybe >= k) unsure = true;
      return true;
    });
    if (new Set(remaining.map(([n]) => n)).size < k) return 'after';
    return unsure ? 'unchecked' : 'not after';
  };
  const met = counted.filter((x) => x.met);
  const maybes = counted.filter((x) => x.maybeMet);
  if (met.length >= 1) {
    if (met.length > 1) trace.add(r(8));
    const first = met.find((A) => met.every((B) => B === A || order(A, B) === 'after'));
    const rivalsOk = first && maybes.every((B) => order(first, B) === 'after');
    if (first && rivalsOk) {
      const rule = met.length > 1 ? r(8) : r(7); trace.add(rule);
      return out({ answer: 'valid', qualifier: 'as shown', rule, ending: first.id, names: names(first), reason: noteAll(counted).join('; ') });
    }
    const anyUnsure = met.some((A) => met.some((B) => A !== B && order(A, B) === 'unchecked')) || (first && !rivalsOk) || maybes.length;
    if (anyUnsure) { trace.add(r(11)); return out({ answer: 'unchecked', rule: r(11), reason: 'the order of two endings needs an act not held, or a rival ending is unchecked (5.13.3)' }); }
    trace.add(r(8));
    return out({ answer: 'fork', qualifier: 'as shown', rule: r(8), ending: met.map((x) => x.id).sort(), reason: 'two endings, neither shown after the other (5.5.5)' });
  }
  if (maybes.length) { trace.add(r(11)); return out({ answer: 'unchecked', rule: r(11), reason: noteAll(counted).join('; ') }); }
  trace.add(r(9));
  const forked = counted.some((x) => x.stopped.length);
  return out({ answer: 'not shown', qualifier: 'as shown', rule: r(9),
    reason: (forked ? 'a line whose act it counts forked, no order being shown (5.12.3); ' : '') + (noteAll(counted).join('; ') || 'no act ending it is held') });
}

// Compare a case's answer with what its vector expects; returns a list of differences.
export function compare(got, exp) {
  const diffs = [];
  for (const key of ['answer', 'checked_under', 'qualifier', 'rule', 'ending', 'names', 'fillings_not_reached']) {
    if (!(key in exp)) continue;
    const a = JSON.stringify(got[key] ?? null), b = JSON.stringify(exp[key] ?? null);
    if (a !== b) diffs.push(`${key}: got ${a}, expected ${b}`);
  }
  return diffs;
}

export function run(file, vectors, { withDefault = false } = {}) {
  let ok = 0, bad = 0; const words = {}; const rules = {};
  console.log(`${vectors.cmip}: ${vectors.cases.length} cases from ${file}`);
  for (const c of vectors.cases) {
    const got = evaluate(c);
    const diffs = compare(got, c.expect);
    const missingTags = (c.rules ?? []).filter((t) => !got.trace.includes(t));
    if (missingTags.length) diffs.push(`rules tagged but not applied: ${missingTags.join(', ')}`);
    if (withDefault && c.expect_default) {
      const d = evaluate(c, true);
      for (const x of compare(d, c.expect_default)) diffs.push('default: ' + x);
    }
    words[got.answer] = (words[got.answer] ?? 0) + 1;
    for (const t of got.trace) rules[t] = (rules[t] ?? 0) + 1;
    const q = got.qualifier ? `, ${got.qualifier}` : '';
    console.log(`${diffs.length ? 'MISMATCH' : 'match   '} ${c.id}: ${got.answer}${q}, under ${got.checked_under}, ${got.rule}${diffs.length ? '\n    ' + diffs.join('\n    ') : ''}`);
    diffs.length ? bad++ : ok++;
  }
  console.log(`\n${ok} of ${vectors.cases.length} match; ${bad} mismatch.`);
  console.log('answer words: ' + Object.entries(words).map(([w, n]) => `${w} ${n}`).join(', '));
  console.log('rules applied (cases): ' + Object.entries(rules).sort().map(([w, n]) => `${w} ${n}`).join(', '));
  return bad === 0;
}
