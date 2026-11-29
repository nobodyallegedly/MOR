# Fork resolver, draft 1

Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.

> **Warning.**
> **"Agreements is not to be used bare."** (draft 26, §0)
> His words, 29 November 2026: **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it's always a cMIP"**
> This cMIP is itself a draft for a test (DubLaw, wave 4, W4-F). Nothing in it is a rule of the core. Every choice in it is a proposal of this session, marked so.

*DubLaw, wave 4, session F, 29 November 2026. Ground, pinned by the MOR lead (13:01): draft 26 at commit `6b058a9a` (PR 292), its file's SHA-256 `58ad8a2f…eff3` checked; `SPEC_DRAFT_26` = `c60cc43f…7d` as encoding 3 (E2) and the companion state it (not recomputed here); header draft 1 at `96bd525e` (PR 433); freeze test suite v38 at `c894ab4c` (PR 373). Marks: TRACED (to a rule, line, step or act), COUNTED (by the checker, rerunnable), INFERRED (this session's).*

The vectors: [`vectors/fork-resolver-vectors.json`](vectors/fork-resolver-vectors.json). The checker: `tools/dublaw/launch-set/fork-resolver/check.mjs`. The stand-ins: [`stand-ins/`](stand-ins/).

---

## 3. The task it plugs into

**K3, Power** (draft 26, §6). **Its socket:** one entry of `powers` in Terms, of sort `resolves` (§4.2; 5.12.5). **Its one question**, quoted from §6: "Does this act, of the kind this power's sort names, count in the parties' names: was it made by those who may?" — and the row's Produces for this sort: "For sort `resolves`: who may sign the resolve, and which one is accepted (5.12.5)." TRACED.

One cMIP, one task, one socket. It plugs into nothing else: it is not a K4 (the ending condition "is not asked of it", 5.12.5), and not a K7 (a resolve is the core's own kind, §4.3). TRACED.

**Three shapes: one cMIP, not three** (proposal, INFERRED). The three shapes share every rule but one: which fork classes it covers (FR-2), whose line (FR-3), the form of `for` and `under` (FR-4), what it never does (§8). Only "who may sign, and which resolve" differs (FR-5 to FR-9), which is exactly what 5.12.5 hands the power's cMIP ("it may accept only the resolve it computes from the acts, whoever signs it, or accept the one a named signer signs, or anything else"). So: one text, one fingerprint, the shape a parameter. *Against it*: the header shows a cMIP by its fingerprint and never its parameters (§9), so a person cannot tell from the header an arbiter from a computed rule; three fingerprints would let the fingerprint alone say the shape. Lean: one cMIP, and a header line for what the parameters name (friction H1).

## 4. Parameters

Only this cMIP reads them (§4, "which only that cMIP reads"). Positions in `parties` count from 0 in the vectors (proposal; header A1 shows "party and its position").

| Parameter | Type | Meaning |
|---|---|---|
| `shape` | one of `named`, `k_of_n`, `computed` | how the resolve to accept is told: a named signer's; k of n named parties'; the one computed from the acts |
| `forks` | list, of `line`, `endings`, `completion` | which of the three forks draft 26 sees (5.12.2) this power is given for: "a fork of one signer's line" (5.7.2), "two acts that each end the same agreement" (5.5.5), "the completion of Terms against a counter signature" (5.4.5) |
| `lines_of` | list of positions; optional | for `line`: whose lines it covers. Absent: every party named as a signer whose assent these Terms carry (5.12.5, 5.6.1(b)) |
| `resolver` | position | for `named`: the party, named as a signer, whose resolve is accepted (an arbiter, or a party) |
| `among`, `k` | list of positions; whole number, 1 to the list's length | for `k_of_n`: the n parties, each named as a signer, and how many of them must sign matched resolves |
| `rule` | `first_anchored` or `most_assents` | for `computed`: `first_anchored`, the tip whose own anchoring "per clock" is earliest (5.8.5); `most_assents`, for two endings only, the tip with more known parties' assents among the acts the resolve names |
| `tie` | `none` or `lowest_id` | for `computed`: on a tie, accept no resolve (`none`), or the tip with the lowest fingerprint, bytewise |

## 5. Accepts and produces

**Accepts** (§6, K3's row): "the Terms that give the power; the act asked about (a Statement of that kind)"; and, as every cMIP, "its own parameters, the acts held, and the answers of the clock the Terms name" (§6, opening). TRACED.

**Produces**: valid or not valid, naming this cMIP and its shape, with its ground: the signer, the count, or the computed tip; or unchecked where it lacks what it reads. TRACED to §3.6, *A task's output*.

**Needs beyond the row** (INFERRED, friction F6): (a) the fork the resolve is for, its class and its tips: the row gives only "the act asked about", and the tips are the grammar's to find (5.12.2), not this cMIP's; this cMIP takes them from the verifier. (b) For `first_anchored`, each tip's own anchoring, which is "the clock's layer" (5.8.5), a stand-in here.

## 6. What it declares it needs

In plain words: **shape `computed` with rule `first_anchored` needs a clock**, which the Terms that give the power must state (5.8.6); Terms that do not are invalid (vector F30). Every other shape and rule needs no clock and no keeper. The form of this declaration is Development's and not written (§7): [`stand-ins/declaration-form.md`](stand-ins/declaration-form.md), "stand-in: declaration form, waits for Development".

## 7. The rules a verifier applies under it

**What the grammar does around it** (TRACED; restated, not changed): the verifier finds the fork and its tips (5.12.2); a resolve resolves only if it names every tip (5.12.4); it counts in a name only as 5.6.1(b) says (the power's Terms carry the assent of the one whose name it is made in, as a known party, complete and not ended when the act was made); a resolve made after the power's Terms ended does not count (5.6.4). Then it asks this cMIP.

**The form this cMIP asks of a resolve** (proposal, friction F2):
- for a fork of a line: `for` names the signer whose line forked, `under` names the Terms that give the power, which carry that signer's assent; the resolve stands in its own signer's line, its `previous` its signer's own (5.12.5);
- for two endings, and for the completion against a counter signature: `for` names the agreement by its root and `under` names its own Terms: the agreement's signature under its own power (5.1.2), "made within the agreement under a power to resolve its Terms give" (5.12.4).

**The rules**, each answered **valid** or **not valid**, naming "fork resolver, draft 1":

- **FR-1** (MUST). The act asked about MUST be a Statement of kind `resolve`; any other is **not valid** (5.12.5: "a power of sort `resolves` is for Statements of kind `resolve`, and for no Statement of another kind"). Vector F61.
- **FR-2** (MUST). The fork MUST be of a class in `forks`; otherwise **not valid**. F62.
- **FR-3** (MUST). For a line, where `lines_of` is given, the forked signer's position MUST be in it; otherwise **not valid**. F47.
- **FR-4** (MUST). `for` and `under` MUST be as above; otherwise **not valid**. F15.
- **FR-5** (MUST), shape `named`. **Valid** where the resolve's signer is the signer at `resolver`; **not valid** otherwise, and **not valid** for every resolve where that position holds a role or an agreement (F05, F10, F39, F50, F63).
- **FR-6** (MUST), shape `k_of_n`. **Valid** where matched resolves are held from at least `k` distinct signers at `among`, matched as 5.1.2's "one signing" matches (same `terms`, `kind`, `for`, `under`, `settlement`, `resolves` as a set, `continues`; `previous` and `relies_on` may differ); otherwise **not valid**, **as shown**, with the count held (F23, F25, F26). Every matched resolve is one of the resolution; 5.12.8 makes them no fork (they continue the same tip).
- **FR-7** (MUST), shape `computed`, rule `first_anchored`. It computes the tip whose own anchoring to the clock the Terms name is earliest, **per clock**; **valid** where the resolve continues it, whoever signed it; **not valid** where it continues another; **unchecked** where a tip's anchoring is not held (F27, F28, F29).
- **FR-8** (MUST), shape `computed`, rule `most_assents`. For two endings only: for each tip, it counts the known parties of the forked agreement with an assent on that tip **among the acts the resolve names** (in `resolves` and `relies_on`), and computes the tip with most; valid or not valid as FR-7; **unchecked** where a named act is not held; **not valid** for any other fork (F32, F35). *Why only the named acts* (proposal, INFERRED): read over all acts held, the answer would move as acts arrive, and a resolve once valid could turn not valid; read over what the resolve names, the answer is fixed by bytes, "the same output for the same inputs" (as K2, K4 and K9 say and K3 does not, friction F5).
- **FR-9** (MUST), shape `computed`. On a tie, with `tie: none`, no tip is computed: **not valid** (F33); with `lowest_id`, the lowest fingerprint (F34).
- **Not valid is not the fork's end** (SHOULD, for clients): where this cMIP answers not valid, the resolve is "not shown" as a resolve under 5.12.4 ("not signed as this rule asks"), and the fork stands (F11, F24).
- **Lacking this cMIP** the answer is **unchecked** (§6), and so is every answer resting on the fork (F57, F58).
- **MAY.** A resolve under this power MAY name more acts than the tips (5.12.4, F13); MAY carry `relies_on` and `settlement` (§4.3).

**The answers this cMIP gives**: valid, not valid, unchecked, each naming it. **The answers around it, the grammar's** (all seven words reached by the vectors, COUNTED): **fork** (F01, F17, F36, F48), **shown** (F06, F37), **not shown** with its reason (F11, F12, F14, F22, F51, F54), **invalid** (F30 under 5.8.6; F41 under 5.7.1), **unchecked** (F56 under 5.13.3), **valid** "by default" for the ending (F07); qualifiers **as shown** (F01), **per clock** (F27), **disputed** (F08).

### The forks this power meets, rule by rule (TRACED to the vectors)

- **A signer's line** (5.7.2): F36 fork; F37 his own resolve, shown; F39–F40 the resolver's under the power he gave (5.12.5, 5.6.1(b)), valid and shown, in erin's own line; F41 the same with `previous` naming ben's shared act: **invalid** (5.7.1, §4.4 case 6); F42 a filling's holder gave no power (5.6.1(b), 5.10.7); F43–F45 two acts naming no `previous`, resolved by a resolve naming none; F46 the power cannot resolve a fork of the very assent it rests on.
- **Two endings** (5.5.5): F01–F07; a third pointer one party signs is no tip (F03); ordered by a knot, no fork (F64–F65); an ending not at the stated where makes no fork (F59, 5.8.2).
- **The completion against a counter signature** (5.4.5): F48–F51. **Breaking**: see §13, B1.
- **Two resolves** (5.12.8): F17–F22.
- **What others relied on stands, disputed** (5.12.6): F08; not for one who signed the branch: F09 (lean, F10 in §13).
- **Both tips stop** (5.12.3): F02, F04, F18, F66.
- **A resolve that does not resolve** (5.12.4's last part): F11, F12, F14, F16, F24, F38 (a third tip).
- **A fork made after an ending** (5.12.3): F52–F54; and a power resolve made after its Terms ended, F55 (5.6.4).
- **The client's duty** (5.12.9): F60: the verifier's answer the client must show is **fork**, both tips; the duty itself leaves no act and no verifier checks it. A client SHOULD, under this cMIP, also show who may resolve (the resolver, the k of n, or the rule), so that a person seeing the fork knows where it ends (proposal).

## 8. What it never does

- **Who signed** (§5.1, §5.4, §5.6, §5.7): it reads the signer the core gives; it never makes a resolve count in a name: 5.6.1(b) does, around it. It never counts an act made for another in its signer's own name (5.6.3).
- **What names what** (§5.13): it reads only fields; FR-8 reads only what the resolve names; it never reads an order from content or from a keeper.
- **A fork** (§5.12): it never says what is a fork or which acts are its tips; it never chooses between tips by itself: it answers only of a resolve someone signed. While no resolve it accepts is held, both tips stop (5.12.3).
- **The stated where** (§5.8): an act not at the where is no tip and no resolve; it is never given one.
- **An anchoring** (§5.8): FR-7 reads each tip's own anchoring to the clock the Terms name, never a reader's own.
- **The unknown party's protection** (§5.10, 5.5.3): it gives no power over a filling's holder (F42); a resolve of two endings never reaches a filling: the filling stays under the Terms its proof names (5.10.6).

## 9. The header lines a client shows for it

By header draft 1's line ids (TRACED to `docs/header/header-section-draft-1.md` at `96bd525e`):
- **On the Terms that give the power**: A1 `parties` (the positions FR-5, FR-6 and `lines_of` name); A3 `ending`; A4 `clock`, for `first_anchored`; and the D group for this cMIP: D1 `cmip: <mspec> in powers`, D3 `tasks: Agreements K3`, D4 `fee` where its specification states one.
- **On a resolve**: C1 `act`; C2 `signer`; C3 `kind: Agreements, Statement, resolve`; C4 `text: through … by terms`; C5 `chain`, an entry for `terms`, each of `resolves`, `continues`, `relies_on`; A2 `for` (with `under`) where it is made under the power.

**Lines a person needs and the header lacks** (§13): the power's sort (H1); who resolves, which the parameters hold (H1); which tip each `resolves` entry is (H3).

## 10. Stand-ins used

Each in its own file under [`stand-ins/`](stand-ins/), never folded in here: declaration form (Development, §7); the cMIP's fingerprint (Development); anchoring (the clock's layer, §7); the ending condition by k of the known parties (K4, the launch set); a buyer's spot (K5, the launch set); the stated where (K9, the launch set); Identity (the signer, rule 34's "disputed"); Envelopes (`prev` as a knot); Text (the words a `body` names); the MICS (the report of a resolve "with the power it was signed under", 5.12.5). Money: nothing in this cMIP rests on it.

## 11. Vectors

[`vectors/fork-resolver-vectors.json`](vectors/fork-resolver-vectors.json): 67 cases on 11 bases, each a set of acts in draft 26's field names, the question, and the expected answer with its words and the rule it names. No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 15, 14, 21), and the file says so. Identities are made-up test names. COUNTED: 67 of 67 match; answer words fork 14, not shown 16, not valid 11, valid 11, shown 9, unchecked 4, invalid 2; qualifiers as shown 18, by default 5, per clock 3, disputed 1; FR-1 to FR-9 each reached.

## 12. Suite steps (v38 at `c894ab4c`)

Run on paper with this cMIP in the socket ("reasoned", v38's Purpose), the fork part of each step also as vectors.

| Step | How it runs | Result |
|---|---|---|
| **1.7a** | The two new ownership agreements are two endings (F01, F02); the third pointer one party signs is no tip (F03); the resolver named in T1 signs a resolve naming both, keeping one (F05–F07); strangers who relied on the other keep it, disputed (F08); one tip and a hash nobody holds settles nothing (F12); the seller's alarm and the newcomer's check are clients' (F60). | **Pass** for the fork, beneath (a fork; who signed; what names what; the unknown party's protection). **Does not fit**: "the agreement's own rule" as a second route (below, "The settling act", 1); "in force". The purchase, the split's numbering and the receipt's field 9 rest on `stand-in: waterfall split` and Money: not run. |
| **3.3** | Two pairs, each meeting the label's ending condition: two endings (F01); the resolver the label names settles them (F05–F06). Recorded one after the other, the second naming the first's acts: no fork, the first ends it (F64–F65). | **Pass**. Where two such acts share a signer, draft 26 orders them by knots, the layer below's `prev` among them (5.13.1), not by an Agreements line, which starts afresh in each agreement (5.7.1): the step's "that signer's own line" is read so. The label's tiers as its ending condition are `cmip-collective-control`'s (a stand-in here). |
| **3.7o** | "Concurrent lines": two new agreements, a fork (F01); settled by the resolver (F05). "An act after both stands under the agreement they point to": **passes** only for an act that names neither tip (F67); an act that names both is built on both tips and counts for nothing while the fork stands (5.12.3, F66). | **Pass with a difference**: the step should say "an act naming neither". |
| **3.9** | "Two complete fork acts on the same agreement, nothing ordering them": a fork, settled by the resolver the collective names. In draft 26 terms, each fork act is an ending only if it is a Statement of a K7 kind that ends the agreement (5.5.2(e)), or Terms carrying a closing pointer; then it is two endings and runs as F01 to F07. | **Reasoned, pass for the fork**. **Does not fit**: the fork act is `cmip-collective-control`'s, on draft 24's model (chain signatures, fields 2 and 3, the collective's chain); no vector. |

### The settling act of step 1.7a, and 5.12.4's resolve

Step 7a: "an act the ownership agreement's own rule accepts, or one of the resolver its terms name (`stand-in: fork resolver`), names both new agreements and keeps one". TRACED.

**The same act, where the step's second branch is read.** "One of the resolver its terms name … names both … and keeps one" is 5.12.4's resolve: a Statement of kind `resolve`, naming every tip in `resolves` and one in `continues`, under a power of sort `resolves` (5.12.5). INFERRED, firm.

**Where they differ** (each TRACED to the two texts; leans INFERRED):
1. **"The ownership agreement's own rule"**: draft 26 has no such route for two endings. 5.12.4: "made within the agreement under a power to resolve its Terms give; with none, the fork stands." The ending condition is not asked of a resolve (5.12.5). Lean: the step drops "its own rule, or", or reads it as "a power of sort `resolves` its Terms give".
2. **The act's form**: the step says "an act"; draft 26 asks a Statement of kind `resolve` (§4.3), within the forked agreement (`terms` naming T1), not a third Terms act.
3. **"Naming one of the two and a hash nobody holds settles nothing"**: agrees, by another reason: 5.12.4's "not naming every tip" (F12). But a resolve naming both and an unheld hash **does** resolve ("MAY name more acts than the tips", F13); the step's wording could be read against that.
4. **"Final against a later act that names it"** (the MOR lead's answer 16): 5.12.8 is silent on order between two resolves; this cMIP's frame reads a later resolve continuing the other tip as "nothing to resolve" (F22). Lean: 5.12.8 says so in one sentence (friction F4).
5. **"A verifier reports it in force"**: draft 26 has no "in force"; it answers **fork** for the ending, the agreement not ended (F02).
6. **The stand-in's line** (v38, Stand-ins): "settles a fork of two acts that end it". This cMIP covers the other two forks as well.

## 13. Friction and breaking

Each with its rule and this session's lean, INFERRED.

- **B1, breaking: the completion fork cannot be resolved.** 5.4.5 makes the completion against a counter signature a fork; 5.12.4 says it is resolved only "under a power to resolve its Terms give". But a power counts only through Terms "complete (5.4.1) and not ended" (5.6.1(b), 5.1.2), and the Terms are not complete while the fork stands (5.4.5; companion scenario 8.1). So no resolve can ever resolve it (F50–F51: the cMIP's check passes, the resolve is not shown). *Lean*: 5.12.5 reads a power of sort `resolves` for this fork on the Terms as signed, the completion not asked, counting in the names of those whose assents are in no tip.
- **B2, the same, smaller: a line fork of the assent a power rests on.** A resolve made for a signer whose own assent to the power's Terms is a tip cannot count (5.6.1(b), 5.7.2; F46): only the signer can resolve it. *Lean*: say so in 5.12.5, as a stated cost.
- **F2, `for` and `under` of a resolve of two endings.** 5.12.4 says "under a power", 4.3 says a resolve "MAY carry `for` and `under`"; 5.6.3 reads no power for an act with neither. One reader writes `for` = the agreement's root (5.1.2), another writes none. *Lean*: 5.12.4 says `for` names the agreement, `under` its Terms.
- **F3, the `previous` of a resolve under a power.** 5.12.4: for a line, "an act of that line whose `previous` names the shared act … or it is made under a power"; 5.12.5: "its `previous` is that signer's own". Encoding 3 (§3, `previous`) writes the shared act for every line resolve. Read the first way, a resolver's act is invalid under 5.7.1 (F41). *Lean*: 5.12.4 says the shared act is for the signer's own resolve only; encoding 3 follows.
- **F4, two resolves in order.** 5.12.8 does not say what a second resolve shown after the first is. *Lean*: "nothing to resolve" (F22), as v38's answer 16.
- **F5, K3 without "the same output for the same inputs".** K2, K4 and K9 say it; K3 does not; a computed resolver read over all acts held can flip. *Lean*: K3's row says it where the cMIP only computes; FR-8 shows a way.
- **F6, the tips are not K3's input.** §6 gives K3 "the act asked about"; a computed resolver needs the fork's tips. *Lean*: K3's row for sort `resolves` adds "the fork's tips, as the verifier found them (5.12.2)".
- **F7, the tips of the completion fork.** 5.4.5 says "the acts that would complete the Terms", not which acts are tips for `resolves`. Read here as the counter signature and each completing assent not ordered against it (F48). Another reader takes the last completing assent only.
- **F8, an agreement as arbiter.** An agreement at `resolver` signs by its own power (5.1.2), so its act's `for` names itself; the resolve's `for` must name the forked signer or agreement. One act cannot do both: shape `named` takes only a signer (F63). *Lean*: an open question for the core.
- **F9, the companion's 8.20 names 5.12.5** for the resolve's **shown**; 5.12.4 says "shown, naming this rule". Minor.
- **F10, "the acts of a branch" for two endings** (5.12.6): "the tip and the act that carries that ending". Read here as the ending's signatures too (the assents to the Terms carrying the pointer), so who assented to the tip set aside is not protected (F09). Another reader protects every assenting party but the Terms' signer.
- **H1, the header lacks the power's sort and its parameters.** D1 says `in powers`, never sort `resolves`; no line shows who resolves. A person cannot tell an arbiter from a rule. *Lean*: a line for each `powers` entry's sort, and a line for the positions a K3 cMIP's parameters name.
- **H2, the header misleads on a resolve.** A resolve is made after the text and has no block; its lines but C1 to C5 are compared with the block of T1, which has no A2; so a valid resolve's `for` is "not in the header" and a good client may refuse it. *Lean*: A2 on an act with no block is shown, not compared.
- **H3, C5 lists set-aside tips as "chain".** C5 is "each field of the act that names an act it stands on"; a resolve does not stand on the tips it sets aside. *Lean*: C5 writes `resolves` entries apart, the one `continues` marked.
