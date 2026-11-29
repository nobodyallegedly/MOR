// Payment by rail, draft 1: the vectors' checker.
// It checks that reports/dubsar/dubpay/wave-4/F/payment-by-rail/payment-by-rail-draft-1.md and its
// vectors agree: it applies that text's rules (PR-1 to PR-10) as code and compares each case's answer.
// It is NOT a verifier of the core, of Money or of any rail: the rail's answers, the payee's pointer
// and the sameness of two records are given in each case as stand-ins.
// Built on Agreements draft 26, a draft, not a frozen core. Agreements is not to be used bare.
// Usage: node check.mjs [path to payment-by-rail.json]. No dependency. Author: Nobody, allegedly.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const file = process.argv[2] || resolve(here, '../../../../reports/dubsar/dubpay/wave-4/F/payment-by-rail/vectors/payment-by-rail.json');
const V = JSON.parse(readFileSync(file, 'utf8'));
const SELF = 'fp:payment-by-rail-draft-1';
const ans = (answer, rule, qualifiers = [], extra = {}) => ({ answer, rule, qualifiers, ...extra });
const sameAmt = (a, b) => !!a && !!b && a.value === b.value && a.unit === b.unit;

function run(cs) {
  const env = { ...V.env_defaults, ...cs.env };
  const acts = Object.fromEntries(cs.acts.map((a) => [a.id, a]));
  const r = acts[cs.question.record];
  // PR-1: the rail Module's specification, held.
  const spec = acts[r.rail];
  if (env.specs_held === false || !spec) return ans('unchecked', 'PR-1', [], { ground: "the rail Module's specification is not held" });
  // PR-2: it implements this payment cMIP (its field 5).
  if (spec.implements !== SELF) return ans('not valid', 'PR-2', [], { ground: 'the rail Module implements another payment cMIP' });
  // PR-3: it states its kind (field 11) and what its proof binds (field 13).
  if (!spec.kind || !spec.binds) return ans('unchecked', 'PR-3', [], { ground: 'no specification: field 11 or field 13 lacking' });
  const binds = new Set(spec.binds);
  if (spec.kind === 'request' && !(binds.has('payee') && binds.has('purpose'))) return ans('unchecked', 'PR-3', [], { ground: 'no specification: a request rail binds payee and purpose' });
  // PR-4: a rail the payee's pointer or vault names.
  const rails = env.pointer_rails?.[r.payee];
  if (!rails) return ans('unchecked', 'PR-4', [], { ground: "the payee's pointer and vault are not held" });
  if (!rails.includes(r.rail)) return ans('not valid', 'PR-4', [], { ground: "a rail the payee's pointer and vault do not name" });
  // PR-5: the rail Module's verification answer.
  const a = env.rail_answers?.[r.proof];
  if (!a) return ans('unchecked', 'PR-5', [], { ground: 'no verification answer held' });
  if (a.verification === 'pending') return ans('unchecked', 'PR-5', [], { ground: 'pending: the rail has not answered' });
  if (a.verification === 'unknown') return ans('unchecked', 'PR-5', [], { ground: 'unknown: the rail Module could not answer' });
  if (a.verification === 'invalid') return ans('not valid', 'PR-5', [], { ground: "the rail's proof does not pass its rail Module's rule" });
  const c = a.commitment || {};
  // PR-6: which record the proof matches, element by element (Money rules 11 and 18).
  if (c.payee !== undefined && r.payee !== c.payee) return ans('not valid', 'PR-6', [], { ground: 'wrong receipt: its payee is not what the proof commits to' });
  if (binds.has('previous hop') && (r.prev_hop ?? null) !== (c.prev_hop ?? null)) return ans('not valid', 'PR-6', [], { ground: 'wrong receipt: its previous hop is not what the proof commits to' });
  const claims = cs.acts.filter((x) => x.type === 'Money: payment claim' && x.proof === r.proof);
  let purpose, quals = [], rule = 'PR-6';
  if (binds.has('purpose')) {
    if (r.fulfils !== c.purpose) return ans('not valid', 'PR-6', [], { ground: 'wrong receipt: its purpose is not what the proof commits to' });
    purpose = c.purpose;
  } else {
    const deciding = claims.find((x) => x.id !== r.id) || (r.type === 'Money: payment claim' ? r : null);
    purpose = deciding ? deciding.fulfils : r.fulfils;
    if (deciding) quals = ['as shown'];
    const asOne = r.type === 'Money: payment claim' || !deciding || deciding.fulfils === r.fulfils;
    if (env.sameness_held === false && deciding && deciding.id !== r.id) {
      // PR-7: judged both ways; as two payments the record stands alone.
      if (!asOne) return ans('unchecked', 'PR-7', [], { ground: 'whether the receipt and the claim are one payment is not held (Money rule 12), and the two readings differ' });
      rule = 'PR-7';
    } else if (!asOne) {
      return ans('not valid', 'PR-6', ['as shown'], { ground: "the payer's claim decides what the payment fulfils (Money rule 11); shown as a dispute on the receiver" });
    }
  }
  // PR-8: whom the payment commits to as payer.
  let payer;
  if (binds.has('purpose')) payer = c.payer ?? null;
  else if (claims.length) payer = claims[0].signer;
  else payer = r.payer ?? null;
  const extra = { commits: { payer, purpose, payee: r.payee }, moved: a.moved };
  if (a.trusted) extra.trusted = a.trusted;
  // PR-9 and PR-10: the amount is the rail's, never matched against a price here.
  const terms = acts[purpose];
  if (rule !== 'PR-7') {
    if (payer === null) { rule = 'PR-8'; extra.ground = 'a gift: no payer named (Money rule 11)'; }
    else if (!sameAmt(r.amount, a.moved)) { rule = 'PR-9'; extra.ground = "the rail's answer states what moved (Money rule 8); the record's amount differs"; }
    else if (terms?.amount && !sameAmt(terms.amount, a.moved)) rule = 'PR-10';
  }
  return ans('valid', rule, quals, extra);
}

const eq = (x, y) => JSON.stringify(x) === JSON.stringify(y);
let pass = 0, fail = 0;
const byRule = {}, byWord = {};
for (const cs of V.cases) {
  const got = run(cs), exp = cs.expected;
  const keys = ['answer', 'rule', 'qualifiers', ...['ground', 'commits', 'moved', 'trusted'].filter((k) => k in exp)];
  const ok = keys.every((k) => eq(k === 'qualifiers' ? [...(got[k] || [])].sort() : got[k], k === 'qualifiers' ? [...(exp[k] || [])].sort() : exp[k]));
  ok ? pass++ : fail++;
  byRule[cs.rule] = (byRule[cs.rule] || 0) + 1;
  byWord[got.answer] = (byWord[got.answer] || 0) + 1;
  console.log(`${ok ? 'MATCH   ' : 'MISMATCH'} ${cs.id}: ${got.answer} (${got.rule}${got.qualifiers.length ? ', ' + got.qualifiers.join(', ') : ''})${got.ground ? ' — ' + got.ground : ''}`);
  if (!ok) console.log('   expected:', JSON.stringify(exp), '\n   got:     ', JSON.stringify(got));
}
console.log(`\n${V.cases.length} cases: ${pass} match, ${fail} mismatch.`);
console.log('Cases by rule:', JSON.stringify(byRule));
console.log('Answers given:', JSON.stringify(byWord));
process.exit(fail ? 1 : 0);
