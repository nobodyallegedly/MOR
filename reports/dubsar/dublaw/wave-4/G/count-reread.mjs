#!/usr/bin/env node
// count-reread.mjs: DubLaw wave 4, session G (Nobody, allegedly). Every count of reread.md and report.md.
//
//   node count-reread.mjs [path/to/reread.json]
//
// No dependency. Reads reread.json (default: beside this file) and prints the counts: entries reread, left out
// and held; leans by kind; where this reread and the catalogue differ; wave one's cover. It also checks the file's
// form: every reread entry has acts read, each cited by its first eight characters and an ellipsis, a lean of
// one of the four kinds marked INFERRED, a catalogue lean and a difference. Exit code 1 if a check fails.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const file = process.argv[2] ?? path.join(path.dirname(fileURLToPath(import.meta.url)), 'reread.json');
const j = JSON.parse(fs.readFileSync(file, 'utf8'));
const E = j.entries;
const by = (xs, f) => xs.reduce((m, x) => ((m[f(x)] = (m[f(x)] ?? 0) + 1), m), {});
const ids = (xs) => xs.map((x) => x.id).join(', ');

const reread = E.filter((e) => e.status === 'reread');
const leftOut = E.filter((e) => e.status === 'left out');
const held = E.filter((e) => e.status === 'held');

const fails = [];
const ACT = /^[0-9a-f]{8}…$/;
for (const e of reread) {
  if (!e.actsRead?.length) fails.push(`${e.id}: no act read`);
  for (const a of [...(e.actsRead ?? []), ...(e.actsNotOpened ?? []).map((x) => x.split(' ')[0])]) if (!ACT.test(a)) fails.push(`${e.id}: act cited as ${a}`);
  if (!j.kinds.includes(e.lean?.kind)) fails.push(`${e.id}: lean kind ${e.lean?.kind}`);
  if (e.lean?.mark !== 'INFERRED') fails.push(`${e.id}: lean not marked INFERRED`);
  if (!e.lean?.rule) fails.push(`${e.id}: lean names no rule`);
  if (!e.catalogueLean || !e.difference) fails.push(`${e.id}: catalogue lean or difference missing`);
  if (!['fully', 'partly', 'not'].includes(e.waveOne?.cover)) fails.push(`${e.id}: wave one cover ${e.waveOne?.cover}`);
}
for (const e of leftOut) if (!e.leftOutBecause) fails.push(`${e.id}: left out with no reason`);
for (const e of held) if (!e.heldBecause) fails.push(`${e.id}: held with no reason`);

const diffKind = (d) => (d === 'same' ? 'same' : d === 'catalogue none' ? 'catalogue gives no lean' : d.startsWith('same kind') ? 'same kind, other reason or content' : 'differs');
const acts = new Set(reread.flatMap((e) => [...e.actsRead, ...(e.actsNotOpened ?? []).map((x) => x.split(' ')[0])]));

const out = {
  caveat: j.caveat,
  entries: E.length,
  reread: reread.length,
  rereadIds: ids(reread),
  leftOut: leftOut.length,
  leftOutIds: ids(leftOut),
  held: held.length,
  heldIds: ids(held),
  heldTopics: j.heldTopics.length,
  distinctActsCited: acts.size,
  leansByKind: by(reread, (e) => e.lean.kind),
  leansByCategory: Object.fromEntries(Object.entries(Object.groupBy(reread, (e) => e.category)).map(([k, v]) => [k, by(v, (e) => e.lean.kind)])),
  againstTheCatalogue: by(reread, (e) => diffKind(e.difference)),
  differsIds: ids(reread.filter((e) => diffKind(e.difference) === 'differs')),
  sameKindOtherIds: ids(reread.filter((e) => diffKind(e.difference) === 'same kind, other reason or content')),
  waveOneCover: by(reread, (e) => e.waveOne.cover),
  restsOnAQuestion: ids(reread.filter((e) => e.lean.onLeanOf?.length)),
  checks: fails.length ? fails : 'all passed',
};
console.log(JSON.stringify(out, null, 2));
console.log('\n' + j.caveat);
process.exit(fails.length ? 1 : 0);
