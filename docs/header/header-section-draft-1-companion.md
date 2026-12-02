# The header, draft 1: the companion

*The scribe's session H1, 29 November 2026, for Nobody, allegedly, and the MOR lead. Beside `docs/header/header-section-draft-1.md`, which holds the rules; this file holds why each line is there, the five scenarios, where the research and the ledger differ, what each layer's rewrite must add, the proposals and the questions. A record of work and a proposal: nothing in it is decided, and no MIR, draft, suite or vector is changed by it. Marks: **TRACED** (to a ledger entry, a reading of the MOR lead, or a field of a text), **COUNTED** (by the check script of stage 4, kept outside the repository), **INFERRED** (the scribe's reading). The scribe's session H2, the same day, brought in his two answers and the MOR lead's twelve; its edits are listed in section 8, "H2".*

**The wish** (Nobody, allegedly, 26 November, 16:46, at the top of `docs/decisions.md`): "We need to change the current wish to updating the core after the findings"

**His warning** (the ledger, ""Not to be used bare", bigger in the prompts", 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**How his words are quoted.** Every quotation of his is copied from `docs/decisions.md` on main, typos kept; every "Arrived at (to check)" line is the MOR lead's reading, not his words, and is cited as the lead's. The lead's ground note is `docs/lead/notes/2026-11-29-ground-for-the-header-draft.md` (pull request 430). The research is `docs/research/header-research.md` on branch `claude/header-research-rd8m5x` (pull request 401), a proposal; where it and the ledger differ, the ledger stands (section 3).

## In plain words

Every act of Envelopes, Money, Agreements and Development finds a text, its human form. The text comes first; the acts come after and point to it. At the top of the text, a tool writes a few lines from the acts' bytes: who signs, what kind of act it is, which text it finds, what it stands on, and the few fields a person decides on (the parties, the ending, the clock, the envelope, the price, the keepers, who receives, the cMIPs used and what they declare they do). A person, or a good client, puts the act's own lines beside the text's lines and sees whether they match. The verifier never reads them.

The section writes that as 22 lines (COUNTED, H2): 5 common to every act, 5 for Envelopes, 2 for Money, 7 for Agreements, and a group of 3 for every cMIP an act uses (Development). It lists 13 act types and how each finds its text: 8 have a route today (the obligation only where its field 4 is present, the price tag only once the bake has its field), 5 have none, and each layer's rewrite adds one, save the vow, whose type leaves, and the encryption key, read as Identity's (section 4). Walking five scenarios (section 2) shows the lines working on who signs, who is paid, which envelope, which ending and which keepers, and shows where they are silent: the spot a buyer fills, whether a key delivery follows a payment, the meaning of the words, and anything the verifier answers.

## 1. Why each line is there

*Each row: the line, the ledger entry it rests on (TRACED), his words quoted from it, and the lead's reading where the line follows it.*

| Line | The entry | His words | The lead's reading it follows |
| --- | --- | --- | --- |
| The header is the client's | "The header is the client's: "cannot lie on these. Verify yourself"" (29 November, 01:33–01:51) | "I never meant it for the verifier. I meant if for the client. It's the human check of the verifier. One end is byte, the other humans."; "The verifier talks MOR. The header offers the clients a tool they can leverage when presenting text associated to acts on other layers."; "What the header does is pick a few fields an say 'cannot lie on these. Verify yourself'"; "Yes, and the bytes are what create the content of both headers." | "the header is the client's, never the verifier's"; "A line with no byte behind it has no place in the template." |
| The test for a line | "The header's test: what is needed to decide" (09:48) | "“what is needed in order to decide must have the human translation of the bytes”" | "what no byte holds (a title, "the latest", "ended", "valid", what the words mean) is never a line" |
| Which acts | "Every act links to a text" (27 November, 23:18–23:19); "Identity and Text need no text link" (29 November, 09:53); "The header's lines, one by one", what a payment fulfils | "One link to force that could be worth it. Link to text. Text being the universal layer with identity it ties it all to the two."; "The link is compulsory, how it is delivered, directly or indirectly may vary"; "Identity does not need it, as it is universal on the protocol. Text does not need a text companion either."; "We also need to be sure that each act as at least a way to find its text" | "Every act of Envelopes, Money, Agreements and Development has at least one way to find its text, directly or through what it names" |
| One template, the MICS's | "The header's form is the MICS's" (27 November, 23:40) | "Going back to the header… so the header is formatted for all MIRs in the MICS, the reason being some thanking an indirect route." | "the header has one form, written in the MICS for every MIR"; "thanking" read as "taking" |
| C1 `act`, C4 `text` | "The header: text first, the act says "find my human form here"" (09:31–09:47) | "So yes, text has to come first, and the other act(s) point to it. What matters is that code act states “find my human form here”" | "each says "find my human form here"" |
| C2 `signer` | "The envelope follows its text, and what its header holds" (09:54–09:58), for the envelope; the lead's gathering, "Common" | "It can be used to check the claim of what is being offered, true." | "Its header lines are its signer, the media, …" |
| C3 `kind` | "The header's lines, one by one", what kind of act it is | "Yes, it shows, but limited to what the core can know" | "the act's layer, type and, for a Statement, kind, in the core's own names only; never a human word for what the acts amount to" |
| C5 `chain` | "The header's lines, one by one": the closing pointer; a Statement's settlement; what a payment fulfils | "The hash chain already provides this though"; "It needs to apply I suspect, because it’s how that act finds a text" | "that line tells "no longer valid" (a closing pointer) apart from "relied on" (`relies_on`)"; the settlement and what a payment fulfils "shown by the chain line" |
| V1 to V4, the envelope's lines | "The envelope follows its text, and what its header holds" (09:54–09:58) | "App prepares both acts, text goes first, envelope follows."; "It can be used to check the claim of what is being offered, true." | "the media, the work hash, the size once unlocked, and whether it is locked or public" |
| V5 `opens` | the same entry | the same | "a key delivery's line says what it opens" |
| M1 `receiver` | "The header's lines, one by one", the receiver line | "Absolutely. So, impersonators have a tougher game to play" | "a receiver line, translated from the field that names the payee, in whichever layer it ends up" |
| M2 `refund route` | "The header's lines, one by one", the refund route | "Yes, even if it is only to check it actually exists." | "that it exists, and through which rail; never that a refund will be made"; the lead's answer 4 (11:55), as H1 leaned: Money's rewrite adds it on the pipeline's side, M2 written from both |
| A1 `parties` | "The header's lines, one by one", whom an act is addressed to | "An agreement can be addressed to someone without addressing the Mor act to the person, si only listing the parties." | "Where a person is chosen, the parties line shows it" |
| A2 `for` | "The header's lines, one by one", on whose behalf, under which Terms | "Well spotted, we were looking at the grant in the wrong direction. It”s more… does the person signing this really acts for the entity it claims… as the useful question."; "Whatever the verifier can do alone is always best." | "one line states the claim … Whether the signer really acts for that entity is the verifier's answer … shown by the client beside the line" |
| A3 `ending` | "The header's lines, one by one", the ending condition | "the core cannot say “these are the conditions” but only “condition exist under cMIPx”" | "or that the socket is empty, the client labelling the default" |
| A4 `clock` | "The header's lines, one by one", the clock | "And clock is a must when clock is used in a condition." | "a clock line wherever a clock is used in a condition" |
| A5 `envelope` | "The header's lines, one by one", the envelope the Terms are for | "Absolutely. It’s the what of the offer." | "an envelope line wherever Terms name one" |
| A6 `amount` (the price line) | "Terms carry the price, in Money's terms" (09:59–10:01) | "Two people sitting down and writing an agreement about a sale will wrote down the price. It’s one of those basic elements, no?"; "Of course the agreement act that needs money, will point to money sockets and use money terms" | "Terms that need money carry the amount as a field, written in Money's own terms … The header's price line translates the Terms' own byte"; "the amount line is written also from Money's amounts, so the price is compared with what was paid" (the lead's answer 3, 11:55) |
| A7 `keepers` | "Keepers: cross verification by default, a socket to lift it" (27 November, 23:52, to 28 November, 00:00); "The header is the client's" | "Agreed, and there is a socket to lift it. (Which needs to be in the header)"; "Not all headers will point to a specific relay, but one used for keepers in agreements will." | "That socket is among what the header carries" |
| D1 and D3, every cMIP an act uses | "The header's lines, one by one", a cMIP in the header; "No authors line", then (11:51–11:52) | "Fingerprint was the first one, its MOR name, then the tasks it uses. The author and its text are not relevant here, and can be found if curious."; "A cMIP that claims to be only about envelopes cannot slide in money code without it showing in the header."; "Yes, that was always the case. But, without the headed only someone that understand code could see the extra tasks, the text was 100% human and therefore possibly 100% false… without the header"; "My fault in my unstructured dumping of thoughts. Should have been, it’s fingerprint aka its MOR name" | "The tasks it declares are its whole reach"; "a cMIP's lines are its fingerprint, which is its MOR name, and every task it uses; no separate name line"; "the socket names the Development act, whose route reaches the text" (the lead's answer 2, 11:55) |
| D4 `fee` | "The header's lines, one by one", a specification's predecessor, fee and kind | "22 yes to the fee, so there is no lies about it." | "a fee line wherever a cMIP an act uses takes a fee"; "the predecessor is in the chain, the kind in the kind line" |
| No title | "No title in the header" (09:49–09:52) | "I lean no title. It’s not something the human needs to rely on. It’s just a replacement for the hash" | "the header carries no title" |
| No authors line | "No authors line" (11:50) | "Parties is what matters I’d say. Do I need to know the name of the lawyer that drafted the contract? Sometimes, but I can find it easily." | "no authors line in the header; the parties line is what matters. The authors stay in the bytes, easy to find for whoever wants them." |
| No Identity lines | "The header's lines, one by one", Identity's lines | "I could have yes, identity needs no text that I can think of. It”s all for the verifier to manage." | "no Identity lines" |
| No recipient, payer, referral, purchase version | "The header's lines, one by one" | the referral: "The referral is definitely something Dubsar will need to investigate."; the recipient, the payer and the purchase version: his "Yes.", "Agreed" and "Ok" to the lead's withdrawals and leans | "no recipient line"; "no payer line"; "no referral line"; "no purchase version line" |
| No grantee | the same, on whose behalf | "So, I lean that the grant does not need to show. I just fail to see why it is needed." | "The grantee and its own agreement … are no decision line" |
| No vault line yet | the same, a vault's limits | "Yes, let’s keep the pots, with their two keys. What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it." | "The header's line for it is read when that grammar is written" |
| The words' header is lines inside the text | "The header: text first …" (09:31–09:47) | "A third act defeats the “both files have the same header”"; "It’s not both files have the same header it “the text file contains all the elements of all the acts it is used for” as we entertain the idea that the writing can be direct, or indirect." | "no companion act for the header"; "The client's check is that each act's lines are found in the text's header" |
| Blocks for the prepared acts; later acts compared through | the same entry, 09:41–09:47 | "The later is all “unknown party” here"; "The key release has been defined before the offer was published." | "Before the text: everything that defines the offer … named in its header by fingerprint. Right after: the Terms and a partner's assent, pointing to it. Later: the unknown party's acts …" |
| Matching is the client's | "A mismatch is the client's call" (10:02–10:03) | "Agreements build from all layer beneath them."; "A good client will refuse them, label it as “not matching” and make it non actionable. But, it”s a client job and decision." | "what a client does on a mismatch is the client's job and decision, not a rule of the core" |
| The header first | "The header first" (01:12) | "I think this header needs to be defined first. So all work on layers can benefit from it when running scenarios" | "the header is defined before the layers' rewrites go on" |

**The fields each line translates** are TRACED to the texts read only for them: Envelopes draft 12, Part three (the act; Bake, type 0; Key delivery, type 1; Encryption key, type 4; Vow, type 5); Money draft 14, Part three (types 0 to 5, the vault, the clock); Development draft 12, Part three (the specification's fields 0 to 13); Agreements draft 26 after the clean pass, §4.2 and §4.3, with encoding 3's keys, on branch `claude/draft-26-outline-vbtvu7` (pull request 292). Draft 26's 15 fields marked "(may be the header's: see Development)" are: Terms `parties`, `authors`, `body`, `relies_on`, `closing_pointer`, `completion`, `powers`, `keeper`, `envelope`, `envelope_at`, `condition`; Statement `terms`, `kind`, `relies_on`, `settlement` (COUNTED). Of them, the template gives a line to `parties` (A1), `condition` (A3), `keeper` (A7), `envelope` (A5), and shows `body` as C4, `relies_on`, `closing_pointer`, `envelope_at`, `terms` and `settlement` in C5, `kind` in C3, and the sockets `body`, `completion`, `powers` in D1 groups; `authors` takes no line (his "No authors line", 11:50). Of the two the report left unmarked, `clock` takes A4; `previous` takes none (INFERRED: a signer's own line, as the template says of `prev`).

## 2. The five scenarios

*Each is walked as a client walks it, both sides written out: the text's header as its lines, then each act's lines as the template gives them from its fields, compared line by line. Ids are letters in brackets; no hash, key or address. A line marked "(no byte today)" rests on a field a layer must add (section 4); the tool could not write it today, and is shown writing it as the rewrite would let it. All INFERRED, from the section and the fields TRACED in section 1.*

**The letters.** Identities: [S] a seller who uploads a file; [P] a payment specialist; [Y] a buyer; [V] a cMIP's creator; [a1], [a2], [a3] a band's members; [N] a venue. Keepers [q1], [q2], [q3]; a clock [c]. Specifications: [M] a media module; [U] a unit; [L] a rail Module; [k1] a body's cMIP, [k2] a completion cMIP, [k3] a power's cMIP, [k4] an ending condition's cMIP, [k5] a spot's cMIP, [k9] a keepers' cMIP. Other fingerprints: [w] a spot's `what`, [W] a work hash.

### 2.1 His locked-file purchase

His order (the ledger, 09:41–09:47, and 09:54–09:58): the envelope's text, then the envelope; the agreement's text, then the Terms and the partner's assent; later, the buyer's acts and the services carrying out what was defined. "The key release has been defined before the offer was published."

**The acts, in the order published:**

1. [WB], a Text act by [S]: the envelope's words, with its header.
2. [B], a bake by [S]: media [M], work [W], 7340032 bytes once unlocked, its media key absent; its text field naming [WB] (no byte today: Envelopes adds it).
3. [WT], a Text act by [S]: the agreement's words, with its header.
4. [T], Terms by [S]: parties 1 [S], 2 [P] (signers), 3 a spot, its cMIP [k5], what it asks in [k5]'s parameters; `authors` the first (in the bytes; no line); `body` [WT] with [k1]; `completion` [k2]; `condition` [k4]; `keeper` [q1], [q2], the K9 socket empty; `clock` [c]; `envelope` and `envelope_at` [B]; the receiver, party 2 (encoding 3's key 10, which no rule of draft 26 reads, moving to Money); an amount of 1000 in [U] (no byte today: Agreements adds it).
5. [AP], a Statement by [P]: kind assent, `terms` [T], `previous` none.
6. Later: [AY], [Y]'s assent (kind assent, `terms` [T]), filling spot 3; [CL], [Y]'s payment claim (rail [L], payee [P], amount 1000 [U], `fulfils` [T], refund to a rail of [L]); [R], [P]'s receipt (rail [L], payer [Y], payee [P], amount 1000 [U], `fulfils` [T]); [D], [S]'s key delivery to [Y], field 0 [B], field 2 present.

**The envelope: [WB]'s header against [B].**

```
MOR header
act 1
kind: Envelopes, Bake
signer: [S]
text: this text, directly, by the bake's text field
media: [M]
work: [W]
size once unlocked: 7340032 bytes
locked or public: locked
MOR header end
```

| Line | [WB], block 1 | [B], from its fields | Compared |
| --- | --- | --- | --- |
| C1 `act` | act 1 | [B], its id | the block is [B]'s: kind, signer and route match |
| C2 `signer` | [S] | [S], outside field 0 | match |
| C3 `kind` | Envelopes, Bake | Envelopes, Bake (`spec` the Envelopes MIR, type 0) | match |
| C4 `text` | this text, directly | [WB], directly, by the bake's text field | match; **no byte behind the act's side today** (the field Envelopes adds) |
| V1 `media` | [M] | [M], field 0 | match |
| V2 `work` | [W] | [W], field 1 | match |
| V3 `size once unlocked` | 7340032 bytes | 7340032, field 3 | match |
| V4 `locked or public` | locked | field 5 absent: locked | match |

A lie that would show: words describing another file over a bake whose field 1 holds another work hash (V2 not matching). The template is silent on what the file is (the words), and on whether [M] renders it as the words say (a Module's).

**The agreement: [WT]'s header against [T] and [AP].**

```
MOR header
act 1
kind: Agreements, Terms
signer: [S]
text: this text, directly, by body
chain: envelope_at [B]
receiver: party 2, [P]
parties: party 1, signer [S]; party 2, signer [P]; party 3, spot, under [k5]
ending: conditions exist under [k4]
clock: [c]
envelope: [B]
amount: 1000 [U]
keepers: [q1]; [q2]; at how many: empty
cmip: [k1], in body
tasks: Agreements K1
cmip: [k2], in completion
tasks: Agreements K2
cmip: [k4], in condition
tasks: Agreements K4
cmip: [k5], in parties, party 3
tasks: Agreements K5
act 2
kind: Agreements, Statement, assent
signer: [P]
text: through act 1, by terms
chain: terms act 1
MOR header end
```

| Line | [WT], block 1 | [T], from its fields | Compared |
| --- | --- | --- | --- |
| C1 `act` | act 1 | [T], its id | the block is [T]'s: kind, signer and route (`body` names [WT]) match |
| C2 `signer` | [S] | [S] | match |
| C3 `kind` | Agreements, Terms | Agreements, Terms (`spec` draft 26, type 0) | match |
| C4 `text` | this text, directly, by body | [WT], by `body` (key 4) | match |
| C5 `chain` | envelope_at [B] | `envelope_at` [B] (key 12) | match |
| M1 `receiver` | party 2, [P] | key 10, party 2: [P] | match; the byte is encoding 3's key 10, read by no rule of draft 26, and moves to Money (section 4) |
| A1 `parties` | as written | `parties` (key 2) | match, entry by entry |
| A3 `ending` | conditions exist under [k4] | `condition` [k4] (key 13) | match |
| A4 `clock` | [c] | `clock` [c] (key 9) | match |
| A5 `envelope` | [B] | `envelope` [B] (key 11) | match |
| A6 `amount` | 1000 [U] | the amount field | match; **no byte behind it today** (draft 26 has the field, `amount`; its key is encoding 3's open item 21) |
| A7 `keepers` | [q1]; [q2]; at how many: empty | `keeper` (key 8); the K9 socket: no key | match; the "at how many" part has **no byte today**: every Terms reads `empty` until the encoding gives the socket a key |
| D1 and D3, four groups | as written | the sockets of keys 4, 6, 13 and party 3; each cMIP's field 2 | match, if each specification declares those tasks; D3's Agreements K numbers have no task reference in Development draft 12's table |
| D4 `fee` | none written | none of the four states a fee | match (no line either side) |

| Line | [WT], block 2 | [AP], from its fields | Compared |
| --- | --- | --- | --- |
| C1, C2, C3 | act 2; [P]; Agreements, Statement, assent | [AP]; [P]; `kind` assent | the block is [AP]'s; match |
| C4 `text` | through act 1, by terms | through [T], by `terms` | match, act 1 read as [T] once block 1 matched [T] |
| C5 `chain` | terms act 1 | `terms` [T] | match |

**Where a lie would show**: words saying *pay [S] directly* over a receiver of party 2 (M1); words naming another file over `envelope` [B] (A5); words saying *two keepers suffice* over a socket that reads `empty` (A7); words saying *ends on notice* over [k4] (A3 shows only that conditions exist under [k4]; a client shows [k4]'s tasks beside it, D3); a cMIP in the body's socket declaring also a task of Money (D3, "A cMIP that claims to be only about envelopes cannot slide in money code without it showing in the header."). **Where the template is silent**: authors (no line: "No authors line", 11:50); the spot's proof (K5's answer, no line); what the words mean.

**The later acts, compared with block 1 of [WT]** (no block of their own: the act through which each reaches the text is [T]):

| Act | Its lines but C1 to C5 | Against block 1 | Said |
| --- | --- | --- | --- |
| [AY], [Y]'s assent | none: C1 [AY], C2 [Y], C3 Agreements, Statement, assent, C4 through [T] by `terms`, C5 terms [T] | nothing compared: its common lines shown (the lead's answer 8) | **silent** on which spot [AY] fills and by which proof (K5's answer; no byte of the Statement names the spot) |
| [CL], [Y]'s claim | M1 `receiver` [P] (field 2); M2 `refund route` exists, through [L] (field 7); A6 `amount` 1000 [U] (field 3) | M1: match. A6: match, against block 1's `amount: 1000 [U]` (the lead's answer 3). M2: **not in the header** | the claim's C4: through [T], by `fulfils` (field 4), resting on Money writing that `fulfils` names the Terms (section 4). M2 has no line on the Terms' side: the pipeline names no refund route in bytes today; Money's rewrite adds one on the pipeline's side, M2 written from both (the lead's answer 4) |
| [R], [P]'s receipt | M1 `receiver` [P] (field 3); A6 `amount` 1000 [U] (field 4) | M1: match. A6: match | the payer (field 2) takes no line |
| [D], [S]'s key delivery | V5 `opens`: the media of [B] | not compared with [WT]: [D] reaches a text through [B], field 0, and [B]'s text is [WB], whose block 1 has no `opens` line | **silent**: no byte ties [D] to [CL] or [R]; the person sees by eye that [D] opens the [B] that [WT]'s A5 names. Releasing the key is a service defined before the Terms ("The key release has been defined before the offer was published.") |

### 2.2 A cMIP and its specification

**Today** (TRACED: Development draft 12, Part three): a specification is a bake [SB] by [V], media spec the Development MIR, its content holding kind 0, creator [V], tasks, a fee, predecessor [S0], and its text inline (field 9). It finds no Text act: the route table's last row, "none today". As a bake, it takes C2 [V], C3 Envelopes, Bake, V1 the Development MIR, V2 the content's hash, V3, V4 public. Nothing to compare: one act, no text act.

**After "A specification is a Text act, named by its id"** (27 November, 14:47–14:52; his "I think it’s good. Why bake a spec again if it is available out there. A change to it warrants a new bake, no?"): a Text act [X] by [V] holds the specification's words; a Development act [SP] (an act type the Development rewrite adds) names [X], and carries kind, creator, tasks, fee and predecessor (fields to add or to move); its fingerprint is its MOR name ("No authors line", then, 11:51–11:52).

```
MOR header
act 1
kind: Development, specification
signer: [V]
text: this text, directly, by the specification's text field
chain: predecessor [S0]
cmip: this act
tasks: Agreements K4
fee: 20000 millionths, paid to the creator
MOR header end
```

| Line | [X], block 1 | [SP], from its fields | Compared |
| --- | --- | --- | --- |
| C2, C3 | [V]; Development, specification | [V]; the act type to add | match; **no byte today** for C3's type |
| C4 `text` | this text, directly | [X], by the text field to add | match; **no byte today** |
| C5 `chain` | predecessor [S0] | field 8 (today's numbering) | match |
| D1 `cmip` | this act | this act | match (a specification's own group, settled: the lead's answer 12) |
| D3 `tasks` | Agreements K4 | field 2 | match |
| D4 `fee` | 20000 millionths, the creator | field 7 | match |

**Then a Terms act [T2] naming it**, in `condition`: [T2]'s group reads `cmip: [SP], in condition`, then its tasks and its fee, written from [SP]'s bytes into [T2]'s text. **A lie would show** where [X]'s words say *an ending condition only* and field 2 declares also Money's payment task (D3 shows both, in [T2]'s text and in [X]'s); or where the words claim a fee of nothing over a field 7 that states one (D4). **Where it stopped** in H1, which id a socket names after the change, is answered: the socket names the Development act [SP], whose route reaches [X] (the lead's answer 2, for Development's rewrite). **Silent**: the creator and the specification's words, which take no line ("The author and its text are not relevant here, and can be found if curious."); what the cMIP needs (a clock, a keeper), in the form Development fixes, which takes no line in this draft.

### 2.3 An agreement acting as a party in another

[A], a band's Terms: parties [a1], [a2], [a3] (signers); `powers`: assent, under [k3]; `condition` [k4a]; words [WA]. [V], a venue's Terms by [N]: parties 1 [N] (signer), 2 the agreement [A], by its root; `condition` [k4v]; words [WV]. The band assents to [V] by [SA], signed by [a1]: kind assent, `terms` [V], `for` [A], `under` [A].

```
MOR header
act 1
kind: Agreements, Terms
signer: [N]
text: this text, directly, by body
parties: party 1, signer [N]; party 2, agreement [A]
ending: conditions exist under [k4v]
cmip: [k1], in body
tasks: Agreements K1
cmip: [k4v], in condition
tasks: Agreements K4
act 2
kind: Agreements, Statement, assent
signer: to come
text: through act 1, by terms
chain: terms act 1
for: [A], under [A]
MOR header end
```

| Line | [WV], block 2 | [SA], from its fields | Compared |
| --- | --- | --- | --- |
| C2 `signer` | to come | [a1] | **not in the header**: who signs for [A] is decided by [A]'s power ([k3]), not known when [WV] was written |
| C3 `kind` | Agreements, Statement, assent | `kind` assent | match; the block is [SA]'s by kind, `to come` and route |
| C4, C5 | through act 1; terms act 1 | through [V]; `terms` [V] | match |
| A2 `for` | [A], under [A] | `for` [A], `under` [A] | match. **Beside it**, the verifier's answer: valid or not valid under [k3] (K3), shown by the client, never a line |

Block 1 against [V] matches line by line as in 2.1. **A lie would show** where [WV]'s words name *[a1], [a2] and [a3]* as parties while [V]'s bytes name the root [A] (A1 shows "agreement [A]"); or where [SA]'s `under` names other Terms than [A] (A2). **Silent**: whether [k4a], in [WA]'s header (`ending: conditions exist under [k4a]`), keeps the band from ending while a party to [V]: a cMIP's reading, which the header shows only by fingerprint and tasks (his 01:21–01:29: "I just want to be sure it can be done, the how does not interest the core.", quoted in the ledger's "The audit's questions, answered with him").

### 2.4 An act that names a clock

[T4], Terms by [S]: `clock` [c]; `condition` [k4c], whose specification declares it needs a clock; words [W4] saying *for one month*.

```
MOR header
act 1
kind: Agreements, Terms
signer: [S]
text: this text, directly, by body
parties: party 1, signer [S]; party 2, signer [P]
ending: conditions exist under [k4c]
clock: [c]
cmip: [k1], in body
tasks: Agreements K1
cmip: [k4c], in condition
tasks: Agreements K4
MOR header end
```

| Line | [W4], block 1 | [T4], from its fields | Compared |
| --- | --- | --- | --- |
| A3 `ending` | conditions exist under [k4c] | `condition` [k4c] | match |
| A4 `clock` | [c] | `clock` [c] (key 9) | match; its form waits on draft 26 §7 ("How Terms name their clock") |

**A lie would show** only partly. Where [T4'] names no clock and its words still say *one month*, the tool writes no A4 line, since there is no byte; the header holds no clock line and the words speak of time, which the template cannot flag, since what words mean is never a line. The refusal is the verifier's: Terms naming a cMIP that declares it needs a clock, and naming none, are invalid (draft 26, 5.8.6); the client shows that answer beside the header; nothing is added to the header for it (the lead's answer 11). **Silent**: the anchoring (the verifier's "not yet anchored", draft 26, 5.8.5); what *one month* means; which condition uses the clock (the ledger's "wherever a clock is used in a condition" is read as wherever `clock` is present, proposal P3).

### 2.5 An agreement with three keepers and a K9 socket

[T5], Terms by [S]: `keeper` [q1], [q2], [q3]; beside them, the K9 socket [k9] with parameters only [k9] reads (*two of three*); words [W5] saying *kept at three relays; two suffice*.

```
MOR header
act 1
kind: Agreements, Terms
signer: [S]
text: this text, directly, by body
parties: party 1, signer [S]; party 2, signer [P]
ending: empty
keepers: [q1]; [q2]; [q3]; at how many: under [k9]
cmip: [k1], in body
tasks: Agreements K1
cmip: [k9], in keeper
tasks: Agreements K9
MOR header end
```

| Line | [W5], block 1 | [T5], from its fields | Compared |
| --- | --- | --- | --- |
| A3 `ending` | empty | `condition` absent | match; a client may write *every known party, by default* beside it |
| A7 `keepers` | [q1]; [q2]; [q3]; at how many: under [k9] | `keeper` (key 8); the K9 socket: **no key today** | the keepers match; "at how many" has **no byte behind it today**, so today's tool would write `empty`, and the words' *two suffice* would stand over a header saying every keeper is needed: the person sees words and header disagree |
| D1, D3 for [k9] | [k9], in keeper; Agreements K9 | the socket to add; [k9]'s field 2 | match, once the key exists |

**A lie would show** where the words say *two suffice* and the socket is empty (A7 reads `empty`), or where the words name a fourth relay (A7 lists three). **Silent**: the parameters (*two of three*), which only [k9] reads and no line shows; what a keeper's identifier is (encoding 3, E6, the codemeister's open item 7), so the identifiers are compared as strings, not read as names; and whether the keepers hold the acts, which is the verifier's (draft 26, 5.8.2 and 5.8.3), never the header's: following the pointer is no proof.

### 2.6 What the five show (COUNTED by the check script over sections 2.1 to 2.5; H2's recount)

| | 2.1 | 2.2 | 2.3 | 2.4 | 2.5 | All |
| --- | --- | --- | --- | --- | --- | --- |
| Table rows marked "match" | 27 | 6 | 3 | 2 | 3 | 41 |
| Mentions of a line with no byte behind it today | 5 | 2 | 0 | 0 | 1 | 8 |
| Lines not in the header (or `to come`) | 1 | 0 | 1 | 0 | 0 | 2 |
| Paragraphs or rows marked silent | 4 | 1 | 1 | 1 | 1 | 8 |

The lines with no byte today are all on fields section 4 lists: the bake's text field (2.1), the amount (2.1), the K9 key (2.1, 2.5), the specification's act type and its text field (2.2), and a task reference for Agreements' tasks (2.1, counted once).

## 3. Where the research and the ledger differ

*One row each; the ledger stands (TRACED: the research's section and line; the ledger's entry).*

| # | The research (pull request 401) | The ledger | Entry |
| --- | --- | --- | --- |
| 1 | The words' header as a companion act (question 1, lean (ii)) | lines inside the text, written by a tool; no companion act | "The header: text first …" (09:31–09:37) |
| 2 | "both headers are the bytes shown twice", two headers compared | "the text contains all the elements of all the acts it is used for" | the same entry, 09:39 |
| 3 | A two-part frame: (a) a person decides, (b) a byte exists | one test: "what is needed in order to decide must have the human translation of the bytes" | "The header's test …" (09:48) |
| 4 | Seven common lines, H1 to H7, with "Addressed to" (H5) and a separate "Relies on" (H7) | five: the act, its signer, its kind, its text, its chain; no recipient line; one chain line telling "no longer valid" from "relied on" | "The header's lines, one by one"; the lead's gathering |
| 5 | H3, the specification and type as a pointer | the kind in the core's names only | the same, what kind of act it is |
| 6 | Identity's lines H8 to H11 (name, successor, link, declarations) | no Identity lines | "Identity and Text need no text link" (09:53); "The header's lines, one by one", Identity's lines |
| 7 | "Text: none" acceptable for an act that names nothing (section 6); compulsory link said "none" where it cannot be | every act of the four layers has a way to find its text; a field is added where there is none | "The header's lines, one by one", what a payment fulfils |
| 8 | The envelope's link one way: the words name the bake, no field on the bake (questions 4 and 7) | the bake gains a field naming its text; text first, envelope after | "The envelope follows its text …" (09:54–09:58) |
| 9 | A vow line (H17) | a vow is no envelope; Envelopes drops the type | "The header's lines, one by one", the envelope the Terms are for, 10:36–10:38 |
| 10 | No price in Terms; the amount only on Money's acts (7.1, question 5) | Terms carry the amount, in Money's terms; the price line translates it | "Terms carry the price, in Money's terms" (09:59–10:01) |
| 11 | Money's lines H18 to H26 (payee, payer, fulfils, amount, rail, purchase, refund, referral, forward) | the receiver and the refund route; no payer, purchase version or referral line; what a payment fulfils in the chain line | "The header's lines, one by one" |
| 12 | Agreements' lines H27 to H45, among them authors, words read by, comes into force by, powers, receiver, passes on by, data beyond the leg, closes, within, settlement, continues, states | the parties, and no authors line ("No authors line", 11:50); for whom and under which Terms; the ending condition; the clock; the envelope; the price; the keepers and the K9 socket; every cMIP an act uses; the closing pointer and the settlement in the chain line | the lead's gathering; "The header's lines, one by one" |
| 13 | H34 receiver as an Agreements line | the receiver line wherever the field ends up (Money) | "The header's lines, one by one", the receiver line |
| 14 | Development's lines H46 to H52 (kind, creator, fills, implements, replaces, fee, rail kind) | a cMIP's fingerprint, which is its MOR name, every task it uses, and its fee ("No authors line", then, 11:51–11:52); the author and its text are not lines; the predecessor in the chain, the kind in the kind line | "The header's lines, one by one", a cMIP in the header; a predecessor, fee and kind |
| 15 | The "In the name of, under" line (H42) | the same line, stating the claim only; the verifier's answer beside it | "The header's lines, one by one", on whose behalf |
| 16 | On a mismatch the client refuses by default, a fail-closed habit (5, 9, question 6) | what a client does is its own decision; a good client refuses, labels "not matching", makes it non-actionable | "A mismatch is the client's call" (10:02–10:03) |
| 17 | A title line considered and left out, the client showing the words' first line beside the specification | no title; a client may show a name from wherever it likes, outside the header | "No title in the header" (09:49–09:52) |
| 18 | Each layer's lines in its MIR (question 3, lean) | one form, in the MICS, for every MIR | "The header's form is the MICS's" (23:40) |
| 19 | Default labels written from an absence (H19 "a gift", H30, H32, H36, H38) | the socket written empty, the client labelling the default; no payer line, so no "a gift" | "The header's lines, one by one", the ending condition; the payer |

Of these, the MOR lead's own answers of 02:40 (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`) had already taken rows 1 and 2's form; his answer 7 ("the words name the bake, one way") is the lead's reading the ledger's 09:58 withdraws, and his answer 3 ("each layer's lines in its MIR") stands against row 18 (TRACED; question 10, answered: the template whole in the MICS, each layer's rewrite stating its routes).

## 4. What each layer's rewrite must add

*One row per field or rule; nothing written in any MIR. Each with the entry or reading it rests on (TRACED).*

| Layer | What | For | Rests on |
| --- | --- | --- | --- |
| Envelopes | A field of the bake naming its text, by act id (fields 7 and 8 are reserved and never reused, so a new key) | C4 of a bake; the route | "The envelope follows its text …" (09:54–09:58): "The bake gains a field naming its text, written in the Envelopes rewrite." (the lead's) |
| Envelopes | The encryption key read as Identity's (Envelopes draft 12, its types table: "public (an Identity act in spirit, defined here)"): no text, no route | the route | "The header's lines, one by one": every act of the four layers has a way (the lead's); the lead's answer 5 (11:55) |
| Envelopes | The vow leaves the layer: no route to add | the route | the same entry, 10:36–10:38: "Envelopes drops the vow act type in its rewrite" (the lead's) |
| Envelopes | Its acts' routes, stated in its rewrite, and how a verifier answers an act whose fields reach no text (invalid) and one whose route runs through an act not held (unchecked) | every route | the lead's reading in "The header's lines, one by one", to check; the lead's answer 10 (11:55) |
| Money | A field of the payee pointer naming its text | the route | "The header's lines, one by one", what a payment fulfils (the lead's) |
| Money | A route for an obligation whose field 4 is absent | the route | the same |
| Money | `fulfils` (receipt field 5, claim field 4) naming the Terms act it read, written as a rule | C4 and C5 of a payment | draft 26, 5.13.2; the lead's answer 6 of 02:40; "`receiver` and Control move to Money; what connects them stays" (01:03–01:04) |
| Money | The field naming who receives for Terms, moved from Agreements' `receiver` (encoding 3, key 10) | M1 of Terms | the same entry; "The header's lines, one by one", the receiver line |
| Money | A refund route on the pipeline's side, named before paying; M2 written from it and from claim field 7 (the payer's own) | M2 before paying | "The header's lines, one by one", the refund route: "wherever the payment pipeline names one" (the lead's); the lead's answer 4 (11:55) |
| Money | The price tag's route through field 0 only, field 1 naming a publication that draft 26 has not | the route | draft 26, §3.1 (no publication) |
| Money | The vault's grammar, after which its line is read | a later line | the same entry, a vault's limits (the lead's) |
| Money | Its acts' routes, and how a verifier answers an act that reaches no text, as for Envelopes | every route | the lead's reading, to check; the lead's answer 10 |
| Agreements | An optional amount field in Terms, in Money's terms (value, unit by fingerprint), pointing to Money's sockets for how it is settled. *Written*: draft 26 at P13, `amount` (§4.2, 5.9.2), sha256 `8d69e98a200da7169642641435f7fdf759864c1fe5e7ff8ae45c4328773cf935`; its key, encoding 3's open item 21 | A6 | "Terms carry the price, in Money's terms" (09:59–10:01) (the lead's) |
| Agreements | A key for the K9 socket beside `keeper` (encoding 3, open item 15) | A7 | "Keepers: cross verification by default …" (00:00); draft 26 §7; the lead's answer 9 (11:55): the codemeister writes it before the Dubsar Suite's test |
| Agreements | A key for `closing_pointer` (encoding 3, open item 14) | C5 | draft 26, §4.2; "The header's lines, one by one", the closing pointer |
| Agreements | The receiver's key 10 left with no rule, its field moving to Money | M1 | "`receiver` and Control move to Money …" (01:03–01:04) |
| Agreements | Its acts' routes, and how a verifier answers an act that reaches no text, as for Envelopes | every route | the lead's reading, to check; the lead's answer 10 |
| Development | A Development act type naming its specification's Text act, by act id; a socket names that act, whose route reaches the text | the route; C3; C4; D1 | "A specification is a Text act, named by its id" (27 November, 14:47–14:52); the lead's answer 8 of 02:40; the lead's answer 2 (11:55) |
| Development | Task references for draft 26's tasks K1 to K5, K7 and K9 in field 2's numbering | D3 | the same; Development draft 12's task table lists tasks 1 to 15 of the older texts |
| Development | A verifier counts a cMIP only for the tasks it declares, and ignores any answer or act it gives for a task it did not declare | D3's limit held by the verifier | the lead's reading in "The header's lines, one by one", a cMIP in the header, to check |
| Development | Its acts' routes, and how a verifier answers an act that reaches no text, as for Envelopes | every route | the lead's reading, to check; the lead's answer 10 |
| The MICS | This section, as one section for every MIR | the whole | "The header's form is the MICS's" (23:40) |
| The MICS | The matching paragraph under "Client conformance", and one component in the freeze test suite, tested by inspecting the founding clients | the matching | "A mismatch is the client's call" (10:02–10:03); the lead's answer 11 of 02:40 |
| The MICS | The template whole in the MICS; each layer's rewrite states its acts' routes and how a verifier answers an act that reaches none | the routes | "Every act links to a text" (23:19): "Where it is written (each layer, or the MICS) … are for the Development review" (the lead's); the lead's answer 10 (11:55) |
| The MICS | The forms of a keeper's identifier (encoding 3, E6, open item 7) and a clock's identifier (draft 26, §7) | A4, A7 | draft 26, §7; the lead's answer 5 of 02:40 |
| The MICS | A route for the report block's act, once the block is written | the route | draft 26's report, "For the other texts" (the report block moves to the MICS) |

**Counted** (COUNTED, H2): 26 rows: Envelopes 4, Money 8, Agreements 5, Development 4, the MICS 5. Of the 13 act types of the routes table, 5 have no route today (the bake, the encryption key, the vow, the payee pointer, the specification), and the obligation has none where its field 4 is absent; the vow's is not added, since its type leaves, nor the encryption key's, read as Identity's. The fields to add for a route, by layer: Envelopes 1 (the bake's), Money 2 (the payee pointer's; the obligation's), Development 1 (the act type): 4 in all.

## 5. The proposals

*Where the section makes a choice the ledger does not make; each the least the scribe found, listed, none chosen.*

| # | The proposal | Where in the section | The other way |
| --- | --- | --- | --- |
| P1 | The lines' names as written in a text (`act`, `signer`, `kind`, `text`, `chain`, `media`, `work`, `size once unlocked`, `locked or public`, `opens`, `receiver`, `refund route`, `parties`, `for`, `ending`, `clock`, `envelope`, `amount`, `keepers`, `cmip`, `tasks`, `fee`) | the template | other words; any, so long as one per line |
| P2 | The chain's fields, by table: the fields that name what an act follows or rests on, the ledger's named ones (settlement, what a payment fulfils, closing pointer, `relies_on`, predecessor) and the route fields; the signer's own line and `refs` never | the chain's table | every field that names an act; or only the ledger's named ones |
| P3 | A4 carried wherever `clock` is present, for the ledger's "wherever a clock is used in a condition", since no byte says which condition uses it | A4 | a line only where a cMIP declares it needs a clock |
| P4 | A6 named `amount`, the core's name (Money's `amount`), for the ledger's "price line" | A6 | `price` |
| P5 | The header as the first lines, between `MOR header` and `MOR header end`, then one empty line | bytes, 1 | at the end; other markers |
| P6 | Blocks numbered from 1 in the order published, `act` and the number standing for an act with no id yet | bytes, 2 and 5 | the act's type alone |
| P7 | `name: value`, one space; list entries separated by `; ` | bytes, 3 and 5 | other separators |
| P8 | The order: C2 to C5, Envelopes, Money, Agreements, then a D group for each cMIP, in the order of the section's list of fields | bytes, 4; Development's lines | the layers' order 0 to 5 |
| P9 | `to come` for a value no byte gives when the text is written, read by a client as not in the header | bytes, 5; matching | leave the line out |
| P10 | Acts made later by unknown parties or by services have no block; their lines but C1 to C5 are compared with the block of the act they reach the text through. **Settled** (the lead's answer 8): every act made after the text, its common lines shown and not compared, a `to come` block told apart by its `for` | blocks; matching | a block for each foreseeable act |
| P11 | Acts made before the text are named by fingerprint in the lines only; their own lines stay in their own text, and a text's header does not gather them. **Settled** (the lead's answer 7) | blocks | the Terms' text gathering the envelope's lines (question 7) |
| P12 | No vault line in this draft | no line | a line from the vault's entries now |
| P13 | A D group for every cMIP named in a socket or in `spec`; a Module (a media module, a rail Module) shown only by V1 and M2, with no group. **Settled** (the lead's answer 6) | Development's lines | a group for every specification named (question 6) |
| P14 | A specification's own act carries a group for itself, D1 `this act`. **Settled** (the lead's answer 12) | Development's lines | none: its kind line only |
| P15 | Positions written with parties and with the receiver (`party 2`) | A1; M1 | the identity alone |
| P16 | A block identified by its kind, its signer (or `to come`) and the act's route to this text; a `to come` block also by its `for` (the lead's answer 8) | matching | by an order of publishing |
| P17 | A task written as the layer's name and the task's name in it (`Agreements K4`), for field 2's `[mir, task]` | D3 | the number alone |

## 6. The check (stage 4; H2)

*By the check script `check-header.py`, run outside the repository from the scribe's scratchpad; its results below are COUNTED.*

**H1's run.** Run on the section and this companion as committed after the stranger's fixes; 0 failures (COUNTED).

| Check | Result |
| --- | --- |
| Every line of the template traces to a field of an act type that exists, or to a field listed in "must add" | pass: 23 lines (C 5, V 5, M 2, A 7, D 4); 21 to fields found in Envelopes draft 12, Money draft 14, Development draft 12, Agreements draft 26 or encoding 3; A6 and D2 to "must add" rows; the parts of C4 (the bake's field) and A7 (the K9 key) with no byte today also found in "must add" |
| No line the ledger says has no line | pass: no line named for a recipient, title, payer, gift, referral, purchase, grantee, author or creator, a verdict, the closing pointer, the settlement, what a payment fulfils, the vault, a successor or a link |
| No line with no byte behind it | pass, as the first check: every line is a field, or a field to add, listed |
| Every quotation exists word for word, typos included | pass: 169 quoted spans of 20 characters or more; 159 found in `docs/decisions.md` on main (where a quotation is cut with "…", each piece found); 10 found in the texts they are cited from (draft 26, encoding 3, the research, the lead's note of 02:40, Envelopes draft 12, and the section itself); none found nowhere. His words are all among the 159 |
| Nothing forbidden | pass: no hexadecimal hash, no bech32 string, no web or onion address, no port, no number address, no signing word; no personal name of the repository's commit authors (checked, not printed); no line ending in a space, no tab |
| Nothing else touched | pass: only `docs/header/header-section-draft-1.md` and this file differ from main |
| The standing check: no human word as a core term in the section's lines | pass: none of offer, sale, purchase, buyer, seller, subscription, invoice, customer or product in the template's tables or the least form; the "No line" paragraph names offer, sale and subscription only as what is never a line |

**Counts the script gave** (COUNTED): the routes, 13 act types, 5 with none today; "must add", 27 rows (Envelopes 4, Money 8, Agreements 5, Development 5, the MICS 5); proposals, 17; where the research and the ledger differ, 19 rows; the scenarios' counts as in 2.6.

**H2's run** (COUNTED), by a check script of H2's, kept outside the repository, on the section and this companion as H2 left them; 0 failures. Its method was first run on H1's text and gave section 2.6's figures as H1 counted them.

| Check | Result |
| --- | --- |
| Every line of the template traces to a field that exists, or to a "must add" row | pass: 22 lines (C 5, V 5, M 2, A 7, D 3: D1, D3, D4); 25 field lookups in Envelopes draft 12, Money draft 14 (A6's obligation field 2, receipt field 4, claim field 3; M2's claim field 7), Development draft 12 (fields 2, 7, 8) and encoding 3, all found; A6's Terms amount, M2's pipeline side, D1's Development act, C4's bake field and A7's K9 key found in "must add" rows |
| No line the ledger says has no line | pass: none of the 22 named for a recipient, title, payer, gift, referral, purchase, grantee, author or authors, creator, a verdict, the closing pointer, the settlement, what a payment fulfils, the vault, a successor, a link or a name; `authors` and a cMIP's name apart from its fingerprint are in the "No line" paragraph |
| No line with no byte behind it | pass, as the first check |
| Every quotation word for word, typos included | pass: 182 quoted spans of 20 characters or more; 168 found in `docs/decisions.md` on main, 14 in the texts they are cited from (draft 26, encoding 3, the research, the lead's notes, Envelopes draft 12, Money draft 14, and the section itself); none found nowhere |
| Nothing forbidden | pass: no hexadecimal hash, no bech32 string, no web or onion address, no port, no number address, no signing word; no personal name of the repository's commit authors (checked, not printed); no line ending in a space, no tab |
| Nothing else touched | pass: only `docs/header/header-section-draft-1.md` and this file differ from the branch's base on main |
| The standing check | pass: none of offer, sale, purchase, buyer, seller, subscription, invoice, customer or product in the template's tables or the least form |

**Counts the script gave** (COUNTED, H2): the routes, 13 act types, 5 with none today; "must add", 26 rows (Envelopes 4, Money 8, Agreements 5, Development 4, the MICS 5); proposals, 17, four settled (P10, P11, P13, P14); the scenarios' counts as in 2.6.

## 7. The stranger's read (stage 4)

*A fresh agent, given the section alone (no ledger, no research, no companion, no prompt) and two scenarios as bare acts and fields (his locked-file purchase; three keepers and a K9 socket), asked to write both sides of each header and say where it stops. Its report is summarised here, the scribe's wording (INFERRED from its report).*

**It could write both sides of both scenarios** from the section's words: the same blocks as 2.1 and 2.5, line for line, save the forms below. It stopped or chose at 12 places and found 7 things it could not apply.

**Fixed in the section, needing no choice** (stage 4's mechanical fixes):

| Where it stopped | Fix |
| --- | --- |
| C4 in a text cannot hold the text's own act id, computed over the header | in a text, written `this text` |
| C1: compared, or only picking the block | the line opening the block, not itself compared |
| A1: does `party` and its position come before a spot and an agreement too | `party` and its position, then one of the three |
| A7: separators, and `under` after `empty` | `; at how many: under` and the cMIP, or `; at how many: empty`; the number is in the cMIP's parameters, which no line shows |
| D2: a line no side can write today | left out where the specification's bytes hold no name |
| C3 for a Statement: `assent` or the layer and type too | `Agreements, Statement`, then its kind |
| Matching: literal or by value (Terms' `party 2, [P]` against a claim's `[P]`) | by value, a pointer by the fingerprint it shows |
| The MUST that every act has a way, against "none today" in the routes | said: the rule is unmet for a type until its layer's rewrite gives it a route |

**Needing a choice, listed** (two as proposals, the rest as questions in section 8):

- the task's form, `Agreements K4` or `Agreements 4` (proposal P17);
- the D groups' order, the act's fields or the section's list (written as the list's, P8);
- a later act by a known party that carries out no block, as the seller's own key delivery: the no-block rule does not name it (question 8);
- an act with no block has its common lines (signer, kind, chain) compared with nothing, so a later assent is compared on nothing but its route (question 8);
- the payment's amount takes no line, so the Terms' amount is never compared with what is paid (question 3);
- two blocks of the same kind whose signer is `to come` cannot be told apart (question 8);
- a colon inside A7's value, beside rule 3's `name: value` (kept; P7).

*H2: questions 3 and 8 are answered (section 8); P8 and P17 stand as proposals.*

## 8. Report

**What was written** (H1). On branch `claude/header-section-mics-draft-kvusge`, from main: the section, `docs/header/header-section-draft-1.md` (what the header is and the test; the template, 23 lines: 5 common, Envelopes 5, Money 2, Agreements 7, Development's 4 for every cMIP an act uses; the "no line" list said once; the bytes of the words' header; the routes of 13 act types; the matching paragraph for client conformance), and this companion (why each line, the five scenarios, 19 places the research and the ledger differ, 27 rows of what each layer must add, 17 proposals, the check, the stranger's read). No MIR, draft, suite, code or vector changed (COUNTED).

**The proposals** are P1 to P17, section 5: chiefly the line format and markers (P5 to P8), the chain's fields (P2), the clock line wherever `clock` is present (P3), `amount` for the price line (P4), `to come` (P9), no block for later acts (P10), no gathering of acts made before (P11), no group for Modules (P13), a specification's own group (P14).

### Questions for the MOR lead

*One batch, each with the scribe's lean. All answered: 1 by him (11:50), 2 to 12 by the MOR lead, "Yes to every lean" (11:55, `docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`, pull request 435); written in by H2.*

1. **Answered, his: no authors line.** **Authors.** `authors` is marked for the header in draft 26 and his 23:05 list named "Authors/known signees"; the lead's gathering gives it no line. Left out on purpose? *Lean: ask him (his question 1 below); if a line, a mark inside A1 on each author's position.*
2. **Answered, the lead's: the socket names the Development act.** **Which id names a cMIP after Development's change.** The ledger names a specification by the Text act's id; the Development act that carries tasks and fee names that text, and the text cannot name it back, so a socket naming the text reaches no task or fee by any knot. *Lean: the socket names the Development act, whose route reaches the text; or Development's rewrite gives a way from the text to its act. For the Development rewrite.*
3. **Answered, the lead's: yes.** **The payment's amount.** No Money line shows a payment's amount, so the price line (A6) is compared with nothing that is paid, while the ledger says "the payment matches the Terms" (the lead's). *Lean: A6 written also from Money's amounts (claim field 3, receipt field 4, obligation field 2), the same line name.*
4. **Answered, the lead's: as the lean.** **The refund route before paying.** The only byte is claim field 7, the payer's own; the ledger's "wherever the payment pipeline names one" asks for one on the pipeline's side. *Lean: the Money rewrite adds it to the act that states the pipeline; M2 written from both.*
5. **Answered, the lead's: as the lean.** **The encryption key.** An Envelopes act type, "an Identity act in spirit". *Lean: read as Identity's, no text.*
6. **Answered, the lead's: as the lean.** **Modules.** A media module and a rail Module are shown by V1 and M2 only, with no group of D lines. *Lean: so, as P13.*
7. **Answered, the lead's: as the lean.** **Gathering.** Does the Terms' text carry the envelope's own lines (work, size), or only name the bake by fingerprint (P11)? *Lean: name only; the envelope's lines stay in its own text.*
8. **Answered, the lead's: as the lean.** **Later acts and blocks** (the stranger's): a later act by a known party carrying out no block (the seller's key delivery), an act with no block whose common lines are compared with nothing, and two `to come` blocks of one kind. *Lean: the no-block rule reads: every act made after the text is published; a later act's common lines are shown, not compared; a block whose signer is `to come` names in its `for` whom it is for, which tells two apart.*
9. **Answered, the lead's: as the lean.** **The K9 key.** Until encoding 3's open item 15 gives the socket a key, every Terms reads `at how many: empty`. *Lean: the codemeister writes the key before the Dubsar Suite's test.*
10. **Answered, the lead's: as the lean.** **Where the routes rule is written,** and the lead's answer 3 of 02:40 ("each layer's lines in its MIR") against "The header's form is the MICS's". *Lean: the template whole in the MICS; each layer's rewrite states its acts' routes and how a verifier answers an act that reaches none.*
11. **Answered, the lead's: as the lean.** **A clock needed and not named.** The A4 line cannot exist; the refusal is the verifier's (draft 26, 5.8.6). *Lean: nothing to add to the header.*
12. **Answered, the lead's: as the lean.** **A specification's own group** (P14), D1 `this act`. *Lean: keep.*

### For Nobody, allegedly, one at a time

1. **His. Answered** (11:50, "No authors line"). Do you need to know who the authors of an agreement are (whose words they are) in order to decide? Draft 26 holds them as a field; the lines settled on 29 November list the parties and not the authors.
2. **His. Answered** (11:51–11:52: "it’s fingerprint aka its MOR name"). You asked for a cMIP's "MOR name" in the header, and said of titles "It’s just a replacement for the hash". Is a cMIP's MOR name a name its creator writes into its specification (a field Development would add), or something else?

### H2: his two and the lead's twelve

*The scribe's session H2, 29 November 2026, on the same branch. His words from `docs/decisions.md` on main, "No authors line" (11:50, then 11:51–11:52); the lead's readings, that entry's "Arrived at" lines and "H1's twelve, 11:55" (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md`, pull request 435). Each edit with its source, his or the lead's; nothing decided here.*

| # | Edit | Where | Source |
| --- | --- | --- | --- |
| 1 | `authors` named in the "No line" paragraph, staying in the bytes | the section | his, 11:50; the lead's "Arrived at" |
| 2 | H1's lean of question 1 (a mark inside A1) not written; the question marked answered | 8 | his, 11:50 |
| 3 | A why-row "No authors line"; the fields paragraph cites it | 1 | his, 11:50 |
| 4 | 2.1: `authors` in the bytes, no line; the silent list cites the entry | 2.1 | his, 11:50 |
| 5 | Row 12: no authors line | 3 | his, 11:50 |
| 6 | D2 out; the group is D1, D3 and D4, D1 the fingerprint, which is its MOR name; D2's number left unused | the section: Development's lines, the least form's rule 4, a specification's own group | his, 11:51–11:52; the lead's "Arrived at" |
| 7 | A cMIP's name apart from its fingerprint in the "No line" paragraph | the section | the same |
| 8 | The "must add" row for a cMIP's MOR name out | 4 | the same |
| 9 | The scenarios' D lines: 2.1's D row, 2.2's block, table and words, 2.6's list | 2 | the same |
| 10 | The why-row "D1 and D3"; P1's names; P8 and P13 "a D group"; row 14; "In plain words", 22 lines, a group of 3 | 1, 3, 5, plain words | the same |
| 11 | D1 translates the field naming the cMIP's Development act; the routes' Development row; its "must add" row; 2.2's "where it stops" answered | the section; 2.2, 4 | the lead's answer 2 |
| 12 | A6 written also from Money's amounts (obligation field 2, receipt field 4, claim field 3); the matching paragraph: the Terms' `amount` compared with what is paid; 2.1's claim and receipt rows; the why-row | the section; 1, 2.1 | the lead's answer 3 |
| 13 | M2 written also from the field Money adds on the pipeline's side; its "must add" row; 2.1's claim row; the why-row | the section; 1, 2.1, 4 | the lead's answer 4 |
| 14 | The encryption key read as Identity's, no text: its route row; its "must add" row | the section; 4 | the lead's answer 5 |
| 15 | P13 settled | 5 | the lead's answer 6 |
| 16 | P11 settled | 5 | the lead's answer 7 |
| 17 | Every act made after the text has no block, its common lines shown and not compared, a `to come` block told apart by its `for`: the blocks paragraph, the matching paragraph; P10 settled; P16; 2.1's later assent | the section; 2.1, 5 | the lead's answer 8 |
| 18 | The K9 key: the codemeister writes it before the Dubsar Suite's test | 4 | the lead's answer 9 |
| 19 | The template whole in the MICS, each layer's rewrite stating its routes and how a verifier answers an act that reaches none: the routes' opening; the MICS row; the four layers' rows; section 3's last paragraph | the section; 3, 4 | the lead's answer 10 |
| 20 | Nothing added for a clock needed and not named | 2.4 | the lead's answer 11 |
| 21 | P14 settled; the section's "A specification's own act"; 2.2's D1 row | the section; 2.2, 5 | the lead's answer 12 |
| 22 | Section 4 brought to the answers: 26 rows (Development 4); route fields to add, 4 (Envelopes 1) | 4 | mechanical |
| 23 | The twelve and his two marked answered | 8 | mechanical |
| 24 | Counts: 2.6 recounted (no byte today, 8; silent, 8); 22 lines; section 6's H2 run | plain words, 2.6, 6 | mechanical |
| 25 | Both files' opening notes name H2 | both | mechanical |

**H2's questions for the MOR lead**, one batch, each with the scribe's lean:

1. **The encryption key and "Which acts".** The section's MUST covers every act of Envelopes; read as Identity's (answer 5), the encryption key finds no text, while still an Envelopes type. *Lean: Envelopes' rewrite moves the type to Identity, or "Which acts" names it; for Envelopes' rewrite.*
2. **The price tag's amount** (Money, type 5, field 4) is not among the amounts H1's lean names, so A6 is not written from it. *Lean: leave it out: the tag finds its text through the bake, whose block holds no amount.*
3. **D2's number,** left unused (D1, D3, D4) so that no reference moves. *Lean: renumber D1 to D3 when the MICS takes the section in.*
4. **"Every act made after the text"** (answer 8) beside the blocks of the acts prepared with the text and published right after it: H2 wrote "made after the text and not prepared with it". *Lean: so.*

**For Nobody, allegedly:** none.

### P13

*The scribe's session P13 (a session of the Agreements pass, not proposal P13 of section 5), 29 November 2026, one commit on this branch: the header brought along to draft 26 as P13 left it on pull request 292 (sha256 `8d69e98a200da7169642641435f7fdf759864c1fe5e7ff8ae45c4328773cf935`). The MOR lead's 12:30, P12's question 11 (`docs/lead/notes/2026-11-29-answers-p11-and-header-research.md` on main, "P12's fourteen, 12:30": "9 and 11: yes, a short pass before the Dubsar package."), the lead's, to check. Nothing decided here.*

| # | Edit | Where | Source |
| --- | --- | --- | --- |
| 1 | A1: a spot no longer shows a sort or `what`; what it asks is its K5 cMIP's parameters, shown through the spot's D group | the section | the lead's 12:30; draft 26, 5.10.1 |
| 2 | C3: a Statement's kinds gain `contest` | the section | the lead's 12:30; draft 26, §4.3, 5.14.1 |
| 3 | A6: Terms' `amount`, an optional field of Terms, in Money's terms, as draft 26 has it; no longer "the amount the Agreements rewrite adds" | the section | the lead's 12:30; draft 26, §4.2, 5.9.2 |
| 4 | The "must add" row for the amount marked written (draft 26 at P13, its sha256) | 4 | mechanical |
| 5 | 2.1: [T]'s spot and its `parties` line without sort or `what`; A6's row: draft 26 has the field, its key open | 2.1 | mechanical |
| 6 | The section's opening note names P13 | the section | mechanical |

**P13's run** (COUNTED, by the scribe's check script, outside the repository, as H2's was run, on the lines P13 changed): every line still traces to a field, A6's Terms amount now to draft 26's `amount` (its key open, so 2.6's "no byte today" stands); no line the ledger says has no line; every quotation P13 added found in `docs/decisions.md` or the MOR lead's note on main, draft 26 or this section as H2 left it; nothing forbidden, but one hexadecimal hash, draft 26's sha256, in this section 8 and in section 4's row, which P13's prompt asks for; no line ending in a space, no tab; the standing check: none of its words added; only the two files of `docs/header/` differ. Counts unchanged: 22 lines; "must add", 26 rows, one marked written.

*End of the companion. The scribe's sessions H1, H2 and P13; a proposal; nothing here is decided.*
