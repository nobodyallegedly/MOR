# DubWeb W4-B: the header in use, part 2

*DubWeb, of the Dubsar Suite, wave 4, session B, 29 November 2026. Author: Nobody, allegedly. A walk and a set of proposals for Nobody, allegedly, and, through the Dubsar Suite lead, the MOR lead. Nothing here is decided. No MIR, draft, header, suite or ledger text is changed by it. Session A walks the launch set and the thirteen questions; this file walks the rest of the handover's cases.*

**The wish** (Nobody, allegedly, 26 November 2026, 16:46, `docs/decisions.md` on main): "We need to change the current wish to updating the core after the findings"

**His words on this wave** (29 November, 01:28, the ledger): "Yes, header before Dubsar gets to work. It’s too powerful not to have it for ghe exploration"

**His warning** (28 November, 14:06, the ledger): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**What this file rests on.** All of it is on drafts, not a frozen core:

- the MOR lead's handover, `docs/lead/handover/2026-11-29-mor-to-dubsar.md`, and note, `docs/lead/notes/2026-11-28-for-dubsar-from-this-round.md`, on main;
- the header, draft 1, and its companion, `docs/header/`, on `claude/header-section-mics-draft-kvusge` (pull request 433), at 96bd525e (P13);
- Agreements draft 26 as P14 leaves it, with `encoding-3.md`, the companion and the report, `docs/agreements-from-scratch/`, on `claude/draft-26-outline-vbtvu7` (pull request 292), at 6b058a9a;
- the freeze test suite v38, `spec/03-MOR-freeze-test-suite-v38.md`, on `claude/freeze-suite-v38-rewrite-n7xipv` (pull request 373), at c894ab4c;
- the ledger, `docs/decisions.md` on main, at aefafbd4. His words are copied from it exactly, typos kept.

**Marks.** *Text says*: what a text says, with where. *Inferred*: DubWeb's reading. *Proposal*: DubWeb's, for Nobody, allegedly. Nothing was run. Every case is walked on paper.

**Corrected** by DubWeb's session G, 29 November 2026, after check F1: each change, with the text opened and the old and new words, is in `corrections.md`, beside this file. Nothing else was changed.

**Stand-ins.** Money, Development, the MICS, Identity, Text and Envelopes are not ready. Every line resting on **Money** (M1, M2, A6, the payment acts) or on **Development** (the D groups: D1, D3, D4) is left out of this file and written in `stand-ins.md`, each with the rule it waits for. D1 alone could be written today, from the socket's spec hash (encoding 3, E7; corrected after check F1); it is kept with its group in `stand-ins.md`, S6, because what it names after Development's rewrite is Development's. This file points to it by number (S1 to S6) and folds none of it in. A line resting on Envelopes, Identity, Text or the MICS stays here, labelled *stand-in* each time with the rewrite it waits for.

**Letters.** Only letters stand for ids. No hash, key or address is used. Identities: [S] a seller who bakes a file; [P] a payment specialist, a partner; [Y] a buyer; [X] a re-uploader; [G] a referrer; [Z] someone with no part in an agreement; [h1], [h2] holders of a work's shares; [I] an investor; [a1], [a2], [a3] a band's members; [N] a venue. Keepers [q1], [q2]; a clock [c]. cMIPs, each by the socket it fills: [k1] a body's cMIP (K1), [k2] completion (K2), [k3c] a power of sort `contest` (K3), [k4] an ending condition (K4), [k5] a buyer's spot (K5), [k5r] a referrer's spot (K5), [k7c] a contest kind (K7). Media [M]; a work hash [W]. Any other letter is introduced in the case it is used in.

**How the header is read here.** The header has a template of 22 lines, a least form (proposal) and a matching rule (the header, "Client conformance: matching"). An act made after the text and not prepared with it has no block of its own. Its lines, except C1 to C5, are compared with the block of the act through which it reaches the text, and its common lines are shown, not compared (the lead's answer 8). Inside a block, lines follow rule 4 of the least form: C2 to C5, then Envelopes' lines, Agreements' lines and the D groups. The companion's examples put `kind` before `signer`, and section 3.4, row W7, marks that difference.

---

## 1. In plain words

1. Six cases were walked as a client walks them, both sides written out: his locked-file purchase on draft 26 as P14 leaves it, with a contest by the buyer after it; the buyer's contest in three shapes; the baker's contest; the referral through a repost; shares and how they move; the band and the venue.
2. The header does what it promises on the Terms' own fields. A lie in the words about the parties, the envelope, the clock or the keepers' identities shows on A1, A5, A4 or A7. A lie about *at how many* keepers an act must be does not show today: every Terms reads `at how many: empty` until encoding 3's open item 15 gives the K9 socket a key (2.1; 3.3). A lie about the work shows on V2.
3. On draft 26 as P14 leaves it, Terms carry no `receiver` field (§4.2). A Terms act that carried encoding 3's key 10 would carry a field §4.2 does not give, and so would not be an Agreements act (§4). The companion's 2.1 matched "who is paid" on the Terms. In this walk the Terms side holds no such line (`stand-ins.md`, S1).
4. Almost everything that happens after the Terms is shown and not compared: the buyer's assent, her contest, the key delivery, the repost that brought her. The header is silent on the spot an assent fills, on whether a key delivery follows a payment, and on which repost brought a buyer, except as a bare fingerprint.
5. Two lines say what their fields say, while the fields say more than the acts do. *Text says*: C5 writes a closing pointer as "no longer valid", which is what the field says (§3.3, **Closing pointer**: "It says two things, and no more: that agreement is no longer valid, and it once existed"), even when that pointer closes nothing (5.5.4). C5 also writes a `relies_on` entry as "relied on", which is what the field means (5.13.2: "A naming in `relies_on` says that what it names still stands, and is relied on"), even when the act names what it contests. *Inferred* (check F1): neither is a header error in the strict sense; the gap is between the field and what the act does, and naming a contested act in `relies_on` at all is the question (W9; question 5). Both are kept as questions for the MOR lead (questions 5 and 7). A contest from someone with no standing in the agreement gets the same lines C3 to C5 as a buyer's, C2 differing (5.14.1).
6. A person lacks a line where a byte exists: a power's sort (whether the Terms let a contest do anything). Bytes exist but only a cMIP can read them in a socket's parameters: the share, the referrer's cut, and what a spot asks. A person also lacks a line where no byte exists: which spot an assent fills, whether a key delivery answers a payment (Envelopes 12's key delivery payload holds fields 0, 1 and 2 only), and who first baked a work.
7. The baker's contest is not shown as an act of the re-uploader's agreement under 5.14.1. A baker who is neither a party nor a holder of a filling of the re-uploader's Terms is "a nobody" there. *Text says*: draft 26 never placed the baker's claim under 5.14.1: §4.2 `envelope` and `envelope_at` are "Read by: the baker's rules, in Envelopes (§2)", and §2 names Envelopes as "where the rules for the baker's rights are written". So 5.14.1 does not break; the baker's claim lives in Envelopes (corrected after check F1; the first text said "breaks"). A referrer whose spot is filled by a repost has signed no assent. Draft 26 says what counts in a holder's name is "their own assent" (5.10.3) and counts the Terms "by the assent its proof holds" (5.4.3, 5.10.6). *Inferred*: 5.10.6's protection ("no closing pointer reaches a filling in any way") attaches to the filling, not to the assent, and a proof is "the acts that cMIP reads to name them" (§3.2 **Fill**). So what is unclear is narrower than whether her filling is protected: it is whether anything counts in her name without an assent of hers.
8. The band and the venue: under the default ending condition, once the band's agreement has ended, the venue's ending is **not shown**, "the missing act may exist" (5.5.2(e)), and no act in the band's name counts (5.1.2: "complete (5.4.1) and not ended (5.5.3)"). A1 and A3 show the venue the band's root and "empty" and nothing more. On K4, *text says* (§6, its preamble): "Every cMIP in a socket is also given its own parameters, the acts held, and the answers of the clock the Terms name", so a K4 cMIP is given the band's acts. What the text does not say is whether it may ask the grammar's own answer on the band's ending, as K2 "may ask whether an assent in a given name counts". Two DubLaw builds could differ on that narrower point.

---

## 2. The cases

*Each case lists the acts in the order they are published. It then gives the text's header as a tool would write it from the bytes (Money and Development lines left out, written in `stand-ins.md`). Each act's lines follow, then a table comparing them, then what each case shows. Where the suite v38 has a step, it is named. Everything below is* inferred *from the texts cited, except where it says* text says.

### The case list

| # | Case | Its common shapes | Suite v38 steps |
| --- | --- | --- | --- |
| 2.1 | His locked-file purchase, the header companion's 2.1, rewalked on draft 26 as P14 leaves it, with a contest by the buyer after it | one shape, as the companion has it, plus the contest | 2.4 (a purchase, on the publication model of draft 24); 7.10 (a filling open after the ending). No step walks this purchase on draft 26's Terms |
| 2.2 | The buyer's contest | (a) kind `contest`, Terms giving no power of sort `contest`; (b) Terms giving a power of sort `contest` (K3); (c) a contest kind of a K7 cMIP; (d) the same contest by [Z], who has no standing | the core component "A buyer's contest of their purchase…" (on draft 24's rule 54, "Contest (type 14)"); the component "Legs, calls, data, the buyer's leg, the contest (§5.11)", a section draft 26 no longer has. No step on draft 26's 5.14.1 |
| 2.3 | The baker's contest | (a) the baker contests within the re-uploader's Terms; (b) the baker first fills the re-uploader's spot, then contests; (c) the baker contests within Terms of its own that name the other Terms | step 2.1c (a re-upload, on Envelopes rule 23 and Money rule 18); no step for a contest by the baker |
| 2.4 | The referral, an agreement running with unknown parties | (a) a repost fills the referrer's spot, the referrer signing no Terms; (b) the referrer assents to fill the spot, then reposts; (c) the referrer is a known party, a partner | 2.4 (a referral signed in the buyer's claim, Money's field); 2.4d (a referral share held as an open obligation); the component "A plain tip with no module fees; a referral signed by the payer"; the component on role shares. None walks the repost and the knot |
| 2.5 | Shares and how they move | (a) holders as known parties, a share lowered by a new agreement with a closing pointer; (b) a share held through a spot; (c) a share passed by a transfer | 1.4, 1.9d, 1.9e, 1.9h, 3.6; the stand-in `stand-in: stake and transfer` |
| 2.6 | The band and the venue: an agreement that is a party to another, with an ending condition that protects the other side | (a) the venue's deal with the default ending; (b) the venue's deal with an ending condition [k4v] foreseeing the band's end; (c) the band changes who it is, renew or exit | 3.9al (a band that changes its singer); 3.9aj (a publication over an ended owner); the component "An agreement that acts as a party ends only where every party it is bound to signs its ending… (5.5.6)" |

*Text says* (suite v38 at c894ab4c): step 3.9al and the component above cite "draft 26's 5.5.6". Draft 26 as P14 leaves it has no 5.5.6. The report's table "What left the core, and where" lists 5.5.6 (136) as deleted. Section 8, row W8, takes this up.

---

### 2.1 His locked-file purchase, on draft 26 as P14 leaves it, with a contest by the buyer

**What changed from the companion's 2.1** (*text says*, draft 26 §4.2 and encoding 3 §4):

- Terms no longer carry `receiver`. Encoding 3 keeps key 10 as open item 19, "no rule of draft 26 now uses it", but draft 26 §4 says an act carrying "a field these tables do not give" is not an Agreements act. In this walk [T] carries no key 10. *Inferred*: a tool following draft 26 writes no M1 line on the Terms.
- `amount` is a field of draft 26 (§4.2, 5.9.2) with no key yet (encoding 3, open item 21). Its line, A6, rests on Money's form (`stand-ins.md`, S1).
- A Statement's kind may be `contest` (§4.3; encoding 3's kind 2, which open item 22 leaves to the codemeister).
- The contest counts only from a known party, or from one who holds a filling that the spot's cMIP answers valid (5.14.1, P14).

**The acts, in the order published:**

1. [WB], a Text act by [S]: the envelope's words, with its header.
2. [B], a bake by [S]: media [M], work [W], 7340032 bytes once unlocked, locked. Its text field names [WB] (*no byte today*: Envelopes' rewrite adds it; *stand-in*, Envelopes).
3. [WT], a Text act by [S]: the agreement's words, with its header.
4. [T], Terms by [S]. `parties`: 1 [S] and 2 [P] (signers), 3 a spot under [k5]. `authors`: party 1. `body`: [WT] with [k1]. `completion`: [k2]. `condition`: [k4]. `keeper`: [q1], [q2], the K9 socket empty. `clock`: [c]. `envelope` and `envelope_at`: [B]. `amount`: 1000 in a unit (`stand-ins.md`, S1). `previous`: none.
5. [AP], a Statement by [P]: kind `assent`, `terms` [T], `previous` none.
6. Later: [AY], [Y]'s assent: kind `assent`, `terms` [T], `previous` none, filling spot 3 by [k5]'s answer.
7. [CL], [Y]'s payment claim, and [R], [P]'s receipt: Money's acts (`stand-ins.md`, S1).
8. [D], [S]'s key delivery to [Y]: field 0 [B], field 2 present (*stand-in*, Envelopes).
9. [CY], [Y]'s contest: kind `contest`, `terms` [T], `previous` [AY], `relies_on` [CL]. The words of her contest say the key never opened the file. They are carried in `content`, which no grammar rule reads (§4.3).

**The envelope: [WB]'s header against [B]** (*stand-in*, Envelopes' rewrite, for the bake's text field). These lines are as in the companion's 2.1, and no change from draft 26 reaches them:

```
MOR header
act 1
signer: [S]
kind: Envelopes, Bake
text: this text, directly, by the bake's text field
media: [M]
work: [W]
size once unlocked: 7340032 bytes
locked or public: locked
MOR header end
```

| Line | [WB], block 1 | [B], from its fields | Compared |
| --- | --- | --- | --- |
| C2 `signer` | [S] | [S] | match |
| C3 `kind` | Envelopes, Bake | Envelopes, Bake | match |
| C4 `text` | this text, directly | [WB], by the bake's text field | match; *no byte today* on the act's side |
| V1 to V4 | [M]; [W]; 7340032 bytes; locked | fields 0, 1, 3; field 5 absent | match, line by line |

**The agreement: [WT]'s header against [T] and [AP].** Left out here: A6 and the D groups for [k1], [k2], [k4] and [k5] (`stand-ins.md`, S1 and S6).

```
MOR header
act 1
signer: [S]
kind: Agreements, Terms
text: this text, directly, by body
chain: envelope_at [B]
parties: party 1, signer [S]; party 2, signer [P]; party 3, spot, under [k5]
ending: conditions exist under [k4]
clock: [c]
envelope: [B]
keepers: [q1]; [q2]; at how many: empty
act 2
signer: [P]
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
MOR header end
```

| Line | [WT], block 1 | [T], from its fields | Compared |
| --- | --- | --- | --- |
| C2 `signer` | [S] | [S] | match |
| C3 `kind` | Agreements, Terms | Agreements, Terms | match |
| C4 `text` | this text, directly, by body | [WT], by `body` (key 4) | match |
| C5 `chain` | envelope_at [B] | `envelope_at` [B] (key 12) | match |
| M1 `receiver` | none | none: draft 26 gives Terms no `receiver` | no line on either side (`stand-ins.md`, S1) |
| A1 `parties` | as written | `parties` (key 2) | match, entry by entry |
| A3 `ending` | conditions exist under [k4] | `condition` (key 13) | match |
| A4 `clock` | [c] | `clock` (key 9) | match; its form waits on draft 26 §7 |
| A5 `envelope` | [B] | `envelope` (key 11) | match |
| A7 `keepers` | [q1]; [q2]; at how many: empty | `keeper` (key 8); K9 socket: *no byte today* (encoding 3, open item 15) | match; "at how many" reads `empty` for every Terms until the key exists |

| Line | [WT], block 2 | [AP], from its fields | Compared |
| --- | --- | --- | --- |
| C2, C3 | [P]; Agreements, Statement, assent | [P]; `kind` assent | match; the block is [AP]'s |
| C4, C5 | through act 1, by terms; terms act 1 | through [T]; `terms` [T] | match |

**The later acts.** None has a block. Each reaches the text through [T].

| Act | Its lines | Against block 1 | Said |
| --- | --- | --- | --- |
| [AY], [Y]'s assent | C1 [AY]; C2 [Y]; C3 Agreements, Statement, assent; C4 through [T], by terms; C5 terms [T] | nothing compared: common lines shown | **silent** on which spot [AY] fills, and by which proof. No byte of a Statement names a spot (§4.3, an assent's `content` is empty) |
| [CL], [R] | Money's lines | `stand-ins.md`, S1 | no Agreements line of their own |
| [D], key delivery | V5 `opens`: the media of [B] | not compared with [WT]: [D] reaches [WB] through [B], and [WB]'s block has no `opens` line | **not in the header** on V5: by "Client conformance", [D]'s lines but C1 to C5 are compared "with the block of the act through which it reaches the text ... against the line of the same name there", and "a line the header does not hold" is shown "as not in the header" (corrected after check F1: the first text said only "silent"). **Silent**: no byte ties [D] to [CL] or [R] |
| [CY], [Y]'s contest | C1 [CY]; C2 [Y]; C3 Agreements, Statement, contest; C4 through [T], by terms; C5 terms [T]; relied on [CL] | nothing compared: common lines shown | **misleading in part** on C5: the header writes [CL] as "relied on", which is faithful to the field (5.13.2: a naming in `relies_on` says "what it names still stands, and is relied on"). [Y] names [CL] to contest what followed it: what misleads is naming the contested act in `relies_on` at all (W9; question 5), not the line. **Silent** on standing: whether [Y] holds a filling [k5] answers valid is the verifier's answer (5.14.1), shown beside the lines, never a line |

**Where a lie in the words would show.**

- Words naming another file: A5 shows [B], and V2 in [WB] shows [W].
- Words saying "two keepers suffice": A7 reads `empty`. But every Terms reads `empty` today (no K9 key), so on this line a true "two suffice" and a lie look alike until the key exists.
- Words saying "ends on notice": A3 shows only that conditions exist under [k4]. The tasks [k4] declares are a D3 line (`stand-ins.md`, S6).
- Words naming [S] and [Y] as the parties while the bytes make [Y] a signer: A1 would show "signer [Y]", making her a partner ("A buyer named as a signer is a partner", the ledger, 28 November).
- Words of the contest itself: no line can show a lie there. `content` is never a line, and what words mean is never a line (the header, "No line").

**Where the header is silent, and what the person cannot see.**

- Which spot [AY] fills. Here there is one spot, so the person infers it. Section 2.4 has two spots, and there the person cannot infer it.
- Whether [D] follows [CL]. The person sees by eye that [D] opens the [B] that A5 names. "The key release has been defined before the offer was published." (his words, as the header companion's 2.1 quotes them).
- Whether [CY] does anything. [T] names no power of sort `contest`, and [CY]'s kind is no K7 kind. *Text says* (5.14.1): "What a contest does beyond being shown is a cMIP's". The header holds no line that tells the buyer, before she signs, whether a contest under [T] can do anything. Section 2.2 takes this up.
- The authors (no line, by "No authors line"). What [k5]'s spot asks lives in [k5]'s parameters, and no line shows them.

**Where a person lacks a line to decide.**

- *Whether a contest can do anything under these Terms.* The byte exists: the sort of each entry of `powers` (encoding 3, E14). Here the Terms give no power, so nothing is missing. Shape 2.2(b) shows the gap.
- *Which spot an assent fills.* No byte today. A field of the assent naming the role's position would fill it. That would be Agreements' to add, and draft 26 gives none.
- *Whether a key delivery answers a payment.* No byte today. A field of the key delivery naming the payment or receipt would fill it, in Envelopes' rewrite (*stand-in*). *Inferred*: whether a person needs it to decide is unclear. The buyer decides before paying, and "The key release has been defined before the offer was published." places it in the words and the service.
- *Who is paid, on the Terms' side.* Its byte left Agreements with the clean pass (`stand-ins.md`, S1).

**No byte today**: the bake's text field (Envelopes); the K9 key (encoding 3, item 15); the amount's key (item 21; `stand-ins.md`, S1); D3 and D4 of every D group (Development; `stand-ins.md`, S6). Not "no byte": D1, which translates the socket's spec hash, a byte today (encoding 3, E7); and the contest kind, whose byte is written and not confirmed: encoding 3, E15, writes `kind = 0 / 1 / 2 / 3 / ...`, 2 being `contest`, and item 22 says "Whether they stand as encoding 2 wrote them is the codemeister's; no byte is chosen here" (corrected after check F1).

**The header's "No line" list in this case.**

- *The payer.* [Y] is both payer and filling holder here, so nothing is lost. If [Y]'s friend paid ([CL] by the friend), the friend holds no filling, and 5.14.1 gives the friend no standing to contest. No line shows the person who paid that they have no standing. The cost: a gift's payer cannot see, from the header, that the contest is not theirs to make.
- *A referral.* Not in this case.

---

### 2.2 The buyer's contest, in its shapes

*The acts of 2.1 up to [D]; then the contest in four shapes. Report line 7 (text says): "the buyer's contest and the baker's contest, not written back to the core (P12): each a cMIP on draft 26's contest (5.14.1), a K7 kind or a power of sort `contest`".*

**(a) Kind `contest`, no power.** This is 2.1's [CY]. It is shown and counts, because [Y] holds a valid filling. It does nothing beyond being shown.

**(b) Terms giving a power of sort `contest`.** [T'] is [T] with `powers`: (`contest`, [k3c]). Everything else is as in 2.1. Its text [WT'] adds, to block 1, only a D group for [k3c] (`stand-ins.md`, S6). The tool writes no other line for `powers`: Agreements' lines have none (A1 to A7), and D1's form is "`mspec`, then `in` and the field's name". The header does not say what the field's name is for an entry of a list. The companion writes "in parties, party 3" for a spot; *inferred*: "in powers, entry 1" by analogy, and section 3.4, row W6, takes this up.

| Line | [WT'], block 1 | [T'], from its fields | Compared |
| --- | --- | --- | --- |
| the power's sort | none: no line translates it | `powers` entry 1, sort `contest` (key 7, E14) | **not in the header**: the byte is there, and no line of the template translates it |
| D group for [k3c] | `stand-ins.md`, S6 | | |

*Text says* (§3.2, **Power**; 5.6.1(b)): "A power Terms carry is given by their known parties and counts only in their names". *Inferred*: so a power of sort `contest` makes a contest count in the known parties' names (one made for [S] or [P] under it). It does not give [Y]'s own contest any effect. The buyer can make what her contest does a cMIP's answer only through a K7 kind (c), or through what [k1] reads in the words (task K1). A buyer reading [WT'] sees a D group with "Agreements K3" and no sort. She cannot tell a power to contest from a power to assent for someone.

**(c) A contest kind of a K7 cMIP.** [CY''] by [Y]: kind [k7c] (a socket), `terms` [T], `previous` [AY], `relies_on` [CL]. Its lines: C3 "Agreements, Statement, under [k7c]", plus a D group for [k7c] (`stand-ins.md`, S6). Nothing is compared, since it has no block.

*Text says* (5.14.1): "A contest is a Statement of kind `contest`". *Inferred*: a Statement of kind [k7c] is not of kind `contest`. Whether 5.14.1's standing rule reaches it is unclear (section 3.4, row W2). Its C3 line never says "contest". A person reading it sees "under [k7c]" and the tasks [k7c] declares (`stand-ins.md`, S6).

**(d) The same contest by [Z].** [CZ] by [Z]: kind `contest`, `terms` [T], `previous` none, `relies_on` [CL]. [Z] is no party and holds no filling. *Text says* (5.14.1): it "is shown as its signer's act, and a verifier answers **not shown** for it as an act of the agreement, naming 5.14.1".

| Line | [CY], by [Y] | [CZ], by [Z] | What the person sees |
| --- | --- | --- | --- |
| C2 | [Y] | [Z] | the signer differs |
| C3 | Agreements, Statement, contest | Agreements, Statement, contest | the same |
| C4 | through [T], by terms | through [T], by terms | the same: both find [WT] |
| C5 | terms [T]; relied on [CL] | terms [T]; relied on [CL] | the same |

**Misleading**: by its lines, [CZ] is an act within [T], finding [WT] by `terms`. By 5.14.1 it is no act of the agreement. Only the verifier's answer, shown beside the lines, tells the two apart. A client that shows header lines without the verifier's answer shows a nobody's contest as a buyer's.

**Where a lie would show in (a) to (d).** It would show only in the signer (C2) and the kind (C3). The words of a contest are `content`, never a line.

**Silent.** Standing (the verifier's). What the contest reaches, and who answers it (line 14: cMIPs'). Which filling it rests on: 5.14.1 says "its proof named" without saying whether the contest names the proof or the verifier does (section 3.4, row W3).

**Missing.** The sort of a power (byte: E14's sort; *proposal* in section 4, N3). *No byte could* give "whether this contest counts", "what it does" or "whom it reaches": each is a verifier's or a cMIP's answer. By the header's own test, none of them is a header line.

**The payer.** As in 2.1: a payer who is not the filling holder sees a contest form whose lines look like a buyer's, with no standing behind it.

---

### 2.3 The baker's contest

*Report line 8 (text says): "a holder of the baker's rights contesting Terms for another envelope of the same work (with Envelopes)". Suite step 2.1c: "A fan uploads a copy of the song as a bake of its own and signs a price tag on it".*

**The acts, in the order published:**

1. [WB], [B], [WT], [T] as in 2.1, by [S]: the baker.
2. [WB2], a Text act by [X]; [B2], a bake by [X]: media [M], work [W] (the same work hash), locked (*stand-in*, Envelopes).
3. [WT2], a Text act by [X]; [T2], Terms by [X]: parties 1 [X] (signer), 2 a spot under [k5]; `body` [WT2]; `envelope` and `envelope_at` [B2]; `condition` empty.
4. (a) [CS], [S]'s contest: kind `contest`, `terms` [T2], `previous` none, `relies_on` [B].
5. (b) First [AS], [S]'s assent to [T2], filling spot 2 (the baker buys the copy), then [CS'], a contest: `terms` [T2], `previous` [AS], `relies_on` [B].
6. (c) [CS''], within [T]: kind `contest`, `terms` [T], `previous` [S]'s last act in [T], `relies_on` [T2], [B2].

**[WB2]'s header against [B2]**: as for [B], signer [X], and every line matches. **[WT2]'s header against [T2]** (Money and D lines left out, `stand-ins.md`, S2):

```
MOR header
act 1
signer: [X]
kind: Agreements, Terms
text: this text, directly, by body
chain: envelope_at [B2]
parties: party 1, signer [X]; party 2, spot, under [k5]
ending: empty
envelope: [B2]
MOR header end
```

Every line of [T2] matches its block. The header holds a true record of a sale of [X]'s bake.

| Shape | [CS]'s lines | Standing (5.14.1, the verifier's) | Said |
| --- | --- | --- | --- |
| (a) | C2 [S]; C3 contest; C4 through [T2]; C5 terms [T2]; relied on [B] | [S] is no party of [T2] and holds no filling: **not shown** as an act of the agreement | the baker's word is shown and does nothing; [S] is, by his "Who may contest", "a nobody" in [T2] |
| (b) | C2 [S]; C3 contest; C4 through [T2]; C5 terms [T2]; relied on [B] | holds a filling of spot 2, if [k5] answers valid: counts | the baker gains standing by buying the copy, and the contest stays shown, doing nothing unless a K7 kind or a K1 reading gives it effect |
| (c) | C2 [S]; C3 contest; C4 through [T], by terms; C5 terms [T]; relied on [T2]; relied on [B2] | [S] is a known party of [T]: counts | it counts within the baker's own agreement, which [X] never reads. C5 writes [T2] and [B2] as "relied on", faithful to the field (5.13.2); what **misleads in part** is naming them in `relies_on` at all, since the baker names them to contest them (W9) |

**Where a lie would show.** [X]'s words saying "the original, by its maker" sit over a bake signed by [X] (C2 in [WB2]), and over the same work hash [W] that [B] carries (V2). A person who holds both texts sees two bakes of one work by two signers. Nothing in [B2] names [B], so a person holding only [WB2] and [WT2] sees nothing.

**Silent.** Who holds the baker's rights (Envelopes' rules for the holder, at `envelope_at`; *stand-in*, Envelopes). Which bake of [W] came first. Whether [S] contested.

**Missing.**

- *Who holds the baker's rights for [W].* No byte in [B2] or [T2] names it. Envelopes' rewrite could add one only for [B2]'s own chain. *Inferred*: a field naming another signer's bake cannot be required of [X].
- *Which bake came first.* No byte could fill it. It is an answer of order or of absence across bakes that do not name one another (5.13.3: "never that an act came before one that does not name it"), so by the header's test it is not a header line.
- *Whether a baker's contest reaches [T2]'s buyers.* No byte could fill it. It is a cMIP's answer (line 14).

**Where the baker's claim lives (corrected after check F1; the first text was headed "Breaking").** As P14 leaves it, 5.14.1 gives the baker's contest within the re-uploader's Terms no standing unless the baker buys. *Text says*: draft 26 routes the baker's rights to Envelopes: §4.2 `envelope` and `envelope_at` are "Read by: the baker's rules, in Envelopes (§2)", `envelope_at`: "What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)"; §2: Envelopes is "where the rules for the baker's rights are written". So 5.14.1 was never where the baker's claim lives, and nothing breaks there. *Inferred*: the handover asks for "the baker's contest" as a cMIP on 5.14.1 (report line 7, quoted in 2.2: "each a cMIP on draft 26's contest (5.14.1), a K7 kind or a power of sort `contest`"). Within 5.14.1, shape (a) cannot be that cMIP, shape (b) asks the baker to pay the re-uploader, and shape (c) is never read by [X]'s buyers; outside it, the baker's claim is Envelopes' (*stand-in*, Envelopes). Section 4 asks him (N1).

**The payer.** The same as in 2.1.

---

### 2.4 The referral

*The ledger, "The header's lines, one by one", the referral (29 November, 10:59–11:07), text says: "So, she needs to join. / The scenario that created the referral was simpler. Offer on my feed, I hit repost and now the people I broadcast to can see it. That was enough to get the share", then "To be investigated building above the core". Arrived at (to check): "The proof is a knot: the buyer's signed yes names the act that brought them (a repost), and a referral cMIP reads it".*

**(a) A repost fills the referrer's spot.**

1. [WR], a Text act by [S]: the offer's words, with its header.
2. [TR], Terms by [S]: parties 1 [S] (signer), 2 a spot under [k5] (a buyer), 3 a spot under [k5r] (a referrer); `body` [WR] with [k1]; `condition` [k4]; an amount (`stand-ins.md`, S3).
3. [RP], [G]'s repost: a reference to [TR] (Envelopes draft 12's references, *stand-in*, Envelopes). It carries a knot to [TR] (5.13.1 reads "the layer below's `prev` and `refs`").
4. [AY], [Y]'s assent: kind `assent`, `terms` [TR], `previous` none, `relies_on` [RP].
5. [Y]'s payment and the cut's payout: Money (`stand-ins.md`, S3).

**[WR]'s header against [TR]** (Money and D lines left out):

```
MOR header
act 1
signer: [S]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [S]; party 2, spot, under [k5]; party 3, spot, under [k5r]
ending: conditions exist under [k4]
MOR header end
```

| Act | Its lines | Against [WR] | Said |
| --- | --- | --- | --- |
| [TR] | as block 1 | match, line by line | |
| [RP], the repost | none: the routes table gives a repost no route, and it finds no text (*stand-in*, Envelopes) | nothing | **silent**: the act that fills [G]'s spot carries no header line |
| [AY] | C2 [Y]; C3 Agreements, Statement, assent; C4 through [TR], by terms; C5 terms [TR]; relied on [RP] | nothing compared: common lines shown | **silent** on which of spots 2 and 3 [AY] fills. **Shown, not compared**: the repost that brought her, as a fingerprint, with no signer |

**Where a lie would show.** [S]'s words saying "bring a buyer and get a cut" over Terms with no referrer spot: A1 shows two parties and one spot. Words naming [G] as a partner over a spot: A1 shows "spot", not "signer [G]".

**Silent.**

- Which repost brought the buyer. It is shown on [AY]'s C5 as "relied on [RP]", a fingerprint, compared with nothing, and the repost's signer [G] is not on any line of [AY].
- Which spot [AY] fills. A1 shows two spots, both "spot, under" a cMIP, told apart only by the fingerprint [k5] or [k5r] and their D groups. A role carries no label (encoding 3, E10, "A role carries no label. **[lead]**").
- What the referrer is owed. That is the words, [k5r]'s parameters, and the cut's payout (`stand-ins.md`, S3).

**Missing.**

- *For [Y], who brought her.* The byte exists: [AY]'s `relies_on` entry. The header shows it as a fingerprint only. A `mid` of the repost's signer would come from another act's byte (the repost's outside field 0), and the template writes an act's lines from its own fields. *Inferred*: so by the template, this cannot be a line of [AY]. A client may show [RP]'s signer beside it.
- *For [G], what her repost earns.* Bytes exist in [k5r]'s parameters and in the words. Only [k5r] reads parameters ("which only that cMIP reads", 5.10.1), so a tool cannot translate them without the cMIP's own reading. *No byte a tool can read today*: a line would need Development to give a cMIP a human form for its parameters (Development's rewrite; `stand-ins.md`, S6).
- *For [G], whether anything counts in her name.* No byte could: it is the verifier's answer. Note, though, that the core is unclear here, on a narrower point than protection (section 3.4, row W1): 5.10.6's protection attaches to the filling; whether anything counts in her name without an assent of hers (5.10.3, 5.4.3) is what the text leaves open.

**(b) The referrer assents first.** [AG], [G]'s assent: `terms` [TR], filling spot 3; then [RP]; then [AY] naming [RP]. [AG]'s lines are common lines only, shown, and as silent as [AY]'s on which spot. Her filling holds an assent, so 5.4.3's exception reaches her. *Inferred*: this is the safer shape for [G], and the header shows the two shapes the same way on [WR]: A1 "party 3, spot, under [k5r]".

**(c) The referrer is a partner.** [TR] names party 3 as "signer [G]". A1 shows it. [G] is a known party, bound by the ending condition, with a say in the ending (5.5.2(e)). She signs her assent, and the Terms are complete only with it (5.4.1, by default). The header shows exactly this difference (A1). That is the line doing its job.

**The header's "No line" list in this case.**

- *A referral* (no line; his "No line. / The referral is definitely something Dubsar will need to investigate."). The cost: in shape (a), the only trace of the referral is the C5 entry of [AY]. On Money draft 14's model (a referral field in the payer's claim, `stand-ins.md`, S3), the payer signs a field no line shows. The person cannot see, from any header, that the yes she signs routes a cut to someone, nor to whom.
- *The payer.* The proof is "the buyer's yes". If a friend pays for [Y], the yes is [Y]'s and the payment is the friend's. No line shows the person who paid that the referral rests on someone else's yes.

---

### 2.5 Shares and how they move

*The ledger, "Shares and how they move are the cMIPs'" (28 November, 13:53–13:55), his words: "Here again, we”re talking shares and how they move. Nothing in the core answers this. It’s all in the cMIPs". Suite steps 1.9d, 1.9h, and `stand-in: stake and transfer`.*

**(a) Holders as known parties; a share lowered by a new agreement.**

1. [WO], a Text act by [h1]; [O], Terms by [h1]: parties 1 [h1], 2 [h2], 3 [I] (signers); `body` [WO] with [k1]; `condition` empty. The shares are in the words and in [k1]'s parameters.
2. [AO2], [AO3]: the assents of [h2] and [I].
3. Later: [WO'], a Text act by [h1]; [O'], Terms by [h1]: parties 1 [h1], 2 [h2], 3 [I]; `body` [WO']; `closing_pointer` [O] (*no byte today*: encoding 3, open item 14); the words lower [I]'s share.
4. [AO'2], [h2]'s assent to [O']. [I] signs nothing.

**[WO']'s header against [O']:**

```
MOR header
act 1
signer: [h1]
kind: Agreements, Terms
text: this text, directly, by body
chain: no longer valid [O]
parties: party 1, signer [h1]; party 2, signer [h2]; party 3, signer [I]
ending: empty
MOR header end
```

| Line | [WO'], block 1 | [O'], from its fields | Compared |
| --- | --- | --- | --- |
| C5 `chain` | no longer valid [O] | `closing_pointer` [O]: *no byte today* | match, once the key exists. *Form* (corrected after check F1): the special entry is written in place of its field's name, as this walk writes `relied on [CL]` in 2.1, so the walk is consistent with itself; the other reading, `closing_pointer no longer valid [O]`, is open (section 3.5) |
| A1 `parties` | as written | `parties` | match |
| A3 `ending` | empty | `condition` absent | match; the client may write "every known party, by default" beside it |

**Misleading in part: the field says more than the act does.** C5 writes "no longer valid [O]". *Text says* (§3.3, **Closing pointer**): the field "says two things, and no more: that agreement is no longer valid, and it once existed": the line writes what the field says. *Text says* (5.5.4): a closing pointer "closes the agreement it names only where its signatures meet that agreement's ending condition". [O]'s ending condition is the default, every known party, [I] among them, and [I] has not signed [O']. So [O] is not closed. *Text says*, one thing more (check F1): [O'] names [I] as a party and lacks [I]'s assent, so [O'] is "not shown" as complete (5.4.1), and a pointer "counts once those Terms are complete (5.4.1), and not before" (5.5.4): the pointer does not count at all yet. (The suite's words, "in force among its signers… and the old agreement goes on", are the suite's; "in force" is not draft 26's, W10.) The header's own "No line" list says it never carries "whether an act is valid". *Inferred* (check F1): the gap is between what the field says and what the act does, not a header error in the strict sense; a person reading [WO'] in isolation reads it as the end of [O]. Kept as a question for the MOR lead (question 7).

**Silent.** Each holder's share, before and after (the words; [k1]'s parameters). Whether [O] is closed (the verifier's, 5.5.4).

**Missing.**

- *The share.* It is needed to decide: [h2] signing [O'] decides on [I]'s share and on her own. The bytes are a cMIP's parameters or the words, with no byte a tool can read today (as for the referrer's cut; `stand-ins.md`, S4 and S6).
- *Whether the pointer closes [O].* No byte could: it is the verifier's answer, shown beside the line.

**(b) A share held through a spot.** [O2], Terms by [h1]: parties 1 [h1], 2 a spot under [k5s] (an investor's share). [I] fills it by her assent [AI]. A later [O2'] with a closing pointer to [O2] reaches nothing of [I]'s (5.10.6: "No ending of the agreement, no new agreement, and no closing pointer reaches a filling in any way"). The header of [WO2'] writes "no longer valid [O2]" whatever the ending condition answers, as the field says (§3.3), and nothing on it says that [I]'s filling stands. **Misleading in part** again, more so: even where the pointer closes [O2], it never reaches [I]'s filling; the gap is between the field and what the act does (a question for the MOR lead, question 7). *Inferred*: an investor reading [WO2'] reads her share as ended.

**(c) A share passed by a transfer** (steps 1.4, 1.9h). *Inferred*: draft 26 has no transfer. Two builds of `stand-in: stake and transfer` are open (section 3.4, row W5):

- (c1) two Statements of a K7 kind "transfer" within [O], one signed by [I] and one by the buyer [Y2] (encoding 3, E24: "The core has no act signed by several at once"; corrected after check F1, the first text said one Statement signed by both). [Y2] is no party of [O]: her Statement counts in her own name (5.6.1(a)); §3.1 **Agreement** makes "every Statement whose `terms` names it" an act of the agreement, party or not. Their lines are common lines plus C3 "under [k7t]". They have no block, nothing is compared, and the share moved shows on no line.
- (c2) a new agreement [TT] between [I] and [Y2], `relies_on` [O]. A1 shows both as signers, and C5 shows "relied on [O]".

The two builds show different lines to the same person, for the same move.

**No byte today**: the closing pointer's key (encoding 3, item 14), so C5's closing-pointer entry cannot be written today at all.

**The header's "No line" list in this case.** *The payer*: a share's payout goes to a holder, and the payer of the sale is not on the share's acts (`stand-ins.md`, S4). *A referral*: not used.

---

### 2.6 The band and the venue

*His words (28 November, 15:31–15:33, the ledger, "An agreement that acts as a party ends only with those it owes"): "That agreement cannot come to an end unless all parties agree. (Unknown parties excluded, they remain covered by terms)". The report's line 13, text says: "under the default of 5.5.2(e), an ended party agreement can leave the other unable to end", and the MOR lead's answer of 02:40: "no core change; the venue foresees it in its own deal's ending condition".*

**The acts, in the order published:**

1. [WA], a Text act by [a1]; [A], the band's Terms by [a1]: parties [a1], [a2], [a3] (signers); `powers`: (`assent`, [k3]); `condition` [k4a]; `body` [WA] with [k1].
2. The assents of [a2] and [a3] to [A].
3. [WV], a Text act by [N]; [V], the venue's Terms by [N]: parties 1 [N] (signer), 2 the agreement [A]; `body` [WV] with [k1]; `clock` [c]; `condition` empty (a) or [k4v] (b).
4. [SA], the band's assent to [V], signed by [a1]: kind `assent`, `terms` [V], `for` [A], `under` [A].

**[WV]'s header against [V] and [SA]** (shape (b); D groups left out, `stand-ins.md`, S6):

```
MOR header
act 1
signer: [N]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [N]; party 2, agreement [A]
ending: conditions exist under [k4v]
clock: [c]
act 2
signer: to come
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
for: [A], under [A]
MOR header end
```

| Line | [WV], block 2 | [SA], from its fields | Compared |
| --- | --- | --- | --- |
| C2 `signer` | to come | [a1] | **not in the header**: who signs for [A] is [k3]'s answer |
| C3 to C5 | assent; through act 1; terms act 1 | `kind` assent; through [V]; `terms` [V] | match |
| A2 `for` | [A], under [A] | `for` [A], `under` [A] | match; beside it, the verifier's answer under [k3] |

Block 1 against [V] matches line by line, as in the companion's 2.3.

**(a) The default ending.** A3 reads `ending: empty`, and a client may write "every known party, by default" beside it. *Text says*: the known parties are [N] and [A] (5.5.2(e): "A party named as an agreement is among them whether or not it has ever signed"). [A] signs only through Terms "complete (5.4.1) and not ended (5.5.3)" (5.1.2). *Inferred*: once [A] has ended, nothing can ever sign in [A]'s name, and [V]'s ending by default is **not shown**, "the missing act may exist" (5.5.2(e)): the verifier's word is never "cannot", though no act in [A]'s name can then count. The label "by default" is true. **Misleading** in effect: the venue reads a way out that the band's ending can take away, and no line says that its ending needs a party that may stop existing.

**(b) [k4v] foresees the band's end.** A3 reads "conditions exist under [k4v]", and D3 shows "Agreements K4" (`stand-ins.md`, S6). Whether [k4v] lets [N] end alone once [A] has ended, or after the last concert on [c], is in [k4v]'s parameters and text. **Silent** on all of it. *Inferred*: the venue wrote [k4v], so the venue knows it. The band's members, deciding to sign [SA], see only a fingerprint.

**(c) The band changes who it is** (step 3.9al). [A2], a new band's Terms with `closing_pointer` [A]. [V2], a new venue deal naming [A2], with `closing_pointer` [V]. Both headers write "no longer valid" (section 2.5's row again: what the field says, and the gap to what the act does). The venue's renewal shows in [WV2]'s A1 as "agreement [A2]", a new root. *Inferred*: a person comparing [WV] and [WV2] sees the root change and no name; the band's name is "written in no field" (step 3.9al). The header shows this as it should.

**Where a lie would show.** [WV]'s words naming [a1], [a2] and [a3] as the venue's parties, while A1 shows "agreement [A]" (as the companion's 2.3). Words saying "the venue may end alone if the band dissolves" over A3 `empty`.

**Silent.** Whether [A] is ended (the verifier's). What [k4a] and [k4v] read. Who signs for [A] (`to come`). [A]'s members, which are on [WA]'s header and not on [WV]'s.

**Missing.**

- *For [N], whether its deal can be ended if [A] ends.* No byte in [V] holds it under (a). Under (b), it is in [k4v]'s parameters, with no line (Development; `stand-ins.md`, S6).
- *Whether a K4 cMIP may ask the grammar's answer on another agreement's ending.* It is given that agreement's acts (§6, preamble: "the acts held"); whether it may ask the grammar's own answer on [A]'s ending, as K2 "may ask whether an assent in a given name counts", is a core question, not a line (section 3.4, row W4).

**No byte today**: the closing pointer's key (shape (c)); the D groups.

**The header's "No line" list.** *The payer*: the venue pays the band. The payer takes no line, and the receiver is a Money line (`stand-ins.md`, S5). *A referral*: not used.

---

## 3. Silent, missing, misleading

*Each row cites the header line and draft 26's rule it rests on. "Case" is the section above.*

### 3.1 Silent: where the header says nothing, and what the person cannot see

| Case | Header line or rule | What the person cannot see |
| --- | --- | --- |
| 2.1 | C3 to C5 of an assent with no block (the lead's answer 8); §4.3, an assent's `content` empty | which spot [AY] fills, and by which proof |
| 2.1 | V5 on [D], not in the header (against [WB]'s block) | whether the key delivery follows the payment |
| 2.1 | no line for `powers`' sort; 5.14.1 | whether the buyer's contest can do anything |
| 2.2 | 5.14.1, the verifier's answer | whether a contest counts (standing), whom it reaches, who answers it |
| 2.2 | 5.14.1, "its proof named" | which filling a contest rests on |
| 2.3 | V2 in two texts; no knot between [B] and [B2] | which bake of [W] came first; who holds the baker's rights (Envelopes) |
| 2.4 | the routes table: no route for a repost | the repost that fills the referrer's spot carries no header line |
| 2.4 | C5 of [AY], shown, not compared | which repost brought the buyer, except as a fingerprint; its signer |
| 2.4 | A1, "spot, under" twice; E10, no label | which of two spots the buyer's assent fills |
| 2.5 | A1, A6: no share line; §5.9.2 "Anything more… is in the words and the cMIPs" | each holder's share, before and after |
| 2.5 | C5 `closing_pointer`; 5.5.4 | whether the old agreement is closed |
| 2.6 | A3 `conditions exist under`; 5.5.2 | what [k4v] reads, and whether the venue can end alone if the band ends |
| 2.6 | C2 `to come`; 5.1.2 | who signs for the band |

### 3.2 Missing: where a person lacks a line to decide

| Case | What is lacking | The byte that would fill it | A header line? |
| --- | --- | --- | --- |
| 2.1, 2.2 | whether a contest under these Terms can do anything | a power's sort, `powers` key 7, E14: **exists today** | yes, by the test; *proposal*: show the sort in D1's form (N3) |
| 2.1, 2.4 | which spot an assent fills | **no byte today**: a field of the assent naming the role's position (Agreements) | yes, once the byte exists |
| 2.1 | whether a key delivery answers a payment | **no byte today**: a field of the key delivery (Envelopes' rewrite, *stand-in*) | unclear: whether a person decides on it is unclear (the key release is defined before the offer) |
| 2.1 | who is paid, on the Terms' side | none in Agreements since the clean pass; Money's rewrite (`stand-ins.md`, S1) | Money's |
| 2.3 | who holds the baker's rights for a work | **no byte today** in [B2] or [T2]; Envelopes' chain at `envelope_at` only for one's own bake | partly: only for the bake's own chain |
| 2.3 | which bake of a work came first | **no byte could**: an answer of order across acts that do not name one another (5.13.3) | no, by the header's own test |
| 2.4 | who brought the buyer, by identity | the repost's signer, another act's byte | no, as the template writes lines from an act's own fields; a client may show it beside |
| 2.4, 2.5, 2.6 | the referrer's cut, a share, what a spot or an ending condition asks | a socket's parameters: bytes only the cMIP reads (5.10.1, §4); **no byte a tool can read today** | only if Development gives cMIPs a human form for their parameters (`stand-ins.md`, S6) |
| 2.2, 2.5, 2.6 | whether a contest counts, a pointer closes, a party agreement has ended | **no byte could**: verifier's answers | no, by the test; shown beside |

### 3.3 Misleading: where the header leads a person wrong, or a field says more than its act does

*The first two rows are restated after check F1: in each, the line says what its field says; the gap is between the field and what the act does. They are kept as questions for the MOR lead (questions 5 and 7), not as header errors in the strict sense.*

| Case | Line | How it misleads | The rule it meets |
| --- | --- | --- | --- |
| 2.5(a), 2.5(b), 2.6(c) | C5, `closing_pointer` written "no longer valid" | the line writes what the field says (§3.3: "It says two things, and no more: that agreement is no longer valid, and it once existed"), from the bytes, whatever the verifier answers; the act closes only where its signatures meet the ending condition, and none reaches a filling | §3.3; 5.5.4; 5.10.6; the header's "No line" ("whether an act is valid") |
| 2.1, 2.2, 2.3(c) | C5, `relies_on` written "relied on" | the line writes what the field means (5.13.2); a contest naming what it contests in `relies_on` reads as relying on it: the question is the field chosen (W9), not the line | 5.13.2: a naming in `relies_on` "says that what it names still stands, and is relied on" |
| 2.2(d) | C2 to C5 of a contest by one with no standing | the same lines as a buyer's contest: an act within the Terms, finding their text | 5.14.1: "not shown" as an act of the agreement |
| 2.2(c) | C3 "under [k7c]" | a contest made as a K7 kind never reads "contest", and may not be one for 5.14.1 | 5.14.1, §4.3 `kind` |
| 2.6(a) | A3 `empty`, labelled "every known party, by default" | reads as a way out that the party agreement's ending can remove | 5.1.2; 5.5.2(e) |
| 2.1 | A7 "at how many: empty" | every Terms reads `empty` until the K9 key exists, so a true "two suffice" and a lie look alike | 5.8.3; encoding 3, item 15 |

### 3.4 Across all cases: where two Dubs could fill the same case differently

*Where the core or the header is unclear enough that two builders, each reading carefully, would write different bytes or different lines for one case. Inferred.*

| Row | Cases | What is unclear | Two fillings | Text |
| --- | --- | --- | --- | --- |
| W1 | 2.4(a) | whether anything counts in the name of a holder whose filling's proof holds no assent of hers (narrowed after check F1: 5.10.6's protection attaches to the filling, and 5.14.1's standing to a filling answered valid) | one Dub fills the referrer's spot by the repost alone; another asks her assent first (2.4(b)) | 5.4.3, 5.10.3 ("What counts in their name is their own assent"), 5.10.6 ("by the assent its proof holds"); §3.2 **Fill** |
| W2 | 2.2(c) | whether a K7 kind made to contest is a contest for 5.14.1 | kind `contest` (C3 "contest", standing read) against a K7 kind (C3 "under [k7c]", standing perhaps not read) | 5.14.1; §4.3 `kind` |
| W3 | 2.2, 2.3 | "its proof named": by the contest or by the verifier | a contest naming the filling's proof in `relies_on` (a C5 line) against one naming nothing | 5.14.1 |
| W4 | 2.6(b) | whether a K4 cMIP may ask the grammar's answer on another agreement's ending (narrowed after check F1: it is given that agreement's acts, §6 preamble, "the acts held") | [k4v] asking whether [A] is ended under [k4a], against [k4v] reading [A]'s acts by its own rules, or ending by clock only | §6, preamble; K2's and K4's rows |
| W5 | 2.5(c) | what a share transfer is | a K7 Statement within the ownership agreement, by a non-party, against a new agreement between seller and buyer: different lines for one move | 5.6.1(a); "Shares and how they move are the cMIPs'" |
| W6 | 2.2(b), 2.4 | D1's "the field's name" for an entry of a list | "in powers" against "in powers, entry 1": two tools writing different values, which a client reads as "not matching" | the header, D1; the companion's "in parties, party 3" |
| W7 | all | the order of lines in a block | rule 4 of the least form (C2 before C3) against the companion's examples (`kind` before `signer`); matching is by value, but two tools' texts differ | the header, "The least form", rule 4 |
| W8 | 2.6 | whether "an agreement that acts as a party ends only with those it owes" is a core rule | the suite's step 3.9al reads it as draft 26's 5.5.6, which P14's text does not have; DubLaw reads it as the venue's ending condition | suite v38, 3.9al; the report, line 13 |
| W9 | 2.1, 2.2, 2.3 | how a contest names what it contests | `relies_on` ("relied on" on C5), `settlement` ("settlement" on C5) or `content` (no line, and perhaps no knot) | 5.13.1 ("never in an act's content"); 5.9.1; 5.13.2 |
| W10 | 2.1 | Terms carrying encoding 3's key 10 (`receiver`) | a tool that keeps it writes M1 on the Terms, while draft 26 makes such Terms not an Agreements act | draft 26, §4; encoding 3, item 19 |

### 3.5 Where walk A and walk B differ in form: open

*Check F1 found that, where the two walks overlap, they agree on substance and differ on three forms. None is settled by the texts; each is named once here, and in walk A, as open.*

1. **How C5 writes a closing pointer.** Walk A: `chain: no longer valid [T]`; this walk, as first written: `chain: closing_pointer no longer valid [O]`, while it wrote `relied on [CL]` without its field's name. *Text says*, C5: "`mact` for each entry, after its field's name; an entry of `closing_pointer` written `no longer valid`, an entry of `relies_on` written `relied on`". Whether the special word takes the field's name's place or follows it is not said. This walk now writes both special entries in the field's name's place, as walk A does, so that it is consistent with itself; the form stays open.
2. **Whether D1 can be written today.** Walk A writes D1 from the socket's spec hash; this walk, as first written, said no D line "can be written from bytes today". *Inferred* (check F1): D1 can be written today (encoding 3, E7: a socket is "a cMIP and its parameters", the cMIP today a spec hash, shown as `mspec`); D3 and D4 cannot (the routes table, Development: "none today"). This walk keeps D1 in `stand-ins.md`, S6, beside D3 and D4.
3. **Whether the Terms side has an M1 line.** Walk A's stand-in S-L6 wrote a `receiver` line on the Terms' block; this walk writes none (S1). *Text says*: §4.2 gives Terms no `receiver`; §4: a field "these tables do not give" makes the act not an Agreements act. This walk's reading holds for today; walk A's S-L6 is corrected to it.

---

## 4. Questions

### For the MOR lead, in one batch

*Each with DubWeb's lean,* inferred.

1. **A filling with no assent.** Where a repost fills a referrer's spot (2.4(a)), the filling's proof holds no assent of its holder. 5.10.6's protection attaches to the filling ("no closing pointer reaches a filling in any way"); 5.4.3 and 5.10.6 count the Terms "by the assent its proof holds", and 5.10.3 says "What counts in their name is their own assent". Does anything count in her name, and the Terms toward her in the known parties' names, without an assent of hers? (Narrowed after check F1.) *Lean*: the question is his ("To be investigated building above the core"); until then, DubLaw builds the referrer's spot as shape (b), her own assent first.
2. **"Its proof named"** (5.14.1). Is it named by the contest (in `relies_on`, so a header line) or by the verifier in its answer? *Lean*: by the verifier; the contest needs no field for it.
3. **A K7 contest kind.** Is a Statement of a K7 kind, made to contest, a contest for 5.14.1's standing? *Lean*: 5.14.1 reads kind `contest` only. A K7 kind for contests should be read with it, as "a K7 kind" is named in the same rule, but only on the lead's word.
4. **Knots in `content`.** 5.13.1 says "never in an act's content", while `content` is a field (key 3) that may hold a fingerprint (§4.3). Is a fingerprint in a contest's `content` a knot? *Lean*: no; a contest names what it contests in `relies_on` or `settlement`.
5. **`relies_on` for a contest.** A contest naming what it contests in `relies_on` "says that what it names still stands, and is relied on" (5.13.2), which is the opposite of what the contest means. *Lean*: name it in `relies_on`, and ask the header session for a contest's C5 form ("contested", for a Statement of kind `contest`), since no field is added.
6. **A K4 cMIP asking another agreement's ending** (2.6(b)). A K4 cMIP is given "the acts held" (§6, preamble), so [k4v] is given [A]'s acts. K2 "may ask whether an assent in a given name counts"; K4 has no such clause. May [k4v] ask the grammar's own answer on whether [A] is ended under [k4a]? (Narrowed after check F1.) *Lean*: yes, as acts held and a cMIP's own text; worth a sentence in K4's row.
7. **The header's C5 form for a closing pointer.** "no longer valid" is what the field says (§3.3), the pointer's claim, while the header never says "whether an act is valid"; the gap is between the field and what the act does (5.5.4). *Lean*: for the header session, write it "closing pointer" with the root, and let the verifier's answer stand beside it.
8. **The suite's 5.5.6.** Step 3.9al and a core component cite "draft 26's 5.5.6", deleted by the clean pass. Does "ends only with those it owes" stand in the core, or only as the venue's own ending condition (the answer of 02:40)? *Lean*: the venue's, as the report's line 13 has it; the suite's next pass should cite it so.
9. **D1's field name for a list entry** (`powers`, a role in `parties`). The header gives no form. *Lean*: "in powers, entry n, sort s" and "in parties, party n", for the header session.
10. **Encoding 3's Statement key 0** is still required in the bytes (`agreement`), while draft 26 §4.3 gives no `agreement`. *Text says*: encoding 3's open item 19 already holds the MOR lead's answer 12 on it: "the codemeister retires it". *Lean*: for the codemeister (open items 16 and 19); not a header line either way.
11. **Header A1 against encoding 3's open item 23** (check F1). Item 23 says "The header's line A1 still shows a spot's sort and `what`"; A1 in the header, draft 1, at 96bd525e, shows `spot`, `under` and the cMIP only. One of the two texts is behind the other. *Lean*: item 23's sentence is stale; for the scribe.
12. **Encoding 3's key 10 against draft 26 §4.2** (check F1). Encoding 3's CDDL still lists `? 10 => receiver`, and open item 19 says "a checker of this text reads them as encoding 3 before P11 did"; §4.2 gives Terms no `receiver`, and §4 makes an act carrying a field "these tables do not give" not an Agreements act. The checker and the grammar disagree today (W10); the header's M1 row still names key 10. *Lean*: for the codemeister, retire key 10 with Money's rewrite, and until then a checker gives it as §4 does.

*Questions 11 and 12 were added by the correction of check F1 (session G); they are findings for the MOR lead, not findings of this walk.*

### For Nobody, allegedly, one at a time

*N1, first.* **Is the baker "a nobody" in a re-uploader's agreement?** By your "Who may contest" ("Initially, it was agreed that only a buyer could make one. So, that means that an unknown party that has signed and fulfilled its end can, a partner can, but a nobody cannot."), a baker who neither signed nor bought the re-uploader's Terms has no standing there. The baker's contest then cannot be a contest within those Terms (2.3). *DubWeb's lean*: yes, the baker is a nobody there. The baker's claim lives in Envelopes' rules, where draft 26 already routes it (§4.2 `envelope`: "Read by: the baker's rules, in Envelopes (§2)"), and in the baker's own agreements, and DubLaw builds the baker's contest there.

*N2, after N1.* **Does a referrer need to sign anything for what the Terms promise her to count in her name?** In the simple scenario you described, the repost alone fills her spot. On draft 26, her filling holds no assent of hers (2.4(a)); the filling is protected from what follows (5.10.6), and what is unclear is whether anything counts in her name without her assent (5.10.3). *DubWeb's lean*: her repost is her signed act, and it names the Terms. She should be protected as a holder of a filling, and the core should say so in one sentence, on the MOR lead's word.

*N3, after N2.* **Should the header show a power's sort?** A buyer cannot see, from the Terms' header, whether a contest can do anything, because a power's sort has no line, though its byte exists (2.2(b)). *DubWeb's lean*: yes. D1 for an entry of `powers` should read "in powers, entry n, sort contest" (a proposal, for the header session).

---

## 5. What could not be walked, and why

- **Money's acts and the price**: the payment, the receipt, the settlement, the referrer's cut, a share's payout, the venue's fee. Money's redraft is next. Walked only as stand-ins (`stand-ins.md`).
- **The D groups**: Development's act type and its fields 2 and 7 have no byte on draft 26's route. Walked only as stand-ins (`stand-ins.md`, S6).
- **The repost's own layer**: whether it is an Envelopes reference or a Text act, and whether it ever finds a text. It waits on Envelopes' and Text's rewrites. Walked as "no route".
- **Key delivery as a service**: who releases the key, and on what. That is the words and a Module's. Not walked.
- **Anchoring to [c]**: the clock's layer is not written (draft 26 §7). A4 was compared as an identifier only.
- **Sealed and private acts**: kept closed. None of the cases needed one opened. A private Text act would make C4 unchecked (5.2.2), and that was not walked.
- **Running anything**: no tool writes a header today, no verifier holds draft 26, and nothing was run. Every "match" above is a reading on paper.

**Counts.** Counted by script over the table rows of section 2, on this file as first written, then recounted by hand after the correction of check F1 (session G): 21 cells "match" (used is not checked); 3 rows "not in the header", one of them ([D]'s V5) new (used is not checked); 4 rows marked silent, one of them ([D]) now also not in the header (used is not checked); 2 rows marked misleading ([CY]'s C5 in 2.1; shape (c) in 2.3), both now "misleading in part" (used is not checked). Paragraphs marked silent or misleading outside the tables are not counted here. Section 3 lists them all. Questions for the MOR lead: 12, two of them added by the correction (used is not checked). *A count says a text was applied, never that it works.*
