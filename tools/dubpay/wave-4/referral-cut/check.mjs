// check.mjs: the checker for DubPay's stand-in "referrer's cut" (wave 4, session E).
// It checks that the stand-in's text and its vectors agree: it reads the vectors, applies the
// stand-in's rules R1 to R13 as code, and prints each case's answer and whether it matches.
// It is NOT a verifier of the core, of Agreements draft 26, of Money or of any cMIP: no bytes,
// no signatures, no fetching; every act is a labelled record in the vectors, and the answers of
// the layers it rests on (the spot's K5 answer, a rail Module's verification, the words of sale)
// are inputs written in each case. Node, no dependency.
// Run: node tools/dubpay/wave-4/referral-cut/check.mjs [path to vectors.json]

import { readFileSync } from "node:fs";

const NAME = "stand-in: referrer's cut";
const path = process.argv[2] ?? "reports/dubsar/dubpay/wave-4/E/referral-cut/vectors.json";
const file = JSON.parse(readFileSync(path, "utf8"));

// ---- building a case: the base acts, with the case's own changes ----
const clone = (x) => JSON.parse(JSON.stringify(x));
function merge(a, b) {
  if (b === null || typeof b !== "object" || Array.isArray(b)) return clone(b);
  const out = a && typeof a === "object" && !Array.isArray(a) ? clone(a) : {};
  for (const k of Object.keys(b)) out[k] = merge(out[k], b[k]);
  return out;
}
function byId(base, changes, remove) {
  const m = new Map(base.map((x) => [x.id, clone(x)]));
  for (const x of changes ?? []) m.set(x.id, merge(m.get(x.id), x));
  for (const id of remove ?? []) m.delete(id);
  return [...m.values()];
}
function build(c) {
  const b = file.base;
  return {
    terms: merge(b.terms, c.terms ?? {}),
    statements: byId(b.statements, c.statements, c.remove),
    other_acts: byId(b.other_acts, c.other_acts, c.remove),
    money: byId(b.money, c.money, c.remove),
    inputs: merge(b.inputs, c.inputs ?? {}),
    filling: merge(b.filling, c.filling ?? {}),
    other_fillings: c.other_fillings ?? [],
  };
}

// ---- reading ----
const W = (answer, rule, reason, extra = {}) => ({ answer, rule, reason, ...extra });
const stmt = (k, id) => k.statements.find((s) => s.id === id);
const money = (k, id) => k.money.find((m) => m.id === id);
const params = (k) => k.terms.body.socket.params;
const cutOf = (k) => params(k).cut;
const sameAmount = (x, y) => x && y && x.unit === y.unit && x.value === y.value;

function receiver(k) {
  const r = params(k).receiver; // stand-in S6: a party by position, or an agreement by root
  if (r.party !== undefined) return k.terms.parties[r.party].signer ?? null;
  return null;
}
function debtor(k) {
  return cutOf(k).payer === "split" ? receiver(k) : k.terms.signer;
}

// R2: the cut as written
function configFault(k) {
  const c = cutOf(k), T = k.terms;
  if (!c) return "the Terms' words carry no cut";
  if (c.role !== k.filling.role) return "the cut names another role than the spot asked about";
  if (!["split", "seller"].includes(c.payer)) return `payer "${c.payer}" is not read: the price is held once (5.9.2)`;
  const hasShare = c.share !== undefined && c.share !== null;
  const hasFixed = c.fixed !== undefined && c.fixed !== null;
  if (hasShare === hasFixed) return "a cut is a share or a fixed sum, exactly one";
  if (hasShare && (!T.amount || c.share < 0 || c.share > 1000000)) return "a share needs the Terms' amount and lies in 0..1,000,000";
  if (hasFixed && T.amount && c.fixed.unit !== T.amount.unit) return "the fixed sum is in another unit than the price";
  if (c.cap && T.amount && c.cap.unit !== T.amount.unit) return "the cap is in another unit than the price";
  if (!["buyer", "payment"].includes(c.per)) return "per is buyer or payment";
  if (!["full", "split"].includes(c.several)) return "several is full or split";
  if (!["withheld", "returned"].includes(c.on_refund)) return "on_refund is withheld or returned";
  if (!["owed", "not_owed"].includes(c.before_assent)) return "before_assent is owed or not_owed";
  return null;
}

// S3, as the stand-in answers it here: matches / does not match / unknown
function match(k, S, buyer) {
  const T = k.terms, v = k.inputs.verification[S.id];
  if (S.fulfils !== T.id) return "does not match";
  if (S.payer !== undefined && S.payer !== buyer) return "does not match";
  if (T.amount && !sameAmount(S.amount, T.amount)) return "does not match";
  if (v === "pending" || v === undefined) return "unknown";
  return v === "valid" ? "matches" : "does not match";
}

// the cut's obligations and what was paid toward them (R9, R10)
function obligationFor(k, f) {
  return k.money.find((m) => m.type === "obligation" && m.creditor === f.referrer &&
    m.arises_from === k.terms.id && (m.refs ?? []).includes(f.Y));
}
function hasActOnTerms(k, f) {
  return k.statements.some((s) => s.signer === f.referrer && s.terms === k.terms.id && s.id === f.A_r);
}
function paidToward(k, f, O) {
  const c = cutOf(k), fee = c.payer === "split" ? (c.max_fee?.value ?? 0) : 0;
  let sum = 0, pending = false, refused = 0;
  for (const r of k.money.filter((m) => m.type === "receipt" && m.fulfils === O.id && m.payee === f.referrer)) {
    const v = k.inputs.verification[r.id];
    if (v === "pending" || v === undefined) { pending = true; continue; }
    if (v !== "valid") continue;
    const acked = k.money.some((m) => m.type === "ack" && m.signer === f.referrer && (m.acks ?? []).includes(O.id));
    if (r.paid_to === "flow" && !hasActOnTerms(k, f) && !acked) { refused += 1; continue; } // R10, Money 14 rule 17
    sum += r.amount.value + fee;
  }
  return { sum, pending, refused };
}

// ---- Q1: is a cut owed for this filling, and how much ----
function cutOwed(k) {
  const f = k.filling, c = cutOf(k), T = k.terms, q = [];
  // 5.8.6, before anything: the K1 cMIP running this stand-in declares a clock where before_assent = not_owed
  if (c && c.before_assent === "not_owed" && !T.clock)
    return W("invalid", "5.8.6", "the cut asks an order in time and the Terms state no clock");
  // R1: the spot's answer is read, never decided
  if (f.spot.qualifier) q.push(f.spot.qualifier);
  if (f.spot.answer !== "valid") return W(f.spot.answer, "R1", "the spot's own answer (DubWeb's K5 cMIP)", { qualifiers: q });
  // R2
  const fault = configFault(k);
  if (fault) return W("not valid", "R2", fault, { qualifiers: q });
  // R3: from which payment
  const Y = stmt(k, f.Y);
  if (!Y.settlement) return W("not valid", "R3", "the buyer's yes names no settlement", { qualifiers: q });
  const S = money(k, Y.settlement);
  if (!S) return W("unchecked", "R3", "the settlement the yes names is not held (5.13.3)", { qualifiers: q });
  const m = match(k, S, Y.signer);
  if (m === "unknown") return W("not shown", "R3", "the payment's verification is pending (S3)", { qualifiers: q });
  if (m === "does not match") return W("not valid", "R3", "the payment does not match the Terms (S3)", { qualifiers: q });
  // R5: once per buyer or per payment
  if (c.per === "buyer") {
    q.push("as shown");
    const mine = k.statements.filter((s) => s.signer === Y.signer && s.terms === T.id);
    const seen = new Map();
    for (const s of mine) {
      const key = s.previous ?? "(none)";
      if (seen.has(key)) return W("fork", "R5", `the buyer's line forks at ${key} (5.7.2)`, { qualifiers: q });
      seen.set(key, s.id);
    }
    for (let p = Y.previous; p; p = stmt(k, p)?.previous) {
      const E = stmt(k, p);
      if (!E) return W("unchecked", "R5", "the buyer's line is not held before this yes (5.7.1)", { qualifiers: q });
      const counted = k.other_fillings.some((o) => o.Y === E.id && o.spot.answer === "valid");
      const ES = E.settlement && money(k, E.settlement);
      if (counted && ES && match(k, ES, E.signer) === "matches")
        return W("not valid", "R5", `one cut per buyer: counted at ${E.id}`, { qualifiers: q });
    }
  }
  // R6: a purchase made before the referrer's assent
  if (c.before_assent === "not_owed" && f.A_r) {
    q.push("per clock");
    const A = stmt(k, f.A_r);
    if (S.anchored == null || A.anchored == null) return W("not shown", "R6", "not yet anchored (5.8.5)", { qualifiers: q });
    if (S.anchored < A.anchored) return W("not valid", "R6", "the payment is anchored before the referrer's assent", { qualifiers: q });
  }
  // R4: how much
  let amt = c.share != null ? Math.floor((T.amount.value * c.share) / 1000000) : c.fixed.value;
  if (c.cap) amt = Math.min(amt, c.cap.value);
  if (c.several === "split") {
    const n = 1 + k.other_fillings.filter((o) => o.Y === f.Y && o.referrer !== f.referrer && o.spot.answer === "valid").length;
    amt = Math.floor(amt / n);
  }
  const unit = T.amount ? T.amount.unit : c.fixed.unit;
  // R7: a refund of the buyer's payment
  const w = k.inputs.words_of_sale[S.id];
  if (w == null) return W("unchecked", "R7", "the words of sale's answer on a refund is lacking (S14)", { qualifiers: q });
  if (w === "refunded") {
    const O = obligationFor(k, f);
    const paid = O ? Math.min(paidToward(k, f, O).sum, amt) : 0;
    if (c.on_refund === "returned" || paid === 0)
      return W("not valid", "R7", c.on_refund === "returned" ? "refunded: the cut is no longer owed" : "refunded before any of it was paid", { qualifiers: q, paid });
    return W("valid", "R7", "refunded: owed only what was already paid", { amount: { unit, value: paid }, qualifiers: q });
  }
  return W("valid", "R4", "a cut is owed", { amount: { unit, value: amt }, qualifiers: q });
}

// ---- Q2: is the owed cut paid ----
function cutPaid(k) {
  const o = cutOwed(k);
  if (o.answer !== "valid") return W("not shown", "R9", `no cut is owed (${o.answer}, ${o.rule})`);
  const f = k.filling, O = obligationFor(k, f);
  if (!O) return W("not shown", "R9", "no obligation for this cut is held; the cut stays owed (5.10.6)", { qualifiers: ["as shown"] });
  if (O.debtor !== debtor(k)) return W("not shown", "R9", "the obligation held is signed by another debtor than the cut's payer");
  if (k.money.some((m) => m.type === "release" && m.obligation === O.id && m.signer === f.referrer))
    return W("shown", "R9", "released by the referrer (Money 14, rule 16)");
  if (O.amount.value < o.amount.value)
    return W("not shown", "R9", "the obligation states less than the cut: the debtor's word against the Terms", { qualifiers: ["as shown"] });
  const p = paidToward(k, f, O);
  if (p.sum >= o.amount.value) return W("shown", "R9", "discharged (Money 14, rules 15 and 21)");
  if (p.refused) return W("not shown", "R10", "a payout to her flow counts only once she acts on the Terms or acknowledges the obligation (Money 14, rule 17)", { qualifiers: ["as shown"] });
  if (p.pending) return W("not shown", "R9", "a payout's verification is pending", { qualifiers: ["as shown"] });
  return W("not shown", "R9", "not paid in full", { qualifiers: ["as shown"] });
}

// ---- Q3: does what this filling gave still apply (K1's output, 5.5.3) ----
function stillApplies(k) {
  const o = cutOwed(k);
  if (o.answer === "valid") {
    const p = cutPaid(k);
    if (p.answer === "shown") return W("not valid", "R11", "no longer applies: " + p.reason);
    return W("valid", "R11", "still applies: the cut is owed and not shown paid", { qualifiers: o.qualifiers });
  }
  if (o.answer === "not valid") return W("not valid", "R11", "nothing is owed: " + o.reason);
  return W(o.answer, "R11", "as the cut's own answer: " + o.reason);
}

// ---- Q4: is a paid cut owed back by the referrer ----
function owedBack(k) {
  const o = cutOwed(k), f = k.filling;
  if (!(o.rule === "R7" && cutOf(k).on_refund === "returned" && o.paid > 0))
    return W("not valid", "R8", "nothing paid is to be returned");
  if (!f.A_r) return W("not valid", "5.10.3", "nothing counts in her name but her own assent; the proof holds none of hers");
  return W("valid", "R8", "owed back by the referrer, in her name, by her assent", { amount: { unit: k.terms.amount.unit, value: o.paid } });
}

// ---- Q5: can she be paid at all ----
function payable(k) {
  const who = k.filling.referrer;
  if (k.money.some((m) => m.type === "pointer" && m.payee === who) || (k.inputs.vault ?? {})[who])
    return W("shown", "R12", "a payee pointer or a vault of hers is held", { qualifiers: ["as shown"] });
  return W("not shown", "R12", "no payee pointer of hers is held; the cut stays owed, open", { qualifiers: ["as shown"] });
}

const Q = { cut_owed: cutOwed, cut_paid: cutPaid, still_applies: stillApplies, owed_back: owedBack, payable };

// ---- run ----
let pass = 0, fail = 0;
const words = new Set(), rules = new Set(), quals = new Set();
console.log(`${NAME}: ${file.cases.length} cases from ${path}`);
console.log("This checks text against vectors; it is not a verifier of the core.\n");
for (const c of file.cases) {
  const k = build(c);
  const got = Q[c.question](k);
  const e = c.expected;
  const okAmt = !e.amount || (got.amount && got.amount.value === e.amount.value && got.amount.unit === e.amount.unit);
  const okQ = !e.qualifiers || e.qualifiers.every((x) => (got.qualifiers ?? []).includes(x));
  const ok = got.answer === e.answer && got.rule === e.rule && okAmt && okQ;
  ok ? pass++ : fail++;
  words.add(got.answer); rules.add(got.rule); (got.qualifiers ?? []).forEach((x) => quals.add(x));
  const amt = got.amount ? ` ${got.amount.value} ${got.amount.unit}` : "";
  const ql = got.qualifiers?.length ? ` [${got.qualifiers.join(", ")}]` : "";
  console.log(`${ok ? "MATCH" : "DIFFER"}  ${c.id}  ${c.question}: ${got.answer}${amt}${ql}, ${got.rule}: ${got.reason}`);
  if (!ok) console.log(`        expected: ${e.answer} ${e.rule}${e.amount ? " " + e.amount.value : ""}`);
}
console.log(`\n${pass} of ${file.cases.length} match, ${fail} differ.`);
console.log(`Answer words given: ${[...words].sort().join(", ")}.`);
console.log(`Rules named: ${[...rules].sort().join(", ")}.`);
console.log(`Qualifiers given: ${[...quals].sort().join(", ")}.`);
process.exit(fail ? 1 : 0);
