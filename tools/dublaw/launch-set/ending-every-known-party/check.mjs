// DubLaw, wave 4, session B: the checker of the cMIP "ending-every-known-party", draft 1.
// It checks that the cMIP's text and its vectors agree. It is NOT a verifier of the core:
// no bytes, no signatures; every other socket's answer is taken as the case gives it.
// Built on Agreements draft 26 (commit 6b058a9a, tagged hash c60cc43f...), a draft, not a frozen core.
// Run from the repository root: node tools/dublaw/launch-set/ending-every-known-party/check.mjs [vectors.json]
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { run } from '../_shared/endings-by-signatures.mjs';

const file = process.argv[2] ?? fileURLToPath(new URL('../../../../reports/dubsar/dublaw/wave-4/B/vectors/ending-every-known-party.json', import.meta.url));
process.exit(run(file, JSON.parse(readFileSync(file, 'utf8')), { withDefault: true }) ? 0 : 1);
