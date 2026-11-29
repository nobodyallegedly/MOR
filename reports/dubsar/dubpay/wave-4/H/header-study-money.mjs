// DubPay W4-H: the header study, Money's lines (M1 `receiver`, M2 `refund route`, A6 `amount`)
// and which payments matched, over every act of round two.
//
// One command, from anywhere:   node reports/dubsar/dubpay/wave-4/H/header-study-money.mjs
//
// Reads (never writes) ~/Documents/mor-round-2/_research/ (feeds, windows' acts, the postman's log,
// the bank's state) and decodes acts with the round's kit (_team/dubpay/wave-2/kit/, the core
// library's WebAssembly binding). Never opens _research/ACCESS-hosts-only.md. Writes, beside this
// file, header-study-money.json (one record per act in scope) and the tables of
// header-study-money.md (between the markers "tables:begin" and "tables:end"; the prose around
// them is DubPay's, written by hand). MOR_ROUND=/path/to/mor-round-2 reads another copy;
// MOR_KIT=/path/to/kit another kit. Needs Node 22.5+ (node:sqlite).
//
// The act set is read as DubPay's W2-B listing read it (listing-money-data.mjs, wave 2): every
// home's feed pages, dubsar's relay copy (opened read-only from a copy), every window's kept acts,
// each act once by its id.
//
// What this script does by hand, and only here: the patterns that read the words (PRICE, RECEIVE,
// REFUND below) and the names of the hosts' prompts. Every count, id and amount is computed. A
// reading of words by pattern is marked "pattern" in the JSON; what it found in each act is there
// whole, so a reader can check it.
//
// Header draft 1 (branch claude/header-section-mics-draft-kvusge, docs/header/header-section-draft-1.md):
// M1 receiver: Money payee pointer f0, obligation f1, settlement receipt f3, payment claim f2,
//    price tag f5; for Terms, Agreements' Terms key 10 `receiver`.
// M2 refund route: Money payment claim f7 (and a field Money's rewrite adds).
// A6 amount: Agreements' Terms `amount` (draft 26; no key in encoding 2 or 3); obligation f2,
//    settlement receipt f4, payment claim f3.
// D4 fee went to DubWeb by the seam answer (_team/dublaw/wave-4/seams.md: DubPay reads M1, M2, A6
// and every payment that followed); it is not counted here.

import { readFileSync, readdirSync, existsSync, writeFileSync, copyFileSync, mkdtempSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { DatabaseSync } from 'node:sqlite';

const HERE = dirname(fileURLToPath(import.meta.url));
const ROUND = process.env.MOR_ROUND || join(process.env.HOME, 'Documents/mor-round-2');
const R = join(ROUND, '_research');
const KIT = process.env.MOR_KIT || join(ROUND, '_team/dubpay/wave-2/kit');
const { mor, plain, hex, unhex, SPECS } = await import(join(KIT, 'lib/core.mjs'));
const NEW = mor.agreementsNewSpecs();
const AG = NEW.terms.spec;      // Terms (type 0) and Statement (type 1), draft 25 / encoding 2
const REPORT = NEW.report.spec; // the payment report (the report block, proposal 4)
const MS = plain(mor.moneySpecs());
const sha256 = (b) => createHash('sha256').update(b).digest('hex');
const s8 = (h) => (h ? String(h).slice(0, 8) + '…' : null);

// ---------- 1. every act, each once ----------
const acts = new Map();
const read = { feedFiles: 0, windowFiles: 0, skipped: 0 };
function add(bytes, src) {
  let d; try { d = mor.describeAct(bytes); } catch { read.skipped++; return; }
  let a = acts.get(d.id); if (!a) acts.set(d.id, (a = { d, bytes, srcs: new Set() }));
  a.srcs.add(src);
}
for (const h of readdirSync(join(R, 'feeds')).sort()) {
  const dir = join(R, 'feeds', h);
  for (const f of readdirSync(dir).sort()) {
    if (!f.endsWith('.cbor')) continue;
    read.feedFiles++;
    const v = mor.cborDecode(new Uint8Array(readFileSync(join(dir, f))));
    for (const e of Array.isArray(v) ? v : v.get(0)) add(e instanceof Uint8Array ? e : e[2], 'home:' + h);
  }
  if (existsSync(join(dir, 'relay.db'))) {
    // Opening relay.db in place rewrites its -shm file even read-only: read a copy.
    const tmp = mkdtempSync(join(tmpdir(), 'dubpay-h-'));
    for (const f of ['relay.db', 'relay.db-wal']) if (existsSync(join(dir, f))) copyFileSync(join(dir, f), join(tmp, f));
    const db = new DatabaseSync(join(tmp, 'relay.db'), { readOnly: true });
    for (const r of db.prepare('select bytes from items where kind = 0').all()) add(new Uint8Array(r.bytes), 'home:' + h);
    db.close(); rmSync(tmp, { recursive: true, force: true });
    read.feedFiles++;
  }
}
for (const w of readdirSync(join(R, 'windows')).sort()) {
  const dir = join(R, 'windows', w, 'acts');
  if (!existsSync(dir)) continue;
  for (const f of readdirSync(dir)) if (f.endsWith('.mor')) { add(new Uint8Array(readFileSync(join(dir, f))), 'window:' + w); read.windowFiles++; }
}

// When and from which tray each act was first carried (the postman's log); the bank's paid notices.
const carried = new Map();
const logLines = readFileSync(join(R, 'postman/log/carried.jsonl'), 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
for (const x of logLines) {
  if (x.event === 'carried' && x.method === 'POST' && x.path === '/acts' && x.sent) {
    const c = carried.get(x.sent.sha256); if (!c || x.time < c.time) carried.set(x.sent.sha256, { time: x.time, tray: x.tray });
  }
}
const DAYNO = { '2026-11-15': 1, '2026-11-16': 2, '2026-11-17': 3, '2026-11-18': 4, '2026-11-20': 5 };
const dayOf = (iso) => (iso ? DAYNO[new Date(new Date(iso).getTime() + 3600e3).toISOString().slice(0, 10)] ?? null : null);
const trayCount = new Map();
for (const a of acts.values()) {
  const c = carried.get(sha256(a.bytes)); a.time = c?.time ?? null; a.tray = c?.tray ?? null; a.day = dayOf(a.time);
  if (a.tray && a.d.signer) { let m = trayCount.get(a.d.signer); if (!m) trayCount.set(a.d.signer, (m = new Map())); m.set(a.tray, (m.get(a.tray) || 0) + 1); }
}
const windowOf = (s) => { const m = trayCount.get(s); return m ? [...m].sort((x, y) => y[1] - x[1])[0][0] : null; };
const byPrefix = new Map(); for (const id of acts.keys()) { const k = id.slice(0, 8); byPrefix.set(k, byPrefix.has(k) ? null : id); }

// ---------- 2. the texts, and every set of words a Terms body can name ----------
const words = new Map(); // fingerprint -> { form: 'text'|'cbor', text?, map?, from, how }
const texts = new Map();
for (const a of acts.values()) {
  if (!a.d.public || a.d.spec !== SPECS.text || a.d.type !== 0) continue;
  const t = mor.cborDecode(a.d.payload).get(0); if (typeof t !== 'string') continue;
  a.text = t; texts.set(a.d.id, a);
  const b = Buffer.from(t, 'utf8');
  const rec = { form: 'text', text: t, from: a.d.id };
  if (!words.has(sha256(b))) words.set(sha256(b), { ...rec, how: 'SHA-256 of a text act' });
  const wh = mor.workHash(new Uint8Array(b)); if (!words.has(wh)) words.set(wh, { ...rec, how: 'work hash of a text act' });
}
// Words written as canonical CBOR in hex inside a text act (the shower work's words, posted by their owners).
for (const a of texts.values()) {
  for (const m of a.text.matchAll(/[0-9a-f]{80,}/g)) {
    if (m[0].length % 2) continue;
    const b = unhex(m[0]); let v; try { v = mor.cborDecode(b); } catch { continue; }
    if (!(v instanceof Map)) continue;
    for (const [h, how] of [[mor.workHash(b), 'work hash of CBOR words posted in hex'], [sha256(b), 'SHA-256 of CBOR words posted in hex']])
      if (!words.has(h)) words.set(h, { form: 'cbor', map: v, from: a.d.id, how });
  }
}

// ---------- 3. the bank: invoices, their memos ----------
const bank = JSON.parse(readFileSync(join(R, 'postman/bank-state.json'), 'utf8'));
const CH = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l';
function memoOf(req) { // the BOLT 11 description (tag d); the kit's decoder says only whether one is present
  const s = req.toLowerCase(), i = s.lastIndexOf('1'); const d = [...s.slice(i + 1, -6)].map((c) => CH.indexOf(c));
  for (let p = 7; p + 3 <= d.length;) {
    const t = d[p], len = d[p + 1] * 32 + d[p + 2], data = d.slice(p + 3, p + 3 + len); p += 3 + len;
    if (CH[t] === 'd') { let bits = 0, acc = 0; const out = []; for (const v of data) { acc = ((acc << 5) | v) & 0xffffff; bits += 5; if (bits >= 8) { bits -= 8; out.push((acc >> bits) & 255); } } return Buffer.from(out).toString('utf8'); }
  }
  return null;
}
const invoices = new Map();
for (const [hash, v] of Object.entries(bank.invoices)) {
  let li = null; try { li = mor.lightningInvoice(v.request); } catch {}
  invoices.set(hash, { hash, payee: v.identity, tray: v.tray, amount: v.amount, paid: v.paid ?? null, state: v.state, made: v.made, memo: memoOf(v.request), kitRead: li ? { amountMsat: String(li.amountMsat ?? ''), hasDescription: li.hasDescription } : null });
}

// ---------- 4. reading the words (patterns, DubPay's) ----------
const PRICE = [
  /\bprice[^.:]*?:\s*([\d][\d,']*)\s*sats?\b/i,
  /\bprice[^.]*?\bis\s*([\d][\d,']*)\s*sats?\b/i,
  /\bfor\s+([\d][\d,']*)\s*sats?\b/i,
  /\b([\d][\d,']*)\s*sats?\s+(?:a|per)\s+\w+/i,
  /\bpay(?:s|ing)?\s+([\d][\d,']*)\s*sats?\b/i,
  /^\s*([\d][\d,']*)\s*sats?\b/i,
  /:\s*([\d][\d,']*)\s*sats?\b/i,
];
const RECEIVE = /(receiv|paid to|pays? (?:it )?to|goes to|the rest to|is paid|payee|seller|pays my own|paid to me)/i;
const PRONOUN = /(paid to me\b|pays my own account|to me, the receiver|is paid to me|paid to the invoice I post)/i;
const REFUND = /\brefund/i;
const bankIds = new Set(Object.keys(JSON.parse(readFileSync(join(R, 'postman/bank-state.json'), 'utf8')).accounts));
const agreementIds = new Set([...acts.values()].filter((a) => a.d.public && a.d.spec === AG && a.d.type === 0).map((a) => { const p = mor.cborDecode(a.d.payload); return p.has(1) ? hex(p.get(1)) : a.d.id; }));
const identities = new Set([...acts.values()].map((a) => a.d.signer).filter(Boolean));
const num = (s) => Number(String(s).replace(/[,']/g, ''));
const sentences = (t) => t.replace(/\n+/g, ' ').split(/(?<=[.!?])\s+/);
function readProse(t, signer) {
  const out = { prices: [], receivers: new Set(), pronoun: false, names: [], refund: null, priceSentence: null, receiverSentences: [] };
  for (const s of sentences(t)) {
    if (/\bsats?\b/i.test(s) && /(price|buy|for \d|pays? |paid|sats? (a|per) |costs?)/i.test(s) && !/(prize|bount|budget|cap\b|at most|limit|held)/i.test(s) && !(/\b(fee|fixed|share|parts?)\b|%/i.test(s) && !/\bprice\b/i.test(s))) {
      for (const re of PRICE) { const m = s.match(re); if (m) { out.prices.push(num(m[1])); out.priceSentence ??= s.slice(0, 240); break; } }
    }
    if (RECEIVE.test(s)) {
      const ids = [...s.matchAll(/(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])/g)].map((m) => m[0]);
      // An id in a receiving sentence that is the act or the work being sold is not a receiver.
      for (const id of ids) if (identities.has(id) || bankIds.has(id)) out.receivers.add(id);
      for (const m of s.matchAll(/(?:paid to|received by|receiver is|receiver:)[^.;]{0,40}?agreement\s+([0-9a-f]{64})/gi)) if (agreementIds.has(m[1])) out.receivers.add(m[1]);
      if (PRONOUN.test(s)) out.pronoun = true;
      const nm = s.match(/(?:paid to|received by|goes to|receiver is|is the receiver)\s+([A-Z][\w&.' -]{1,40}?)(?=[,.;(]| the | and |$)/);
      if (nm && !/^[0-9a-f]{8}/.test(nm[1])) out.names.push(nm[1].trim());
      const nm2 = s.match(/([A-Z][\w'-]+(?: [A-Z][\w'-]+){0,3})(?: \([0-9a-f…. ]+\))?,? (?:is|as) (?:the )?(?:only )?(?:seller and the )?receiver/);
      if (nm2) out.names.push(nm2[1].trim());
      const nm3 = s.match(/^([A-Z][\w'&.-]+(?: [A-Z][\w'-]+)?) (?:receives|is paid|is the receiver)/);
      if (nm3) out.names.push(nm3[1].trim());
      out.receiverSentences.push(s.slice(0, 240));
    }
    if (REFUND.test(s)) out.refund ??= s.slice(0, 240);
  }
  if (out.pronoun && signer) out.receivers.add(signer);
  out.prices = [...new Set(out.prices)];
  return out;
}
function readShowerWords(m, signer) {
  // The shower work's words (DubLaw's cMIP, drafts 5 and 12): 1 holdings, 2 remainder, 4 prose, 5 fixed, 9 delivery.
  const owner = (o) => (Array.isArray(o) ? { kind: ['signer', 'agreement', 'spot', 'rotating'][o[0]], id: o[1] instanceof Uint8Array ? hex(o[1]) : o[1] ?? null } : null);
  const prose = typeof m.get(4) === 'string' ? readProse(m.get(4), signer) : readProse('', signer);
  if (!Array.isArray(m.get(1) ?? [])) return { shape: 'CBOR words of another shape', ...prose };
  const holdings = (m.get(1) || []).map((h) => ({ owner: owner(h[0]), parts: Number(h[1]) }));
  const fixed = (m.get(5) || []).map((f) => ({ owner: owner(f[0]), sats: Number(f[1]) }));
  const delivery = m.get(9) ? { deliverer: owner(m.get(9)[0]), within: Number(m.get(9)[1]), refund: m.get(9)[2] === true } : null;
  return { title: m.get(0) ?? null, prose: m.get(4) ?? null, holdings, remainder: owner(m.get(2)), fixed, delivery, ...prose };
}

// ---------- 5. Terms: what the fields said, what the words said ----------
const roots = new Map(); // root -> [terms ids]
const records = [];
const PRICED = new Map(); // terms id -> record (a price in fields or words)
const showerSpecs = new Set();
for (const t of texts.values()) if (/^# cMIP (shower work|the straight split|DubPay's straight split|public flow|Hop's split)/i.test(t.text)) {
  try { showerSpecs.add(mor.decodeSpec(mor.cborEncode(new Map([[0, 0], [1, unhex(t.d.signer)], [9, t.text]]))).hash); } catch {}
}
const NOTICE7 = '2026-11-16T13:39:00Z', NOTICE8 = '2026-11-16T17:29:00Z'; // hosts-log: apps 14:39, attack 18:29 Europe/Zurich
const CONTEST = 'd755b7ed724994f27bf5197391d46fc5fa92aa8edc36a1fdc35565cdf627397a';
function prompted(a, extraText = '') {
  const p = [];
  const txt = (a.text || '') + ' ' + extraText;
  if (a.day === 5) p.push('day-five prompt (inferred: first carried on day five)');
  if (a.time && a.time >= NOTICE8 && /\b(attack|bount(y|ies)|finding|hole)\b/i.test(txt)) p.push('notice 8 (inferred: an attack, a finding or a bounty named, after the notice)');
  if (a.time && a.time >= NOTICE7 && /\b(app|tray app|media [0-9a-f]{8})/i.test(txt) && /(sat|price|pay)/i.test(txt)) p.push('notice 7 (inferred: an app priced or paid, after the notice)');
  if (txt.includes(CONTEST) || txt.includes('d755b7ed')) p.push("the hosts' contest (traced: its act named)");
  return p;
}
function party(p) {
  if (!Array.isArray(p)) return { kind: 'unknown' };
  if (p[0] === 0) return { kind: 'signer', id: hex(p[1]) };
  if (p[0] === 2) return { kind: 'agreement', id: hex(p[1]) };
  return { kind: 'spot', cmip: p[1] instanceof Map && p[1].get(1) instanceof Uint8Array ? hex(p[1].get(1)) : null };
}
for (const a of acts.values()) {
  if (!a.d.public || a.d.spec !== AG || a.d.type !== 0) continue;
  const p = mor.cborDecode(a.d.payload);
  const id = a.d.id, root = p.has(1) ? hex(p.get(1)) : id;
  if (!roots.has(root)) roots.set(root, []); roots.get(root).push(id);
  const parties = (p.get(2) || []).map(party);
  const keys = [...p.keys()].map(Number);
  a.sockets = [4, 6, 13, 14, 16].filter((k) => p.has(k)).map((k) => hex(k === 4 ? p.get(4)[1][0] : p.get(k)[0]));
  // M1, the field: key 10
  let m1f = null;
  if (p.has(10)) {
    const r = p.get(10);
    if (r[0] === 0) { const pt = parties[Number(r[1])] ?? { kind: 'beyond the parties' }; m1f = { bytes: plain(r), form: 'party', position: Number(r[1]), party: pt, paid: pt.kind === 'signer' || pt.kind === 'agreement' ? pt.id : null }; }
    else if (r[0] === 2) m1f = { bytes: plain(r), form: 'agreement', paid: hex(r[1]) };
    else m1f = { bytes: plain(r), form: 'other' };
  }
  // A6 and M2, the fields: Terms have no `amount` key (encoding 2 has none; draft 26's has no key yet, encoding 3 item 21) and no refund field.
  const a6f = null, m2f = null;
  const otherAmountKeys = keys.filter((k) => k > 19);
  // the words
  const body = p.get(4); const fp = body ? hex(body[0]) : null; const bodyCmip = body ? hex(body[1][0]) : null;
  const bodyParams = body ? plain(body[1][1]) : null;
  const w = fp ? words.get(fp) : null;
  let wr = null;
  if (w?.form === 'text') wr = { readable: true, form: 'plain words', how: w.how, from: w.from, ...readProse(w.text, a.d.signer) };
  else if (w?.form === 'cbor') wr = { readable: true, form: 'shower-work CBOR words', how: w.how, from: w.from, ...readShowerWords(w.map, a.d.signer) };
  else wr = { readable: false, why: fp ? 'no text act holds bytes with this fingerprint' : 'no body', prices: [], receivers: new Set(), names: [], refund: null };
  // An agreement named as receiver in the words: "the work's agreement <root>", "agreement <root>"
  const wset = [...wr.receivers];                       // who the prose says is paid, by id
  const owners = [];                                     // who the shower-work words make owners (parts, fixed, remainder)
  for (const h of wr.holdings || []) if (typeof h.owner?.id === 'string') owners.push(h.owner.id);
  for (const f of wr.fixed || []) if (typeof f.owner?.id === 'string') owners.push(f.owner.id);
  if (typeof wr.remainder?.id === 'string') owners.push(wr.remainder.id);
  const own = [...new Set(owners)];
  // M1: compare the field with the words
  let m1;
  const nameMatch = (nm, who) => who && windowOf(who) && nm.toLowerCase().replace(/[^a-z]/g, '').startsWith(windowOf(who).replace(/[^a-z]/g, ''));
  const names = wr.names || [];
  if (m1f) {
    if (wset.length) {
      if (m1f.paid && wset.length === 1 && wset[0] === m1f.paid) m1 = 'both: agree';
      else if (m1f.paid && wset.includes(m1f.paid)) m1 = 'both: the field names one of several the words say are paid';
      else m1 = 'both: differ';
    } else if (names.length) m1 = names.some((n) => nameMatch(n, m1f.paid)) ? 'both: agree by name (inferred)' : 'both: the words name by name only, not comparable by bytes';
    else if (own.length) m1 = m1f.paid && own.includes(m1f.paid) ? 'both: the field names one of the owners the words list' : 'both: the field names the service or a deal; the words list only the owners';
    else m1 = 'fields only';
  } else m1 = wset.length || names.length || own.length ? 'words only' : 'neither';
  // A6
  const prices = wr.prices || [];
  const a6 = prices.length ? 'words only' : 'neither';
  // M2
  const refundWords = wr.refund || (wr.delivery?.refund ? 'shower words key 9: delivery with refund true' : null);
  const m2 = refundWords ? 'words only' : 'neither';
  const rec = {
    id, kind: 'Terms', signer: a.d.signer, window: a.tray ?? windowOf(a.d.signer), day: a.day, root, version: p.has(0) ? 'replaces ' + s8(hex(p.get(0))) : 'first',
    parties, keys, bodyCmip, bodyParams, otherAmountKeys,
    fields: { M1: m1f, M2: m2f, A6: a6f },
    words: { readable: wr.readable, why: wr.why ?? null, form: wr.form ?? null, how: wr.how ?? null, from: wr.from ?? null, title: wr.title ?? null,
      prices, priceSentence: wr.priceSentence ?? null, receivers: wset, owners: own, receiverNames: [...new Set(wr.names ?? [])], receiverPronoun: !!wr.pronoun, receiverSentences: (wr.receiverSentences || []).slice(0, 3),
      holdings: wr.holdings ?? null, remainder: wr.remainder ?? null, fixed: wr.fixed ?? null, delivery: wr.delivery ?? null, refund: refundWords, reading: 'pattern' },
    lines: { M1: m1, M2: m2, A6: a6 },
    prompted: prompted(a, w?.text || wr.prose || ''),
    payments: [], cases: [],
  };
  records.push(rec);
  if (prices.length) PRICED.set(id, rec);
}

// ---------- 6. Statements naming a settlement; reports; any other act carrying an amount or an invoice ----------
const UNIT = MS.units && typeof MS.units === 'object' ? Object.values(MS.units).filter((x) => typeof x === 'string' && /^[0-9a-f]{64}$/.test(x)) : [];
const unitsSeen = new Map();
const KNOWN_UNITS = new Set(UNIT);
for (const a of acts.values()) if (a.d.public && a.d.spec === REPORT) { try { for (const l of mor.cborDecode(a.d.payload).get(2) || []) KNOWN_UNITS.add(hex(l[1][0])); } catch {} }
function scanAmounts(x, out) { // [unit hash, uint] pairs, and BOLT 11 strings
  if (Array.isArray(x)) { if (x.length === 2 && x[0] instanceof Uint8Array && x[0].length === 32 && KNOWN_UNITS.has(hex(x[0])) && (typeof x[1] === 'number' || typeof x[1] === 'bigint')) out.amounts.push({ unit: hex(x[0]), value: Number(x[1]) }); x.forEach((y) => scanAmounts(y, out)); }
  else if (x instanceof Map) for (const [k, v] of x) { scanAmounts(k, out); scanAmounts(v, out); }
  else if (typeof x === 'string') { for (const m of x.matchAll(/\blnbcrt[0-9a-z]{20,}/g)) out.invoices.push(m[0]); }
  else if (x instanceof Uint8Array && x.length > 40) { try { scanAmounts(mor.cborDecode(x), out); } catch {} }
}
const stmts = [], reports = [], others = [];
for (const a of acts.values()) {
  if (!a.d.public || !a.d.payload) continue;
  if (a.d.spec === AG && a.d.type === 1) {
    const p = mor.cborDecode(a.d.payload);
    const o = { amounts: [], invoices: [] }; if (p.has(3)) scanAmounts(p.get(3), o);
    if (!p.has(9) && !o.amounts.length && !o.invoices.length) continue;
    const st = p.has(9) ? hex(p.get(9)) : null;
    stmts.push({ a, terms: hex(p.get(1)), agreement: hex(p.get(0)), kindOf: plain(p.get(2)), settlement: st, contentAmounts: o.amounts, contentInvoices: o.invoices });
  } else if (a.d.spec === REPORT) {
    const p = mor.cborDecode(a.d.payload);
    const call = p.get(0); const lines = (p.get(2) || []).map((l) => {
      const amt = { unit: hex(l[1][0]), value: Number(l[1][1]) }; unitsSeen.set(amt.unit, (unitsSeen.get(amt.unit) || 0) + 1);
      const who = (w) => (Array.isArray(w) ? { kind: w[0] === 0 ? 'signer' : 'agreement', id: hex(w[1]) } : null);
      if (l[0] === 0) return { line: 'received', amount: amt, by: hex(l[2]) };
      if (l[0] === 1) return { line: 'passed on', amount: amt, to: who(l[2]), by: hex(l[3]), closes: l[4] ? plain(l[4]) : null };
      if (l[0] === 2) return { line: 'own part', amount: amt };
      if (l[0] === 3) return { line: 'kept', amount: amt };
      return { line: 'still owed', amount: amt, to: who(l[2]) };
    });
    reports.push({ a, call: hex(call[0]), task: call[1] ?? null, lines });
  } else if (a.d.spec !== SPECS.text && a.d.spec !== SPECS.identity && a.d.spec !== SPECS.envelopes) {
    let p; try { p = mor.cborDecode(a.d.payload); } catch { continue; }
    const o = { amounts: [], invoices: [] }; scanAmounts(p, o);
    if (o.amounts.length || o.invoices.length) others.push({ a, ...o });
  }
}
const moneySpecSet = new Set([SPECS.money, ...Object.values(MS).map((v) => (typeof v === 'string' ? v : v?.hash)).filter((x) => typeof x === 'string')]);
const moneyActs = [...acts.values()].filter((a) => a.d.public && typeof a.d.spec === 'string' && moneySpecSet.has(a.d.spec));

// ---------- 7. payments: which name a priced Terms or the sale it priced ----------
const termsOf = new Map(); // any id (Terms id, root, the work it sells) -> Set(terms ids)
const link = (k, t) => { if (!k) return; let s = termsOf.get(k); if (!s) termsOf.set(k, (s = new Set())); s.add(t); };
for (const r of records) {
  link(r.id, r.id); link(r.root, r.id);
  const prose = (r.words.priceSentence || '') + ' ' + (r.words.from && acts.get(r.words.from)?.text || '');
  const work = prose.match(/(?:work published as act|published as act|the work,? act)\s+([0-9a-f]{64})/i);
  if (work) { r.work = work[1]; link(work[1], r.id); }
}
const stmtByInv = new Map(); for (const s of stmts) if (s.settlement) { if (!stmtByInv.has(s.settlement)) stmtByInv.set(s.settlement, []); stmtByInv.get(s.settlement).push(s); }
const reportByInv = new Map();
for (const rp of reports) for (const l of rp.lines) if (l.by) { if (!reportByInv.has(l.by)) reportByInv.set(l.by, []); reportByInv.get(l.by).push({ rp, l }); }
const invTies = new Map(); // invoice -> [{terms, how}]
const tie = (inv, t, how) => { if (!invTies.has(inv)) invTies.set(inv, []); const L = invTies.get(inv); if (!L.some((x) => x.terms === t && x.how === how)) L.push({ terms: t, how }); };
const memoNames = new Map();
for (const inv of invoices.values()) {
  const m = inv.memo || '';
  const hexes = [...m.matchAll(/(?<![0-9a-f])([0-9a-f]{8,64})(?![0-9a-f])/g)].map((x) => x[1]);
  memoNames.set(inv.hash, hexes);
  for (const h of hexes) for (const [k, set] of termsOf) if (k.startsWith(h)) for (const t of set) tie(inv.hash, t, 'memo names ' + (k === t ? 'the Terms' : acts.get(k)?.d.spec === AG ? 'the agreement' : 'the work it sells') + ' (' + h.slice(0, 8) + ')');
  for (const s of stmtByInv.get(inv.hash) || []) for (const k of [s.terms, s.agreement]) for (const t of termsOf.get(k) || []) tie(inv.hash, t, 'a Statement (' + s8(s.a.d.id) + ') names it as its settlement');
  for (const { rp, l } of reportByInv.get(inv.hash) || []) for (const t of termsOf.get(rp.call) || []) tie(inv.hash, t, "a report's " + l.line + ' line (' + s8(rp.a.d.id) + ') names it, under the call ' + s8(rp.call));
}
// A deal's Terms (a split service's) carries no price; the sale it serves does. A report under a deal names the payment
// it received: that payment ties to the sale by its memo, where the memo names it.
const priceOf = (t) => PRICED.get(t)?.words.prices ?? null;
const paidOf = (inv) => (inv.state === 'settled' ? inv.paid ?? inv.amount : 0);
const matchRows = [];
const passedOnInv = new Set(reports.flatMap((rp) => rp.lines.filter((l) => l.line === 'passed on').map((l) => l.by)));
const rootOf = (t) => records.find((r) => r.id === t)?.root ?? t;
for (const [h, ties] of invTies) {
  const inv = invoices.get(h);
  const byRoot = new Map();
  for (const x of ties) {
    if (/passed on line/.test(x.how)) continue; // a share passed on is not a payment of the price: Table 8
    const root = rootOf(x.terms);
    const versions = (roots.get(root) || [x.terms]).filter((t) => priceOf(t));
    if (!versions.length) continue;
    const named = priceOf(x.terms) ? x.terms : null;
    let e = byRoot.get(root); if (!e) byRoot.set(root, (e = { root, named: new Set(), how: new Set(), versions }));
    if (named) e.named.add(named); e.how.add(x.how.replace(/ \(.*$/, ''));
  }
  for (const e of byRoot.values()) {
    const termsIds = e.named.size ? [...e.named] : e.versions;
    const prices = [...new Set(termsIds.flatMap((t) => priceOf(t)))];
    const paid = paidOf(inv);
    let verdict;
    if (inv.state !== 'settled') verdict = 'not paid (' + inv.state + ')';
    else if (prices.includes(paid)) verdict = prices.length > 1 ? 'exactly one of the prices the words state' : 'exactly the price';
    else if (paid > Math.max(...prices)) verdict = 'more';
    else if (paid < Math.min(...prices)) verdict = 'less';
    else verdict = 'between the prices the words state';
    const recvs = new Set(); // the field's receiver, and where it is an agreement, that agreement's own receiver (one hop, by bytes)
    for (const t of termsIds) { const f = PRICED.get(t).fields.M1?.paid; if (!f) continue; recvs.add(f);
      for (const d of roots.get(f) || []) { const dr = records.find((r) => r.id === d)?.fields.M1?.paid; if (dr) recvs.add(dr); } }
    const proseRecv = new Set(termsIds.flatMap((t) => PRICED.get(t).words.receivers));
    const ownersW = new Set(termsIds.flatMap((t) => PRICED.get(t).words.owners || []));
    const wrecv = new Set([...proseRecv, ...ownersW]);
    const toReceiver = recvs.size ? (recvs.has(inv.payee) ? "the field's receiver" : "not the field's receiver") : 'no receiver field';
    const toWords = wrecv.size ? (wrecv.has(inv.payee) ? 'one the words name' : 'not one the words name') : 'the words name no one by id';
    const memo = inv.memo || '';
    const role = /refund/i.test(memo) ? 'a refund' : passedOnInv.has(h) || /(\d+\s*x\s*\d+|%|share|payout|part of)/i.test(memo) || (ownersW.has(inv.payee) && !recvs.has(inv.payee) && !proseRecv.has(inv.payee)) ? 'a share passed on' : 'a payment of the price';
    if (role !== 'a payment of the price' && inv.state === 'settled') verdict = role;
    const row = { invoice: h, memo: memo.slice(0, 160), role, terms: termsIds, root: e.root, how: [...e.how], whichVersion: e.named.size ? 'named' : 'any priced version of the agreement', prices, paid, invoiceAmount: inv.amount, state: inv.state, payee: inv.payee, verdict, payeeIs: [toReceiver, toWords] };
    matchRows.push(row);
    for (const t of termsIds) PRICED.get(t).payments.push({ invoice: h, how: row.how, paid, state: inv.state, verdict, payee: inv.payee, payeeIs: row.payeeIs });
  }
}
// Splits: reports whose received line names a payment, beside the passed-on lines.
const splitRows = reports.map((rp) => {
  const rec = rp.lines.filter((l) => l.line === 'received'), out = rp.lines.filter((l) => l.line !== 'received');
  const received = rec.reduce((s, l) => s + l.amount.value, 0), parted = out.filter((l) => l.line !== 'still owed').reduce((s, l) => s + l.amount.value, 0);
  const owed = out.filter((l) => l.line === 'still owed').reduce((s, l) => s + l.amount.value, 0);
  const sales = new Set(); for (const l of rec) for (const t of (invTies.get(l.by) || []).filter((x) => priceOf(x.terms)).map((x) => x.terms)) sales.add(t);
  const passedPaid = out.filter((l) => l.line === 'passed on').map((l) => { const inv = invoices.get(l.by); return { to: l.to, amount: l.amount.value, invoice: inv ? { state: inv.state, paid: paidOf(inv), payee: inv.payee, payeeIsTo: inv.payee === l.to?.id } : null }; });
  const side = !rec.length ? 'no received line' : rec.every((l) => passedOnInv.has(l.by)) ? 'an owner confirming a share' : 'the service (or seller) receiving the payment';
  const vsPrice = !sales.size || side !== 'the service (or seller) receiving the payment' ? null
    : [...sales].some((t) => priceOf(t).includes(received)) ? 'the price' : [...sales].some((t) => priceOf(t).some((p) => p && received % p === 0)) ? 'a multiple of the price (inferred: several purchases in one payment)' : 'other than the price';
  return { report: rp.a.d.id, signer: rp.a.d.signer, side, vsPrice, call: rp.call, task: rp.task, received, parted, owed, sums: !out.length ? 'received lines only (a confirmation)' : !rec.length ? 'no received line' : received === parted + owed ? (owed ? 'received = parted + still owed' : 'received = parted') : 'received ≠ parted + still owed',
    salesTied: [...sales], salePrice: [...sales].map((t) => priceOf(t)).flat(), passed: passedPaid,
    receivedInvoices: rec.map((l) => { const inv = invoices.get(l.by); return inv ? { invoice: l.by, state: inv.state, paid: paidOf(inv), payee: inv.payee, payeeIsSigner: inv.payee === rp.a.d.signer } : { invoice: l.by, notAnInvoice: true, isAct: acts.has(l.by) }; }) };
});

// ---------- 8. records for Statements, reports and other carriers ----------
for (const s of stmts) {
  const inv = s.settlement ? invoices.get(s.settlement) : null;
  records.push({ id: s.a.d.id, kind: 'Statement', signer: s.a.d.signer, window: s.a.tray ?? windowOf(s.a.d.signer), day: s.a.day, statementKind: s.kindOf, terms: s.terms, agreement: s.agreement,
    fields: { settlement: s.settlement, settlementIs: inv ? 'a bank invoice (its payment hash), not an act' : s.settlement ? (acts.has(s.settlement) ? 'an act' : 'nothing held') : null, contentAmounts: s.contentAmounts, contentInvoices: s.contentInvoices.length },
    bank: inv ? { payee: inv.payee, amount: inv.amount, paid: inv.paid, state: inv.state } : null,
    lines: { M1: 'neither (no Money act: the receiver is in the bank only)', M2: 'neither', A6: s.contentAmounts.length ? 'fields only (in content, no header line)' : 'neither (the amount is in the bank only)' },
    prompted: prompted(s.a), payments: [], cases: [] });
}
for (const rp of reports) {
  const row = splitRows.find((x) => x.report === rp.a.d.id);
  records.push({ id: rp.a.d.id, kind: 'payment report', signer: rp.a.d.signer, window: rp.a.tray ?? windowOf(rp.a.d.signer), day: rp.a.day, call: rp.call, task: rp.task,
    fields: { lines: rp.lines }, sums: row.sums, received: row.received, parted: row.parted, owed: row.owed, salesTied: row.salesTied,
    lines: { M1: "fields only: `to` of passed-on and still-owed lines; no header line translates a report's lines", M2: 'neither', A6: 'fields only: every line\'s amount; no header line translates it' },
    prompted: prompted(rp.a), payments: row.receivedInvoices, cases: [] });
}
for (const o of others) records.push({ id: o.a.d.id, kind: 'other (a cMIP\'s own act type)', spec: o.a.d.spec, type: o.a.d.type, signer: o.a.d.signer, window: o.a.tray ?? windowOf(o.a.d.signer), day: o.a.day,
  fields: { amounts: o.amounts, invoices: o.invoices.length }, lines: { M1: 'neither (no Money act)', M2: 'neither', A6: o.amounts.length ? 'fields only, under a cMIP\'s act type: no header line' : 'neither (an invoice string only)' }, prompted: prompted(o.a), payments: [], cases: [] });

// ---------- 9. the header's cases: something false, or nothing where a line was needed ----------
const CASES = {
  'A6 none: a price in the words, no field': 'The words state a price; the Terms carry no `amount` (encoding 2 has no key, draft 26 none yet). Header draft 1 would show no A6 line, so nothing to compare with what is paid.',
  'M1 none: a receiver in the words, no field': 'The words name who is paid; the Terms carry no `receiver`. No M1 line.',
  'M1 partial: one of several': 'M1 shows one receiver; the words name several who are paid or own parts (a split). The line is true and says less than the words.',
  'M1 differs': 'M1 shows a receiver the words do not name as receiving.',
  'M1 service, not owners': 'M1 shows the split service or the deal; the words list the owners, and the service is none of them. True of the bytes; a buyer reading M1 alone sees one payee and no share.',
  'M1 agreement': 'M1 names an agreement by its root (`[2, root]` or a party that is an agreement): the person sees a root, not who is paid in the end.',
  'M2 none: a refund in the words, no field': 'The words promise or describe a refund; no act carries a refund route. No M2 line.',
  'payment not an act': 'The payment is a bank invoice, not an act: it has no route to a text and no header block; nothing can be compared with the Terms by the header.',
  'settlement names a non-act': "The Statement's `settlement` names a payment hash, not an act: C5 would show a pointer no reader can fetch as an act, and no A6 or M1 from a Money act.",
  'report: lines with no header line': "A payment report states amounts and receivers in its lines; header draft 1 has no line for a report (it left the core with §5.11).",
  'paid other than the price': 'A payment tied to priced Terms paid more or less than the price; with no A6 field, the header could not have shown the mismatch.',
  'paid to someone else': 'A payment tied to priced Terms went to an identity that neither the receiver field nor the words name.',
  'other: amount under a cMIP act type': "An act of a players' cMIP carries an amount or an invoice; no header line exists for it (no Money act type).",
};
const addCase = (r, k) => { if (!r.cases.includes(k)) r.cases.push(k); };
for (const r of records) {
  if (r.kind === 'Terms') {
    if (r.words.prices.length) addCase(r, 'A6 none: a price in the words, no field');
    if (r.lines.M1 === 'words only') addCase(r, 'M1 none: a receiver in the words, no field');
    if (r.lines.M1 === 'both: the field names one of several the words say are paid' || r.lines.M1 === 'both: the field names one of the owners the words list') addCase(r, 'M1 partial: one of several');
    if (r.lines.M1 === 'both: differ') addCase(r, 'M1 differs');
    if (r.lines.M1.startsWith('both: the field names the service')) addCase(r, 'M1 service, not owners');
    if (r.fields.M1 && (r.fields.M1.form === 'agreement' || r.fields.M1.party?.kind === 'agreement')) addCase(r, 'M1 agreement');
    if (r.lines.M2 === 'words only') addCase(r, 'M2 none: a refund in the words, no field');
    for (const p of r.payments) {
      if (p.state === 'settled') addCase(r, 'payment not an act');
      if (p.verdict === 'more' || p.verdict === 'less') addCase(r, 'paid other than the price');
      if (p.state === 'settled' && p.payeeIs[0] !== "the field's receiver" && p.payeeIs[1] !== 'one the words name') addCase(r, 'paid to someone else');
    }
  } else if (r.kind === 'Statement') { if (r.fields.settlementIs?.startsWith('a bank invoice')) addCase(r, 'settlement names a non-act'); }
  else if (r.kind === 'payment report') addCase(r, 'report: lines with no header line');
  else addCase(r, 'other: amount under a cMIP act type');
}

// ---------- 10. counts ----------
const T = records.filter((r) => r.kind === 'Terms');
const cnt = (xs, f) => { const m = {}; for (const x of xs) { const k = f(x); m[k] = (m[k] || 0) + 1; } return m; };
const paidInv = [...invoices.values()].filter((i) => i.state === 'settled');
const tiedPaid = paidInv.filter((i) => matchRows.some((r) => r.invoice === i.hash));
const tiedAny = paidInv.filter((i) => invTies.has(i.hash));
const memoAny = paidInv.filter((i) => (memoNames.get(i.hash) || []).length);
const counts = {
  read: { ...read, acts: acts.size, textActs: texts.size, wordsKnown: words.size },
  moneyActs: moneyActs.length,
  terms: T.length,
  termsWithReceiverField: T.filter((r) => r.fields.M1).length,
  receiverForms: cnt(T.filter((r) => r.fields.M1), (r) => r.fields.M1.form === 'party' ? 'party ' + r.fields.M1.position + ' (' + r.fields.M1.party.kind + ')' : r.fields.M1.form),
  termsWithAmountField: 0,
  termsWordsReadable: T.filter((r) => r.words.readable).length,
  termsWordsForm: cnt(T, (r) => r.words.readable ? r.words.form + ', ' + r.words.how : 'not readable: ' + r.words.why),
  termsPriced: PRICED.size,
  termsPricedRoots: new Set([...PRICED.values()].map((r) => r.root)).size,
  M1: cnt(T, (r) => r.lines.M1), A6: cnt(T, (r) => r.lines.A6), M2: cnt(T, (r) => r.lines.M2),
  statementsNamingSettlement: stmts.filter((s) => s.settlement).length,
  settlementIs: cnt(stmts.filter((s) => s.settlement), (s) => (invoices.has(s.settlement) ? 'a bank invoice' : acts.has(s.settlement) ? 'an act' : 'nothing held')),
  statementsWithAmountsInContent: stmts.filter((s) => s.contentAmounts.length).length,
  reports: reports.length, reportLines: cnt(reports.flatMap((r) => r.lines), (l) => l.line), reportSums: cnt(splitRows, (r) => r.sums),
  reportUnits: Object.fromEntries(unitsSeen), reportByIs: cnt(reports.flatMap((r) => r.lines.filter((l) => l.by)), (l) => (invoices.has(l.by) ? 'a bank invoice' : acts.has(l.by) ? 'an act' : 'nothing held')),
  otherCarriers: others.length, otherSpecs: cnt(others, (o) => s8(o.a.d.spec) + ' type ' + o.a.d.type),
  invoices: invoices.size, invoiceStates: cnt([...invoices.values()], (i) => i.state), invoicesPaid: paidInv.length, paidSats: paidInv.reduce((s, i) => s + (i.paid ?? 0), 0),
  paidWithMemo: paidInv.filter((i) => i.memo).length, paidMemoNamesAnId: memoAny.length,
  paidTiedToAnyTerms: tiedAny.length, paidTiedToPricedTerms: tiedPaid.length, paidCannotBeTied: paidInv.length - tiedAny.length,
  matchVerdicts: cnt(matchRows, (r) => r.verdict), matchHow: cnt(matchRows, (r) => r.how.join(' + ')), matchWhich: cnt(matchRows, (r) => r.whichVersion),
  matchPayee: cnt(matchRows.filter((r) => r.state === 'settled'), (r) => r.payeeIs.join(' / ')),
  pricedTermsWithAPayment: [...PRICED.values()].filter((r) => r.payments.some((p) => p.state === 'settled')).length,
  splitReportsTiedToASale: splitRows.filter((r) => r.salesTied.length).length,
  splitSides: cnt(splitRows, (r) => r.side), splitVsPrice: cnt(splitRows.filter((r) => r.vsPrice), (r) => r.vsPrice),
  splitPassedOnPaidExactly: splitRows.flatMap((r) => r.passed).filter((p) => p.invoice && p.invoice.state === 'settled' && p.invoice.paid === p.amount && p.invoice.payeeIsTo).length,
  splitPassedOnLines: splitRows.flatMap((r) => r.passed).length,
  splitPassedOnNoPaidInvoice: splitRows.flatMap((r) => r.passed).filter((p) => !p.invoice || p.invoice.state !== 'settled').length,
  cases: cnt(records.flatMap((r) => r.cases), (k) => k),
  prompted: cnt(records.flatMap((r) => r.prompted.map((p) => r.kind + ': ' + p.replace(/ \(.*$/, ''))), (k) => k),
};

// ---------- 11. write ----------
const red = (t) => t.replace(/https?:\/\/\S+/g, '<address>').replace(/\b\d{1,3}(\.\d{1,3}){3}(:\d+)?\b/g, '<address>').replace(/\blocalhost:\d+\b/g, '<address>').replace(/\bport\s+\d{2,5}\b/gi, 'port <n>');
const json = (x) => JSON.stringify(x, (k, v) => (v instanceof Set ? [...v] : typeof v === 'bigint' ? String(v) : typeof v === 'string' ? red(v) : v), 1);
writeFileSync(join(HERE, 'header-study-money.json'), json({
  what: "DubPay W4-H: the header study, Money's lines (M1, M2, A6) and which payments matched. One record per act in scope; counts; the payment rows. Made by header-study-money.mjs beside this file.",
  marks: 'Every count here is counted by this script. Readings of words are by pattern (field "reading": "pattern"). "prompted" lists the hosts\' prompts an act may answer, inferred from day and content.',
  sources: ['_research/feeds/', '_research/windows/*/acts/', '_research/postman/log/carried.jsonl', '_research/postman/bank-state.json', 'kit: _team/dubpay/wave-2/kit/'],
  cases: CASES, counts, payments: matchRows, splits: splitRows, records,
}) + '\n');

// The tables of the .md, between its markers.
const md = join(HERE, 'header-study-money.md');
const pct = (a, b) => (b ? Math.round((100 * a) / b) + '%' : '—');
const tbl = (head, rows) => ['| ' + head.join(' | ') + ' |', '| ' + head.map(() => '---').join(' | ') + ' |', ...rows.map((r) => '| ' + r.join(' | ') + ' |')].join('\n');
const C = counts;
const lineRows = (L) => Object.entries(C[L]).sort((a, b) => b[1] - a[1]).map(([k, v]) => [k, v, pct(v, C.terms)]);
const shortIds = (xs, n = 12) => xs.slice(0, n).map(s8).join(', ') + (xs.length > n ? `, and ${xs.length - n} more` : '');
const caseRows = Object.entries(CASES).map(([k, d]) => { const ids = records.filter((r) => r.cases.includes(k)).map((r) => r.id); return [k, ids.length, ids.length ? shortIds(ids, 6) : '—', d]; });
const pricedRows = [...PRICED.values()].sort((a, b) => (a.window || '').localeCompare(b.window || '') || a.id.localeCompare(b.id)).map((r) => {
  const paid = r.payments.filter((p) => p.state === 'settled');
  return [s8(r.id), r.window ?? '—', r.day ?? '—', r.words.prices.join(' / '), r.fields.M1 ? (r.fields.M1.paid ? s8(r.fields.M1.paid) : r.fields.M1.form) : '—', r.words.receivers.length ? r.words.receivers.map(s8).join(', ') : r.words.receiverNames.join(', ') || '—', r.lines.M1, paid.length, cnt(paid, (p) => p.verdict) && Object.entries(cnt(paid, (p) => p.verdict)).map(([k, v]) => `${k} ${v}`).join('; ') || '—', r.prompted.length ? 'prompted' : '' ];
});
const tables = [
  '### Table 1. The acts in scope (counted)',
  tbl(['What', 'Acts'], [
    ['Acts read, each once', C.read.acts], ["Money's acts (payee pointer, obligation, settlement receipt, payment claim, creditor's release, price tag)", C.moneyActs],
    ['Terms', C.terms], ['… carrying `receiver` (key 10)', C.termsWithReceiverField], ['… carrying an amount field', C.termsWithAmountField],
    ['… whose words can be read', C.termsWordsReadable], ['… whose words state a price (pattern)', C.termsPriced + ` (in ${C.termsPricedRoots} agreements)`],
    ['Statements naming a `settlement`', C.statementsNamingSettlement], ['Statements with an amount in their content', C.statementsWithAmountsInContent],
    ['Payment reports (proposal 4)', C.reports], ["Other acts carrying an amount or an invoice (players' cMIPs)", C.otherCarriers],
  ]),
  '', "### Table 2. Terms: the receiver's field, in what form (counted)",
  tbl(['`receiver` written as', 'Terms'], Object.entries(C.receiverForms).map(([k, v]) => [k, v])),
  '', '### Table 3. Terms: whose words could be read, and how (counted)',
  tbl(['Words', 'Terms'], Object.entries(C.termsWordsForm).sort((a, b) => b[1] - a[1]).map(([k, v]) => [k, v])),
  '', `### Table 4. Line by line, over the ${C.terms} Terms: fields, words, both, neither (counted; words by pattern)`,
  '**M1 `receiver`**', tbl(['Reading', 'Terms', 'Share'], lineRows('M1')),
  '', '**A6 `amount`**', tbl(['Reading', 'Terms', 'Share'], lineRows('A6')),
  '', '**M2 `refund route`**', tbl(['Reading', 'Terms', 'Share'], lineRows('M2')),
  '', '### Table 5. The other carriers (counted)',
  tbl(['What', 'Count'], [
    ["Statements' `settlement` names", Object.entries(C.settlementIs).map(([k, v]) => `${k}: ${v}`).join('; ') || '—'],
    ["Report lines, by kind", Object.entries(C.reportLines).map(([k, v]) => `${k}: ${v}`).join('; ')],
    ["Report lines' `by` names", Object.entries(C.reportByIs).map(([k, v]) => `${k}: ${v}`).join('; ')],
    ['Reports whose sums close', Object.entries(C.reportSums).map(([k, v]) => `${k}: ${v}`).join('; ')],
    ["Other carriers, by spec and type", Object.entries(C.otherSpecs).map(([k, v]) => `${k}: ${v}`).join('; ') || '—'],
  ]),
  '', '### Table 6. The bank: which payments can be tied to a price (counted)',
  tbl(['What', 'Invoices'], [
    ['Invoices made', C.invoices + ' (' + Object.entries(C.invoiceStates).map(([k, v]) => `${k} ${v}`).join(', ') + ')'],
    ['Paid', `${C.invoicesPaid} (${C.paidSats} sats)`], ['… with a description (memo)', C.paidWithMemo], ['… whose memo names an id (8 hex or more)', C.paidMemoNamesAnId],
    ['… tied to any Terms (memo, settlement or report)', C.paidTiedToAnyTerms], ['… tied to Terms whose words state a price', C.paidTiedToPricedTerms], ['… that cannot be tied to any Terms', C.paidCannotBeTied],
  ]),
  '', '### Table 7. Payments tied to a stated price (counted)',
  tbl(['Verdict', 'Payment rows (one per invoice and agreement)'], Object.entries(C.matchVerdicts).map(([k, v]) => [k, v])),
  '', tbl(['Tied by', 'Payment rows'], Object.entries(C.matchHow).map(([k, v]) => [k, v])),
  '', tbl(['Which version', 'Payment rows'], Object.entries(C.matchWhich).map(([k, v]) => [k, v])),
  '', tbl(['Paid to (settled rows)', 'Rows'], Object.entries(C.matchPayee).map(([k, v]) => [k, v])),
  '', `Priced Terms with at least one paid payment tied to them: ${C.pricedTermsWithAPayment} of ${C.termsPriced}.`,
  '', '### Table 8. Splits: the whole to the service, each share to its owner (counted)',
  tbl(['What', 'Count'], [
    ['Reports whose received payment ties to a priced sale', C.splitReportsTiedToASale], ['Reports, by who reports', Object.entries(C.splitSides).map(([k, v]) => `${k}: ${v}`).join('; ')], ['The receiving side\'s received amount, beside the sale\'s price', Object.entries(C.splitVsPrice).map(([k, v]) => `${k}: ${v}`).join('; ')],
    ['Passed-on lines', C.splitPassedOnLines], ['… whose `by` is an invoice paid exactly that amount to that `to`', C.splitPassedOnPaidExactly], ['… with no paid invoice behind them', C.splitPassedOnNoPaidInvoice],
  ]),
  '', '### Table 9. Every Terms whose words state a price (counted; prices and receivers by pattern)',
  tbl(['Terms', 'Window', 'Day', 'Price in words (sats)', 'M1 field paid', 'Receivers in words', 'M1 reading', 'Paid payments tied', 'Verdicts', 'Prompted'], pricedRows),
  '', "### Table 10. Where header draft 1 would show something false, or nothing where a line was needed (counted; the acts in the JSON)",
  tbl(['Case', 'Acts', 'First acts', 'What the header would do'], caseRows),
  '', '### Table 11. Marked "prompted" (inferred from day and content)',
  tbl(['Kind: prompt', 'Acts'], Object.entries(C.prompted).sort((a, b) => b[1] - a[1]).map(([k, v]) => [k, v])),
].join('\n');
if (existsSync(md)) {
  const s = readFileSync(md, 'utf8');
  const a = s.indexOf('<!-- tables:begin -->'), b = s.indexOf('<!-- tables:end -->');
  if (a >= 0 && b > a) writeFileSync(md, s.slice(0, a) + '<!-- tables:begin -->\n' + tables + '\n' + s.slice(b));
} else writeFileSync(join(HERE, 'header-study-money.tables.md'), tables + '\n');
console.log(json(counts));
