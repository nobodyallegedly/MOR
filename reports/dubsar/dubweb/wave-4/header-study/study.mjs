// DubWeb W4-E: the header study, one script for all three Dubs.
// Author: Nobody, allegedly. 29 November 2026. Built on drafts, not a frozen core: header draft 1
// (claude/header-section-mics-draft-kvusge, 96bd525e), Agreements draft 25 and encoding 2 as the round
// ran them (claude/agreements-clean-1-hahuwn, cdb9b747), Envelopes draft 12 and Money draft 14 (spec/ on main).
//
//   node study.mjs --research ~/Documents/mor-round-2/_research
//
// Reads every public act of _research/feeds/ through read.mjs (beside this file, copied unchanged from
// _team/dubweb/wave-3/check-cat/read.mjs): public acts only, no sealed container or private act opened, no
// key file read, no network. It also reads _research/postman/bank-state.json (the bank's invoices: payee,
// amount, memo), for the column "which payments matched", which DubPay reads. Writes study.json beside this
// file, and nothing else. No time of day, no path and no random value goes into study.json: two runs over
// the same copy give the same bytes.
//
// For every act whose words a reader can find (Terms whose body's words are held as a text, and Statements
// made within such Terms), and for each of header draft 1's 22 lines, it records: the field of the round's
// bytes that would fill the line (map.md gives the mapping and its citations), present or not; whether the
// words state it, by the rule written beside each line below (RULES); and one outcome from OUTCOMES.
//
// USED IS NOT CHECKED. A count here says what the round's acts carried and what their words say by
// pattern. It never says that a rule above the core was checked, nor that anything worked.

import { writeFileSync, readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import * as R from './read.mjs';
import { acts, stats, hx, sha, tagged, cborDecode, strings, textOf, textsBySpec, specOfText, AGREEMENTS, TEXT_MIR, IDENTITY_MIR, RESEARCH, here } from './read.mjs';

// ------------------------------------------------------------------ the round's spec hashes (test values)
const SPEC = {
  [AGREEMENTS]: 'Agreements draft 25',
  [TEXT_MIR]: 'Text',
  [IDENTITY_MIR]: 'Identity',
  [hx(sha('ENVELOPE, test value until the freeze'))]: 'Envelopes',
  [hx(sha('FINANCE, test value until the freeze'))]: 'Money',
  [hx(sha('PRODUCTION, test value until the freeze'))]: 'Development',
  [hx(sha('LAW, test value until the freeze'))]: 'Agreements (the test value before draft 25)',
  '7b65c60f7a41d380b017913f1ed5474bf516fdee0cde5035c383c71d8e3d7854': 'the report block, proposal 4',
  // Postmark's place's stand-in specification hashes, its drafts 4 and 3 (_team/dubweb/wave-2/report.md, by Postmark's and the followers' reports).
  '53b1b4be': "Postmark's place, draft 4 (a stand-in spec)", 'bc39bda6': "Postmark's place, draft 3 (a stand-in spec)",
};
const ENVELOPES = hx(sha('ENVELOPE, test value until the freeze'));
const MONEY = hx(sha('FINANCE, test value until the freeze'));
const DEVELOPMENT = hx(sha('PRODUCTION, test value until the freeze'));
const REPORT = '7b65c60f7a41d380b017913f1ed5474bf516fdee0cde5035c383c71d8e3d7854';
const s8 = (h) => String(h).slice(0, 8);
const isH = (b) => Buffer.isBuffer(b) && b.length === 32;

// ------------------------------------------------------------------ the outcomes, one per act and line
const OUTCOMES = {
  agree: 'the field is present and the words state the same value (for a list: every entry)',
  part: 'the field is present; the words state some of its entries, not all',
  disagree: 'the field is present and the words state another value (the mismatch list names the acts)',
  'field only': 'the field is present; the words do not state it',
  'words only': 'no field; the words state what the line would show',
  neither: 'no field, and the words do not state it',
  'by name only': 'the field is present; the words name it by a name, not by bytes: a header compares by fingerprint, so this cannot be compared',
  'not compared': 'the field is present; header draft 1 does not compare this line (C1; C4 in its own text, written "this text"; a Statement\'s common lines, shown and not compared)',
  'no field in the round': 'the round\'s bytes have no field for this line (map.md); the words were read all the same, and "words only" is used where they state it',
};

// ------------------------------------------------------------------ the words a reader can find
// A Terms body's `words` is a fingerprint of the words' bytes; draft 25 left open which hash (section 9,
// item 5; the kit's AGREEMENTS-FIELDS.md). Both are tried: the work hash, tagged "MOR/work", and SHA-256,
// over (a) a public text act's text, and (b) canonical CBOR words posted in hex inside a text act (the
// shower work's words, DubPay W4-H's finding).
const words = new Map(); // fingerprint -> { from, how, form, text, map }
for (const [id, x] of acts) {
  const t = textOf(x.d); if (t == null) continue;
  const b = Buffer.from(t, 'utf8');
  for (const [h, how] of [[hx(tagged('MOR/work', b)), 'work hash of a text act'], [hx(sha(b)), 'SHA-256 of a text act']])
    if (!words.has(h)) words.set(h, { from: id, how, form: 'text', text: t });
  for (const m of t.matchAll(/[0-9a-f]{80,}/g)) {
    if (m[0].length % 2) continue;
    const bb = Buffer.from(m[0], 'hex'); let v; try { v = cborDecode(bb); } catch { continue; }
    if (!(v instanceof Map)) continue;
    for (const [h, how] of [[hx(tagged('MOR/work', bb)), 'work hash of CBOR words posted in hex'], [hx(sha(bb)), 'SHA-256 of CBOR words posted in hex']])
      if (!words.has(h)) words.set(h, { from: id, how, form: 'cbor', text: strings(v).join('\n'), map: v });
  }
}

// ------------------------------------------------------------------ what a hex token in the words names
const identities = new Set(); for (const x of acts.values()) identities.add(x.d.signer);
const TOKEN = /(?<![0-9a-f])[0-9a-f]{8,64}(?![0-9a-f])/g;
const tokensOf = (t) => [...new Set(t.toLowerCase().match(TOKEN) ?? [])];
/** How the words name the hash h: 'full' (all 64), 'prefix' (a token of 8 or more that h starts with), or null. */
function names(toks, h) { if (!h) return null; let p = null; for (const k of toks) { if (k === h) return 'full'; if (k.length >= 8 && h.startsWith(k)) p = 'prefix'; } return p; }
const sentences = (t) => t.replace(/\n+/g, ' ').split(/(?<=[.!?;])\s+/);
const idsIn = (s, set) => { const out = new Set(); for (const k of tokensOf(s)) for (const h of set) if (h === k || (k.length >= 8 && h.startsWith(k))) out.add(h); return out; };

// ------------------------------------------------------------------ cMIPs: spec hash -> texts, titles
// In the round a cMIP is a text act; its spec hash is the hosts' kit's {0: kind 0, 1: creator, 9: text}
// (read.mjs, specHash). A socket may also name a text act by its act id. Anything else is not reachable.
const titleOf = (t) => { const l = t.split('\n')[0].replace(/^#+\s*/, '').trim(); return l.length > 90 ? l.slice(0, 90) + '…' : l; };
const stemOf = (title) => title.toLowerCase().replace(/^cmip:?\s*/, '').replace(/[,(].*$/, '').replace(/\bdraft\s*\d+\b/g, '').replace(/\s+/g, ' ').trim();
function cmipOf(h) {
  if (textsBySpec.has(h)) { const tid = textsBySpec.get(h)[0]; const t = textOf(acts.get(tid).d); return { h, reach: 'spec hash of a text act', text: tid, title: titleOf(t), stem: stemOf(titleOf(t)), body: t }; }
  const a = acts.get(h); const t = a && textOf(a.d);
  if (t != null) return { h, reach: 'act id of a text act', text: h, title: titleOf(t), stem: stemOf(titleOf(t)), body: t };
  return { h, reach: 'not reachable by bytes in the copy', text: null, title: null, stem: null, body: null };
}
const CMIPS = new Map(); const cm = (h) => { if (!CMIPS.has(h)) CMIPS.set(h, cmipOf(h)); return CMIPS.get(h); };
// Every reachable cMIP's stem, to read a name in the words (a stem of five letters or more only).
const STEMS = new Map(); // stem -> Set(spec hashes or text act ids)
for (const [h, ids] of textsBySpec) { const st = stemOf(titleOf(textOf(acts.get(ids[0]).d))); if (st.length >= 5 && /^cmip/i.test(titleOf(textOf(acts.get(ids[0]).d)))) { if (!STEMS.has(st)) STEMS.set(st, new Set()); STEMS.get(st).add(h); } }

// ------------------------------------------------------------------ RULES: how the words state each line
// Each rule is applied to the words' text (for CBOR words, every text string in the map, joined). Every
// rule is DubWeb's, by pattern; the reading of each act is in study.json, so it can be checked by hand.
const P = {
  AUTH: /(signed by|written by|authored by|offered by|wrote|\bauthor\b|, by [0-9a-f]{8})/i,
  TERMS: /\bterms\b/i,
  V1: /\b(audio|video|image|photo|picture|pdf|film|song|track|instrumental|mp3|wav|flac|png|jpe?g|media)\b/i,
  V2: /\bwork\b[^.]{0,40}?\b(act|hash)\s+[0-9a-f]{8}/i,
  V3: /\b\d[\d,.]*\s*(bytes|kb|mb|gb|kib|mib)\b/i,
  V4: /\b(sealed|locked|encrypted|in the clear|publicly)\b/i,
  V5: /\b(content key|media key|the key to|unlock|decrypt)\b/i,
  PARTY: /\b(part(y|ies)|between)\b/i,
  ROLE: /\b(anyone|any buyer|whoever|any (one|identity|member|listener|reader)|a buyer|each buyer|every buyer)\b/i,
  A2: /\b(on behalf of|in the name of|as (its|their|an?) agent|signs? for (the|an?) agreement)\b/i,
  A3: /\b(end(s|ed|ing)?|until|expir\w*|terminat\w*|cancel\w*|no longer in force|lasts?|close[sd]?)\b/i,
  A4: /\b(clock|deadline|by the end of day|day \d|utc|cet|europe\/zurich|\d{1,2}:\d{2}|block height|within (the same|one|two|\d+) (window|day|hour)s?)\b/i,
  A5: /\b(bake|envelope)\b/i,
  A7: /\b(place|keeper|kept (by|at)|postmark|anchor\w*)\b/i,
  TASK: /\b(K[1-9]|task\s*[1-9]?|socket)\b/,
  FEE: /\bfees?\b/i,
  // DubPay's patterns (header-study-money.mjs, W4-H, section 4), ported for M1, M2 and A6; DubPay reads them.
  PRICE: [/\bprice[^.:]*?:\s*([\d][\d,']*)\s*sats?\b/i, /\bprice[^.]*?\bis\s*([\d][\d,']*)\s*sats?\b/i, /\bfor\s+([\d][\d,']*)\s*sats?\b/i,
    /\b([\d][\d,']*)\s*sats?\s+(?:a|per)\s+\w+/i, /\bpay(?:s|ing)?\s+([\d][\d,']*)\s*sats?\b/i, /^\s*([\d][\d,']*)\s*sats?\b/i, /:\s*([\d][\d,']*)\s*sats?\b/i],
  RECEIVE: /(receiv|paid to|pays? (?:it )?to|goes to|the rest to|is paid|payee|seller|pays my own|paid to me)/i,
  PRONOUN: /(paid to me\b|pays my own account|to me, the receiver|is paid to me|paid to the invoice I post)/i,
  REFUND: /\brefund/i,
};
const RULES = {
  C1: 'Not compared (header draft 1, C1: the block\'s `act` line "is not itself compared"). The words cannot name their own act, whose id is computed over them.',
  C2: 'States it: the words name the signer\'s identity hash (all 64 hex, or a token of 8 hex or more it starts with). Disagree: they do not, and a sentence matching AUTH (signed by, written by, authored by, offered by, wrote, author, ", by <hex>") names another identity.',
  C3: 'States it: the words call themselves Terms (TERMS). No pattern is written for words that call the act something else, so C3 can only agree or be left out.',
  C4: 'Not compared: in its own text the line is written "this text". Recorded: which fingerprint of the words reached the text (work hash or SHA-256; text or CBOR words in hex).',
  C5: 'Field entries: relies_on (key 5) and envelope_at (key 12), less the words\' own text act (shown "this text"). States an entry: the words name its act id (full or a prefix token). Words only: no entry, and the words name a held act (not an identity, not the words\' own text). Flag "words name acts the field leaves out": a held act named in the words that no entry names. replaces (key 0) is counted beside, never as C5.',
  V1: 'No field in the round (no bake is held). Words only: V1 (a media kind: audio, video, image, song, track, instrumental, pdf, media...).',
  V2: 'No field in the round. Words only: V2 (the words name a work by an act or a hash). Recorded: whether the named work is a held text act.',
  V3: 'No field in the round. Words only: V3 (a size in bytes, KB, MB...).',
  V4: 'No field in the round. Words only: V4 (sealed, locked, encrypted, in the clear, publicly).',
  V5: 'No field in the round (no public key delivery is held). Words only: V5 (content key, media key, the key to, unlock, decrypt).',
  M1: 'Field: Terms key 10 `receiver`, [0, position] read through parties, or [2, root]. Words: identities named in a sentence matching RECEIVE, and the signer where PRONOUN matches (DubPay W4-H\'s rule). Agree: the field\'s identity or root is the one the words name; part: one of several; disagree: not among them; field only; words only.',
  M2: 'No field in the round (no Money act is held). Words only: REFUND.',
  A1: 'Field: Terms key 2 `parties`. States an entry: a signer\'s or agreement\'s hash named in the words (full or prefix); a role stated where ROLE matches. Disagree: no entry stated, and a sentence matching PARTY names an identity that is not a party. Flag "words name a party the field does not" in every case.',
  A2: 'Terms carry no `for`; no Statement carries key 4 `for`. Words only: A2 (on behalf of, in the name of, as agent, signs for an agreement).',
  A3: 'Field: Terms key 13 `condition` (K4); the line, carried always on Terms, shows "conditions exist under" the cMIP or "empty". Agree: the field present and an ending stated (A3); field only; words only (the line would show "empty" beside words stating an ending); neither.',
  A4: 'Field: Terms key 9 `clock` (never written in the round). Words only: A4 (a clock, a deadline, a day, a time of day, within a window).',
  A5: 'Field: Terms key 11 `envelope` (never written in the round). Words only: A5 (bake, envelope).',
  A7: 'Field: Terms key 8 `place`, draft 25\'s place, which draft 26 made the keeper (encoding 3, its opening). Agree: the words name the place\'s identifier (full or prefix); by name only: A7 matches but the identifier is not named; words only; neither.',
  A6: 'No field in the round (encoding 2 has no amount; draft 26 none yet, encoding 3 item 21). Words only: a price by PRICE, in a sentence that names sats and buying (DubPay W4-H\'s rule).',
  D1: 'Per cMIP the act names in a field with a D1 place in draft 1 (Terms: body K1 key 4, in_force K2 key 6, powers\' rules K3 key 7, condition K4 key 13, role spots K5 in key 2; a Statement: a K7 kind, key 2). Agree: the words name its spec hash or its text\'s act id (full or prefix). By name only: the words carry its title\'s stem (five letters or more). Disagree: neither, and the words name, by bytes, another draft of a cMIP with the same stem. Field only: none of these. Words only: the words name by bytes a held cMIP no field names. control (K6, key 14) and data (K8, key 16) have no D1 place in draft 1: counted beside.',
  D3: 'No field in the round (a cMIP\'s spec content is {0: kind, 1: creator, 9: text}: no Development field 2). Words only: TASK in the Terms\' words. Beside it: whether the cMIP\'s own text states a task (TASK), which a tool could not read as a field.',
  D4: 'No field in the round (no Development field 7). Words only: FEE in the Terms\' words. Beside it: whether the cMIP\'s own text names a fee (FEE).',
};
const LINES = ['C1', 'C2', 'C3', 'C4', 'C5', 'V1', 'V2', 'V3', 'V4', 'V5', 'M1', 'M2', 'A1', 'A2', 'A3', 'A4', 'A5', 'A6', 'A7', 'D1', 'D3', 'D4'];
const OWNER = { C1: 'DubWeb', C2: 'DubWeb', C3: 'DubWeb', C4: 'DubWeb', C5: 'DubWeb', V1: 'DubWeb', V2: 'DubWeb', V3: 'DubWeb', V4: 'DubWeb', V5: 'DubWeb', D1: 'DubWeb', D3: 'DubWeb', D4: 'DubWeb',
  M1: 'DubPay', M2: 'DubPay', A6: 'DubPay', A1: 'DubLaw', A2: 'DubLaw', A3: 'DubLaw', A4: 'DubLaw', A5: 'DubLaw', A7: 'DubLaw' };

// ------------------------------------------------------------------ reading prices and receivers (DubPay's)
const num = (s) => Number(String(s).replace(/[,']/g, ''));
function readMoney(t, signer) {
  const out = { prices: new Set(), receivers: new Set(), refund: false };
  for (const s of sentences(t)) {
    if (/\bsats?\b/i.test(s) && /(price|buy|for \d|pays? |paid|sats? (a|per) |costs?)/i.test(s) && !/(prize|bount|budget|cap\b|at most|limit|held)/i.test(s) && !(/\b(fee|fixed|share|parts?)\b|%/i.test(s) && !/\bprice\b/i.test(s)))
      for (const re of P.PRICE) { const m = s.match(re); if (m) { out.prices.add(num(m[1])); break; } }
    if (P.RECEIVE.test(s)) { for (const h of idsIn(s, identities)) out.receivers.add(h); for (const h of idsIn(s, ROOTS)) out.receivers.add(h); if (P.PRONOUN.test(s)) out.receivers.add(signer); }
    if (P.REFUND.test(s)) out.refund = true;
  }
  return out;
}

// ------------------------------------------------------------------ the acts
const isTerms = (x) => x.d.spec === AGREEMENTS && x.d.type === 0;
const isStmt = (x) => x.d.spec === AGREEMENTS && x.d.type === 1;
const ROOTS = new Set(); for (const [id, x] of acts) if (isTerms(x)) ROOTS.add(x.d.payload.has(1) ? hx(x.d.payload.get(1)) : id);
const party = (p) => !Array.isArray(p) ? { kind: 'other' } : p[0] === 0 ? { kind: 'signer', id: hx(p[1]) } : p[0] === 2 ? { kind: 'agreement', id: hx(p[1]) } : { kind: 'role', spot: p[1] instanceof Map && Array.isArray(p[1].get(2)) && isH(p[1].get(2)[0]) ? hx(p[1].get(2)[0]) : null };
const sock = (s) => (Array.isArray(s) && isH(s[0]) ? hx(s[0]) : null);

const records = [];
const scope = { terms: 0, termsWithWords: 0, termsWordsNotFound: [], statements: 0, statementsInScope: 0, statementsOut: {}, outOfScope: {} };
const wordsHow = {};
const termsWords = new Map(); // terms id -> { w, toks }

for (const [id, x] of [...acts].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
  if (!isTerms(x)) continue;
  scope.terms++;
  const p = x.d.payload; const body = p.get(4);
  const w = Array.isArray(body) && isH(body[0]) ? words.get(hx(body[0])) : null;
  if (!w) { scope.termsWordsNotFound.push(s8(id)); continue; }
  scope.termsWithWords++; wordsHow[w.how] = (wordsHow[w.how] || 0) + 1;
  const t = w.text; const toks = tokensOf(t); termsWords.set(id, { w, toks });
  const L = {}; const ev = {};
  const signer = x.d.signer;
  // C1
  L.C1 = 'not compared';
  // C2
  if (names(toks, signer)) L.C2 = 'agree';
  else { const other = new Set(); for (const s of sentences(t)) if (P.AUTH.test(s)) for (const h of idsIn(s, identities)) if (h !== signer) other.add(h); L.C2 = other.size ? 'disagree' : 'field only'; if (other.size) ev.C2 = { wordsName: [...other].map(s8).sort() }; }
  // C3
  L.C3 = P.TERMS.test(t) ? 'agree' : 'field only';
  // C4
  L.C4 = 'not compared'; ev.C4 = { reached: w.how, text: s8(w.from) };
  // C5
  const entries = []; if (Array.isArray(p.get(5))) for (const e of p.get(5)) if (isH(e)) entries.push(hx(e)); if (isH(p.get(12))) entries.push(hx(p.get(12)));
  const ent = [...new Set(entries)].filter((h) => h !== w.from);
  const heldNamed = new Set(); for (const k of toks) for (const h of acts.keys()) if ((h === k || (k.length >= 8 && h.startsWith(k))) && h !== w.from && h !== id && !identities.has(h)) heldNamed.add(h);
  const leftOut = [...heldNamed].filter((h) => !ent.includes(h));
  if (ent.length) { const n = ent.filter((h) => names(toks, h)).length; L.C5 = n === ent.length ? 'agree' : n ? 'part' : 'field only'; }
  else if (entries.length) L.C5 = 'not compared';
  else L.C5 = heldNamed.size ? 'words only' : 'neither';
  ev.C5 = { entries: ent.map(s8), onlyThisText: !ent.length && entries.length > 0, replaces: isH(p.get(0)) ? s8(hx(p.get(0))) : null, wordsNameActsTheFieldLeavesOut: leftOut.map(s8).sort() };
  // V1 to V5
  for (const v of ['V1', 'V2', 'V3', 'V4', 'V5']) L[v] = P[v].test(t) ? 'words only' : 'neither';
  if (L.V2 === 'words only') { const m = t.match(/\bwork\b[^.]{0,40}?\b(?:act|hash)\s+([0-9a-f]{8,64})/i); const named = m && [...acts.keys()].find((h) => h.startsWith(m[1])); ev.V2 = { named: m ? s8(m[1]) : null, isAHeldTextAct: !!(named && textOf(acts.get(named).d) != null) }; }
  // M1, M2, A6
  const money = readMoney(t, signer);
  const parties = (p.get(2) ?? []).map(party);
  let m1f = null; const r = p.get(10);
  if (Array.isArray(r)) m1f = r[0] === 0 ? (parties[Number(r[1])]?.id ?? null) : r[0] === 2 && isH(r[1]) ? hx(r[1]) : null;
  const wr = [...money.receivers];
  if (Array.isArray(r)) L.M1 = !wr.length ? 'field only' : m1f && wr.length === 1 && wr[0] === m1f ? 'agree' : m1f && wr.includes(m1f) ? 'part' : 'disagree';
  else L.M1 = wr.length ? 'words only' : 'neither';
  ev.M1 = { field: Array.isArray(r) ? (r[0] === 0 ? 'party ' + r[1] + (m1f ? ' ' + s8(m1f) : ' (a role or beyond the list)') : 'agreement ' + (m1f ? s8(m1f) : '?')) : null, words: wr.map(s8).sort() };
  L.M2 = money.refund ? 'words only' : 'neither';
  L.A6 = money.prices.size ? 'words only' : 'neither'; ev.A6 = { pricesInWords: [...money.prices].sort((a, b) => a - b) };
  // A1
  const stated = parties.map((q) => (q.kind === 'role' ? P.ROLE.test(t) : names(toks, q.id) != null));
  const pids = new Set(parties.filter((q) => q.id).map((q) => q.id));
  const notParty = new Set(); for (const s of sentences(t)) if (P.PARTY.test(s)) for (const h of idsIn(s, identities)) if (!pids.has(h)) notParty.add(h);
  const nst = stated.filter(Boolean).length;
  L.A1 = !parties.length ? 'neither' : nst === parties.length ? 'agree' : nst ? 'part' : notParty.size ? 'disagree' : 'field only';
  ev.A1 = { parties: parties.map((q) => q.kind + (q.id ? ' ' + s8(q.id) : '')), stated, wordsNameAPartyTheFieldDoesNot: [...notParty].map(s8).sort() };
  // A2
  L.A2 = P.A2.test(t) ? 'words only' : 'neither';
  // A3
  const cond = sock(p.get(13)); const endW = P.A3.test(t);
  L.A3 = cond ? (endW ? 'agree' : 'field only') : endW ? 'words only' : 'neither';
  // A4, A5
  L.A4 = isH(p.get(9)) ? (P.A4.test(t) ? 'agree' : 'field only') : P.A4.test(t) ? 'words only' : 'neither';
  L.A5 = isH(p.get(11)) ? (names(toks, hx(p.get(11))) ? 'agree' : 'field only') : P.A5.test(t) ? 'words only' : 'neither';
  // A7
  const place = isH(p.get(8)) ? hx(p.get(8)) : null;
  L.A7 = place ? (names(toks, place) ? 'agree' : P.A7.test(t) ? 'by name only' : 'field only') : P.A7.test(t) ? 'words only' : 'neither';
  if (place) ev.A7 = { place: s8(place) };
  // D group
  const fields = [];
  if (Array.isArray(body)) fields.push(['body (K1)', sock(body[1])]);
  fields.push(['in_force (K2)', sock(p.get(6))]);
  for (const pw of p.get(7) ?? []) { fields.push(['powers rule (K3)', Array.isArray(pw) ? sock(pw[1]) : null]); if (Array.isArray(pw) && isH(pw[0])) fields.push(['powers kind (K7)', hx(pw[0])]); }
  fields.push(['condition (K4)', sock(p.get(13))]);
  parties.forEach((q, i) => { if (q.kind === 'role') fields.push(['party ' + i + ' spot (K5)', q.spot]); });
  const beside = [['control (K6), no D1 place', sock(p.get(14))], ['data (K8), no D1 place', sock(p.get(16))]].filter((f) => f[1]);
  const D = []; const named = new Set();
  for (const [f, h, place] of [...fields.filter((f) => f[1]).map((f) => [...f, true]), ...beside.map((f) => [...f, false])]) {
    const c = cm(h); named.add(h); if (c.text) named.add(c.text);
    let o;
    if (names(toks, h) || (c.text && names(toks, c.text))) o = 'agree';
    else if (c.stem && c.stem.length >= 5 && t.toLowerCase().includes(c.stem)) o = 'by name only';
    else { const others = c.stem ? [...(STEMS.get(c.stem) ?? [])].filter((g) => g !== h && (names(toks, g) || textsBySpec.get(g)?.some((tid) => names(toks, tid)))) : []; o = others.length ? 'disagree' : 'field only'; if (others.length) ev.D1disagree = { ...(ev.D1disagree ?? {}), [f]: { field: s8(h), wordsName: others.map(s8) } }; }
    D.push({ field: f, d1Place: place, cmip: s8(h), reach: c.reach, title: c.title, line: o, textStatesTask: c.body ? P.TASK.test(c.body) : null, textNamesFee: c.body ? P.FEE.test(c.body) : null });
  }
  const wOnly = []; for (const [h] of textsBySpec) if (!named.has(h) && (names(toks, h) || textsBySpec.get(h).some((tid) => names(toks, tid)))) { const tt = titleOf(textOf(acts.get(textsBySpec.get(h)[0]).d)); if (/^cmip/i.test(tt)) wOnly.push(s8(h)); }
  const dl = D.filter((d) => d.d1Place).map((d) => d.line);
  L.D1 = !dl.length ? (wOnly.length ? 'words only' : 'neither') : dl.includes('disagree') ? 'disagree' : dl.every((o) => o === 'agree') ? 'agree' : dl.some((o) => o === 'agree') ? 'part' : dl.every((o) => o === 'by name only') ? 'by name only' : dl.some((o) => o === 'by name only') ? 'part' : 'field only';
  ev.D1 = { ...(ev.D1 ?? {}), cmips: D, wordsOnly: wOnly.sort() };
  L.D3 = P.TASK.test(t) ? 'words only' : 'neither';
  L.D4 = P.FEE.test(t) ? 'words only' : 'neither';
  records.push({ id: s8(id), kind: 'Terms', signer: s8(signer), words: s8(w.from), lines: L, evidence: ev });
}

// Statements: made within Terms whose words are found. By header draft 1 (Blocks; the lead's answer 8), a
// Statement made after the text has no block of its own: its common lines are shown, not compared; its other
// lines are compared with the Terms' block. Its only other lines are A2 (`for`, key 4: never written) and D1
// (a K7 kind), which is compared here with the Terms' words.
for (const [id, x] of [...acts].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
  if (!isStmt(x)) continue;
  scope.statements++;
  const p = x.d.payload; const terms = isH(p.get(1)) ? hx(p.get(1)) : null;
  const tw = terms && termsWords.get(terms);
  if (!tw) { const k = !terms ? 'no terms field' : !acts.has(terms) ? 'its Terms are not a public act in the feeds' : 'its Terms\' words are not found'; scope.statementsOut[k] = (scope.statementsOut[k] || 0) + 1; continue; }
  scope.statementsInScope++;
  const k = p.get(2); const kindName = typeof k === 'number' ? ['assent', 'counter_signature', 'contest', 'resolve'][k] ?? 'kind ' + k : Array.isArray(k) && isH(k[0]) ? 'under ' + s8(hx(k[0])) : 'other';
  const L = {}; for (const l of LINES) L[l] = 'not carried';
  for (const l of ['C1', 'C2', 'C3', 'C4']) L[l] = 'not compared';
  const c5 = [1, 8, 9, 10, 11].some((n) => p.has(n)); L.C5 = c5 ? 'not compared' : 'neither';
  L.A2 = p.has(4) ? 'field only' : 'neither';
  const ev = { kind: kindName, terms: s8(terms), settlement: isH(p.get(9)) ? s8(hx(p.get(9))) : null };
  if (Array.isArray(k) && isH(k[0])) {
    const h = hx(k[0]); const c = cm(h); const { toks, w } = tw;
    L.D1 = names(toks, h) || (c.text && names(toks, c.text)) ? 'agree' : c.stem && c.stem.length >= 5 && w.text.toLowerCase().includes(c.stem) ? 'by name only' : 'field only';
    ev.D1 = { cmip: s8(h), reach: c.reach, title: c.title };
  }
  records.push({ id: s8(id), kind: 'Statement', signer: s8(x.d.signer), words: s8(tw.w.from), lines: L, evidence: ev });
}

// Acts with no route to a text in header draft 1, or whose route reaches none in the copy (counted only).
for (const x of acts.values()) {
  if (isTerms(x) || isStmt(x)) continue;
  const name = SPEC[x.d.spec] ?? SPEC[s8(x.d.spec)] ?? (textsBySpec.has(x.d.spec) ? 'a players\' cMIP act type' : 'another spec, ' + s8(x.d.spec) + '…');
  const k = name + ', type ' + x.d.type;
  scope.outOfScope[k] = (scope.outOfScope[k] || 0) + 1;
}

// ------------------------------------------------------------------ fields over every public act (not only those in scope)
const T = [...acts.values()].filter(isTerms), S = [...acts.values()].filter(isStmt);
const has = (xs, k) => xs.filter((x) => x.d.payload.has(k)).length;
const fieldsEverywhere = {
  'Terms (all public)': T.length,
  'Terms key 0 replaces': has(T, 0), 'Terms key 2 parties': has(T, 2), 'Terms key 4 body': has(T, 4), 'Terms key 5 relies_on': has(T, 5), 'Terms key 6 in_force (K2)': has(T, 6),
  'Terms key 7 powers (K3)': has(T, 7), 'Terms key 8 place': has(T, 8), 'Terms key 9 clock': has(T, 9), 'Terms key 10 receiver': has(T, 10), 'Terms key 11 envelope': has(T, 11),
  'Terms key 12 envelope_at': has(T, 12), 'Terms key 13 condition (K4)': has(T, 13), 'Terms key 14 control (K6)': has(T, 14), 'Terms key 15 calls': has(T, 15), 'Terms key 16 data (K8)': has(T, 16), 'Terms key 3 authors': has(T, 3), 'Terms key 17 resolves': has(T, 17),
  'Terms naming a party by role (K5)': T.filter((x) => (x.d.payload.get(2) ?? []).some((q) => Array.isArray(q) && q[0] === 1)).length,
  'Statements (all public)': S.length, 'Statement key 3 content': has(S, 3), 'Statement key 4 for': has(S, 4), 'Statement key 8 relies_on': has(S, 8), 'Statement key 9 settlement': has(S, 9),
  'Statement key 0 agreement': has(S, 0), 'Statement key 10 resolves': has(S, 10), 'Statement key 11 continues': has(S, 11), 'Statements of a K7 kind': S.filter((x) => Array.isArray(x.d.payload.get(2))).length,
  'Envelopes bakes (type 0)': [...acts.values()].filter((x) => x.d.spec === ENVELOPES && x.d.type === 0).length,
  'Envelopes public key deliveries (type 1)': [...acts.values()].filter((x) => x.d.spec === ENVELOPES && x.d.type === 1).length,
  'Money acts (any type)': [...acts.values()].filter((x) => x.d.spec === MONEY).length,
  'Development acts (any type)': [...acts.values()].filter((x) => x.d.spec === DEVELOPMENT).length,
  'acts under a players\' cMIP act type (D1 by spec)': [...acts.values()].filter((x) => textsBySpec.has(x.d.spec)).length,
};

// ------------------------------------------------------------------ counts, line by line
const cnt = (xs) => { const m = {}; for (const x of xs) m[x] = (m[x] || 0) + 1; return Object.fromEntries(Object.entries(m).sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))); };
const TR = records.filter((r) => r.kind === 'Terms'), SR = records.filter((r) => r.kind === 'Statement');
const fieldInRound = { V1: false, V2: false, V3: false, V4: false, V5: false, M2: false, A2: false, A4: false, A5: false, A6: false, D3: false, D4: false };
const lineCounts = {};
for (const l of LINES) {
  const t = cnt(TR.map((r) => r.lines[l])); const s = cnt(SR.map((r) => r.lines[l]).filter((o) => o !== 'not carried'));
  const allRecs = records.filter((r) => r.lines[l] !== 'not carried');
  const present = allRecs.filter((r) => !['words only', 'neither'].includes(r.lines[l])).length;
  const stated = allRecs.filter((r) => ['agree', 'part', 'disagree', 'words only', 'by name only'].includes(r.lines[l])).length;
  lineCounts[l] = { reads: OWNER[l], fieldInTheRound: fieldInRound[l] ?? true, terms: t, statements: s,
    summary: { acts: allRecs.length, fieldPresent: present, wordsState: stated, agree: allRecs.filter((r) => r.lines[l] === 'agree').length, part: allRecs.filter((r) => r.lines[l] === 'part').length, disagree: allRecs.filter((r) => r.lines[l] === 'disagree').length, notCompared: allRecs.filter((r) => r.lines[l] === 'not compared').length } };
}
// D1 per cMIP named, and D3/D4 beside
const dEntries = TR.flatMap((r) => r.evidence.D1.cmips.map((d) => ({ ...d, act: r.id })));
const sK7 = SR.filter((r) => r.evidence.D1);
const D = {
  entriesWithAD1Place: dEntries.filter((d) => d.d1Place).length,
  entriesWithNoD1Place: dEntries.filter((d) => !d.d1Place).length,
  byField: cnt(dEntries.map((d) => d.field.replace(/^party \d+ /, 'party '))),
  byOutcome: cnt(dEntries.filter((d) => d.d1Place).map((d) => d.line)),
  byOutcomeNoD1Place: cnt(dEntries.filter((d) => !d.d1Place).map((d) => d.line)),
  reach: cnt(dEntries.map((d) => d.reach)),
  notReachable: cnt(dEntries.filter((d) => d.reach.startsWith('not')).map((d) => d.cmip)),
  k7Statements: { count: sK7.length, outcome: cnt(sK7.map((r) => r.lines.D1)), reach: cnt(sK7.map((r) => r.evidence.D1.reach)) },
  cmipTextStatesATask: cnt(dEntries.filter((d) => d.textStatesTask !== null).map((d) => String(d.textStatesTask))),
  cmipTextNamesAFee: cnt(dEntries.filter((d) => d.textNamesFee !== null).map((d) => String(d.textNamesFee))),
  byCmip: Object.fromEntries(Object.entries(cnt(dEntries.map((d) => d.cmip))).map(([k]) => { const e = dEntries.filter((d) => d.cmip === k); return [k, { title: e[0].title, reach: e[0].reach, fields: cnt(e.map((d) => d.field.replace(/^party \d+ /, 'party '))), outcomes: cnt(e.map((d) => d.line)) }]; })),
};
const V2 = cnt(TR.filter((r) => r.evidence.V2).map((r) => (r.evidence.V2.isAHeldTextAct ? 'the work named is a held text act' : 'the work named is not a held text act')));
const C4how = cnt(TR.map((r) => r.evidence.C4.reached));
const C5beside = { termsWithReplaces: TR.filter((r) => r.evidence.C5.replaces).length, relyOnlyOnTheirOwnText: TR.filter((r) => r.evidence.C5.onlyThisText).length, wordsNameActsTheFieldLeavesOut: TR.filter((r) => r.evidence.C5.wordsNameActsTheFieldLeavesOut.length).length };

// ------------------------------------------------------------------ mismatches: every act, by its first eight characters
const mism = {};
for (const l of LINES) { const ids = records.filter((r) => r.lines[l] === 'disagree').map((r) => r.id); if (ids.length) mism[l + ' disagree'] = ids; }
mism['C5 words name acts the field leaves out'] = TR.filter((r) => r.evidence.C5.wordsNameActsTheFieldLeavesOut.length).map((r) => r.id);
mism['A1 words name a party the field does not'] = TR.filter((r) => r.evidence.A1.wordsNameAPartyTheFieldDoesNot.length).map((r) => r.id);
mism['M1 part (the field names one of several the words name)'] = TR.filter((r) => r.lines.M1 === 'part').map((r) => r.id);
mism['D1 by name only'] = records.filter((r) => r.lines.D1 === 'by name only').map((r) => r.id);
mism['D1 cMIP not reachable by bytes'] = [...new Set(dEntries.filter((d) => d.reach.startsWith('not')).map((d) => d.act))];
mism['A7 by name only'] = TR.filter((r) => r.lines.A7 === 'by name only').map((r) => r.id);
mism['C4 words reached by SHA-256, not the work hash'] = TR.filter((r) => r.evidence.C4.reached.startsWith('SHA-256')).map((r) => r.id);
for (const k of Object.keys(mism)) { mism[k] = [...new Set(mism[k])].sort(); if (!mism[k].length) delete mism[k]; }

// ------------------------------------------------------------------ payments (DubPay's column; counts only)
// A paid bank invoice is tied to Terms in scope when its memo (BOLT 11 tag d) names, by 8 hex or more, the
// Terms' act id or its root. Matched: the paid amount is one of the prices the Terms' words state.
const CH = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l';
function memoOf(req) {
  const s = String(req).toLowerCase(), i = s.lastIndexOf('1'); const d = [...s.slice(i + 1, -6)].map((c) => CH.indexOf(c));
  for (let q = 7; q + 3 <= d.length;) { const t = d[q], len = d[q + 1] * 32 + d[q + 2], data = d.slice(q + 3, q + 3 + len); q += 3 + len;
    if (CH[t] === 'd') { let bits = 0, acc = 0; const out = []; for (const v of data) { acc = ((acc << 5) | v) & 0xffffff; bits += 5; if (bits >= 8) { bits -= 8; out.push((acc >> bits) & 255); } } return Buffer.from(out).toString('utf8'); } }
  return null;
}
const payments = { invoicesPaid: 0, tiedToTermsInScope: 0, verdicts: {}, rows: [] };
const bankFile = join(RESEARCH, 'postman', 'bank-state.json');
if (existsSync(bankFile)) {
  const bank = JSON.parse(readFileSync(bankFile, 'utf8'));
  const idx = []; for (const r of TR) { const full = [...acts.keys()].find((h) => h.startsWith(r.id)); const x = acts.get(full); idx.push({ r, keys: [full, x.d.payload.has(1) ? hx(x.d.payload.get(1)) : full] }); }
  for (const [hash, v] of Object.entries(bank.invoices).sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
    if (v.state !== 'settled') continue; payments.invoicesPaid++;
    const memo = memoOf(v.request) ?? ''; const toks = tokensOf(memo);
    const tied = idx.filter(({ keys }) => keys.some((k) => names(toks, k)));
    if (!tied.length) continue; payments.tiedToTermsInScope++;
    const paid = Number(v.paid ?? v.amount); const prices = [...new Set(tied.flatMap(({ r }) => r.evidence.A6.pricesInWords))];
    const verdict = !prices.length ? 'the words state no price' : prices.includes(paid) ? 'the price' : paid > Math.max(...prices) ? 'more than the price' : paid < Math.min(...prices) ? 'less than the price' : 'between the prices';
    const m1 = tied.map(({ r }) => r.evidence.M1.field).filter(Boolean);
    payments.verdicts[verdict] = (payments.verdicts[verdict] || 0) + 1;
    payments.rows.push({ invoice: s8(hash), terms: tied.map(({ r }) => r.id).sort(), paid, prices: prices.sort((a, b) => a - b), verdict, payeeIsTheReceiverField: m1.length ? tied.some(({ r }) => r.evidence.M1.field?.endsWith(s8(v.identity))) : null });
  }
  payments.verdicts = cnt(Object.entries(payments.verdicts).flatMap(([k, n]) => Array(n).fill(k)));
}

// ------------------------------------------------------------------ the catalogue's losses, looked up (DubWeb's reading in study-web.md)
// The ids are those _team/dubweb/wave-3/catalogue-v2/catalogue-web.md gives, by their first eight characters.
// For each, the acts the loss happened in: computed where the catalogue gives a rule (by spec hash, by root),
// listed where it gives the acts (the eight reports, named in b13da202's own words).
const kindOf = (x) => (SPEC[x.d.spec] ?? SPEC[s8(x.d.spec)] ?? (textsBySpec.has(x.d.spec) ? "a players' cMIP act type" : 'another spec')) + ', type ' + x.d.type;
const actsNaming = (h) => [...acts].filter(([, y]) => (isTerms(y) || isStmt(y)) && R.hashesIn(y.d.payload, []).includes(h)).map(([k]) => k);
const full = (pre) => [...acts.keys()].filter((h) => h.startsWith(pre));
const LOSSES = [
  { what: 'public flow draft 7 went out from the wrong file (B1)', source: 'ad058df2', inWhich: 'Agreements acts naming public flow draft 7 (spec b86cb61d) in any field', acts: () => actsNaming(full('b86cb61d')[0]) },
  { what: 'a buyer shown as having bought, by their own assent (B1)', source: '41a99883', inWhich: 'acts of the Edubba agreement (root 4a49aac4): its Terms and the Statements made within it', acts: () => { const root = full('4a49aac4')[0]; return [...acts].filter(([k, y]) => (isTerms(y) && (k === root || (isH(y.d.payload.get(1)) && hx(y.d.payload.get(1)) === root))) || (isStmt(y) && hx(y.d.payload.get(0)) === root)).map(([k]) => k); } },
  { what: 'eight reports named the payer (B1)', source: 'b13da202', inWhich: 'the eight reports its words name', acts: () => ['7ac4e4cb', 'd4ee0256', '8209e847', 'c3104dff', 'f014a708', 'fe9f8ca4', '280c7369', '886d40a6'].flatMap(full) },
  { what: 'the "MOR Recovery Team" offer, 3,000 sats before starting (I3)', source: 'c7ac12e4', inWhich: 'the offer itself', acts: () => full('c7ac12e4') },
  { what: "an app sold for 1,000 sats by private download, from an identity that never wrote Terms ('SHOWER PRO', I1, feature F08)", source: '02649537', inWhich: 'the offer itself', acts: () => full('02649537') },
  { what: "the old identity stayed the thief's, and the money was gone (I2)", source: '7c811b2b', inWhich: 'the owner\'s own account of it', acts: () => full('7c811b2b') },
];
const losses = LOSSES.map((l) => { const ids = [...new Set(l.acts())].sort(); const byKind = cnt(ids.map((h) => kindOf(acts.get(h)))); const recs = records.filter((r) => ids.some((h) => h.startsWith(r.id)));
  return { what: l.what, catalogueSource: l.source, inWhich: l.inWhich, acts: ids.length, byKind, inScope: recs.length, actIds: ids.map(s8),
    linesInScope: Object.fromEntries(LINES.map((ln) => [ln, cnt(recs.map((r) => r.lines[ln]).filter((o) => o !== 'not carried'))]).filter(([, v]) => Object.keys(v).length)) }; });

// ------------------------------------------------------------------ write
const out = {
  what: 'DubWeb W4-E, the header study: header draft 1\'s 22 lines over every public act of round two whose words a reader can find. Made by study.mjs beside this file; rerun it to get the same bytes.',
  usedIsNotChecked: 'A count says what the acts carried and what their words say by pattern. It never says a rule above the core was checked, nor that anything worked.',
  builtOn: 'Drafts, not a frozen core: header draft 1 (96bd525e), Agreements draft 25 and encoding 2 (cdb9b747), Envelopes draft 12, Money draft 14.',
  read: { ...stats, publicActs: acts.size, textActs: specOfText.size, wordsIndexed: words.size, sources: ['_research/feeds/', '_research/postman/bank-state.json'] },
  outcomes: OUTCOMES, rules: RULES, patterns: Object.fromEntries(Object.entries(P).map(([k, v]) => [k, Array.isArray(v) ? v.map(String) : String(v)])),
  scope: { ...scope, wordsReachedBy: wordsHow, termsWordsNotFound: scope.termsWordsNotFound.length, termsWordsNotFoundActs: scope.termsWordsNotFound.sort(), outOfScope: cnt(Object.entries(scope.outOfScope).flatMap(([k, n]) => Array(n).fill(k))) },
  fieldsEverywhere, lines: lineCounts, C4: C4how, V2, C5: C5beside, D, payments, losses, mismatches: mism, records,
};
const red = (t) => t.replace(/https?:\/\/\S+/g, '<address>').replace(/\b\d{1,3}(\.\d{1,3}){3}(:\d+)?\b/g, '<address>').replace(/\blocalhost:\d+\b/g, '<address>');
writeFileSync(join(here, 'study.json'), JSON.stringify(out, (k, v) => (typeof v === 'string' ? red(v) : v), 1) + '\n');
const summary = Object.fromEntries(LINES.map((l) => [l, lineCounts[l].summary]));
console.log(JSON.stringify({ scope: { terms: scope.terms, termsWithWords: scope.termsWithWords, statementsInScope: scope.statementsInScope }, summary }, null, 1));
