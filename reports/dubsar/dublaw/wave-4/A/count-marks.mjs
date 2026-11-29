// DubLaw wave 4, session A: counts the marks of moot-pass.json. Author: Nobody, allegedly.
// No dependency. Run: node count-marks.mjs [moot-pass.json] [catalogue-agreements.json]
// With the catalogue's JSON as second argument, it also checks that every problem and gap
// of the catalogue has one mark, and that every text key named exists in it.
import { readFileSync } from "node:fs";

const passPath = process.argv[2] ?? new URL("./moot-pass.json", import.meta.url);
const pass = JSON.parse(readFileSync(passPath, "utf8"));
const MARKS = ["MOOT", "MOVED", "SURVIVES", "PARTLY"];
const faults = [];

const tally = (rows, key) => {
  const t = {};
  for (const r of rows) {
    const k = String(key(r));
    t[k] ??= Object.fromEntries(MARKS.map((m) => [m, 0]));
    t[k][r.mark] += 1;
  }
  return t;
};

const ids = new Set();
for (const e of pass.entries) {
  if (!MARKS.includes(e.mark)) faults.push(`${e.id}: unknown mark ${e.mark}`);
  if (!["TRACED", "INFERRED"].includes(e.ground)) faults.push(`${e.id}: ground must be TRACED or INFERRED`);
  if (!e.rule) faults.push(`${e.id}: no rule named`);
  if (e.mark === "PARTLY" && !(e.parts?.moot && e.parts?.survives)) faults.push(`${e.id}: PARTLY needs both parts`);
  if (e.mark === "MOOT" && !["removed", "answered"].includes(e.how)) faults.push(`${e.id}: MOOT needs how`);
  if (ids.has(e.id)) faults.push(`${e.id}: twice`);
  ids.add(e.id);
}

const all = Object.fromEntries(MARKS.map((m) => [m, pass.entries.filter((e) => e.mark === m).length]));
const out = {
  entries: pass.entries.length,
  byMark: all,
  byType: tally(pass.entries, (e) => e.type),
  byCategory: tally(pass.entries, (e) => e.category),
  byGround: tally(pass.entries, (e) => e.ground),
  mootHow: {
    removed: pass.entries.filter((e) => e.how === "removed").length,
    answered: pass.entries.filter((e) => e.how === "answered").length,
  },
  forTheColdReread: pass.entries.filter((e) => e.coldReread).map((e) => e.id),
  restingOnAStandIn: pass.entries.filter((e) => e.standIn).map((e) => e.id),
  textsWhoseLeanRestedOnARemovedRule: pass.texts.length,
};

const catPath = process.argv[3];
if (catPath) {
  const cat = JSON.parse(readFileSync(catPath, "utf8"));
  for (const p of [...cat.problems, ...cat.gaps]) {
    if (!pass.entries.some((e) => e.type !== "grouping" && e.catalogueId === p.id)) faults.push(`catalogue ${p.id}: no mark`);
  }
  for (const p of cat.problems.filter((p) => p.solutions.length > 1)) {
    if (!pass.entries.some((e) => e.type === "grouping" && e.catalogueId.startsWith(`${p.id}:`))) faults.push(`catalogue ${p.id}: competing solutions, no grouping mark`);
  }
  for (const t of pass.texts) if (!cat.solutions[t.key]) faults.push(`text ${t.key}: not in the catalogue`);
  out.checkedAgainstCatalogue = { problems: cat.problems.length, gaps: cat.gaps.length, groupings: cat.problems.filter((p) => p.solutions.length > 1).length };
}

out.faults = faults;
console.log(JSON.stringify(out, null, 2));
process.exitCode = faults.length ? 1 : 0;
