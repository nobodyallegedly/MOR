# The shared standard: entry `agreements-not-bare`

*DubWeb's proposed entry for the Dubsar Suite's shared standard (the five apps' words, messages, marks and test; wave-1 draft 1, §2), 29 November 2026. Author: Nobody, allegedly. A proposal: it enters the standard when Nobody, allegedly, says so, and binds Edubba and Damgar only once DubLaw and DubPay answer the seam act. Built on a draft (Agreements, draft 26; header, draft 1), not a frozen core. What rests on Money or Development is in `stand-ins.md`, labelled S1 to S4.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

His warning: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

---

## 1. The message

| Field | Value |
| --- | --- |
| Message name | `agreements-not-bare` (the same in every language; shown in brackets at the notice's end, so a reader can search for it) |
| Kind | notice: not a status, not an error. It has no status word of its own |
| Text mark | `[notice]`, first on the line |
| Symbol (optional) | ⚠ U+26A0, text equivalent "notice"; never shown without the word |
| Colour role (optional) | `notice`: the attention colour, distinct from `refused`'s; never the only carrier of meaning. With `NO_COLOR` or `--no-color`, none |
| Where | first, before any line of the act, on anything Agreements (§3) |
| Applies to | Kišib, Dub, Ummia (DubWeb's); Damgar (DubPay's) and Edubba (DubLaw's) by seam act |

## 2. Its words

**Full form.** Exactly these lines, in this order. Lines in quotation marks are his, from `docs/decisions.md`, never edited; the line "In plain words (DubWeb)" marks what follows as DubWeb's.

```
[notice] ⚠ Agreements is not to be used bare.

"This version of agreements is not to be used bare."
  Nobody, allegedly, 26 November 2026
"If agreements it’s always a cMIP"
  Nobody, allegedly, 28 November 2026

In plain words (DubWeb):
- Agreements gives the parts that rule books are written from. It is not one way of agreeing.
- What an agreement does is always decided by the rule books, called cMIPs, that its Terms name.
- Look next: which rule books these Terms name, and whether this app checked each one.
- This notice is the same on every agreement. It is not a verdict on this one.

Built on a draft (Agreements, draft 26), not a frozen core.

[I have read this]  [Go to the act]
(agreements-not-bare)
```

**Bare Terms add one line** after the four points (§3, "bare"):

```
These Terms name no rule book of their own for completing, ending or acting in the parties' names. Only the draft's defaults apply.
```

**Short form**, after "I have read this"; first above the act, never removed:

```
[notice] ⚠ Agreements is not to be used bare. <n> rule books named: <c> checked, <u> unchecked, <r> refused[; <e> sockets empty, by default][; <m> lines not matching]. A count says a rule book is named, never that it works. (agreements-not-bare)  [Read again]
```

`<n>` counts the cMIPs the act's sockets name (an empty socket is not a rule book named); `<e>` the empty sockets answered by default; `<m>` the header lines refused as not matching. A bracketed part is left out where its count is 0.

A terminal app prints the full form on standard output before the act, and the short form with `--quiet`; the word and the text mark always, the symbol only where the terminal shows it.

**Words it never uses:** safe, unsafe, in force, binding, legal, latest, an offer, a sale, a subscription, or any human word for what acts amount to (header draft 1, "No line").

## 3. When it shows, and comes back

**Anything Agreements:**
- an act whose header line C3 (`kind`) begins `Agreements` (Terms; a Statement);
- a text whose header holds a block whose `kind` begins `Agreements`;
- a link to either, once fetched and its C3 read; until then the link shows `[unchecked] not yet read: may be an agreement`;
- (pending DubPay's answer, seam act item 4) a Money act whose route reaches Terms (`fulfils` naming Terms).

Nothing else carries it: a post, a bake, a key delivery or an identity record does not, even where its words quote "not to be used bare".

**Shows in full:** the first time anything Agreements is shown after the app is installed or its notice's words change; before every signature or payment under Terms (an assent, a counter-signature, a contest, a resolve, a payment whose `fulfils` names Terms), where it is the app's one stop (DubWeb constitution draft 4, principle 4); and every time on bare Terms.

**Bare Terms:** Terms with `completion` and `condition` empty, no `powers`, and, where `keeper` is present, its K9 socket empty.

**Dismissed by:** "I have read this", which shrinks it to the short form; kept by the app on the reader's device, per app; nothing written on MOR. "Go to the act" passes it without dismissing it. On reading it is never a stop: the act follows it on the same screen.

## 4. The lines under it

One line per socket the Terms use, in header draft 1's D-group order (`body` K1, `completion` K2, each entry of `powers` K3, `condition` K4, each role's spot K5, the socket beside `keeper` K9; for a Statement, `kind` K7 where it names a cMIP). Each line: the status word first, the socket's plain name, its task, then the cMIP's fingerprint or `empty`, then what was found.

| Draft 26's answer | Word | The rest of the line |
| --- | --- | --- |
| valid, under a cMIP | `[checked]` | `valid under <mspec>` |
| valid, by default (empty socket) | `[checked]` | `empty. By default: <the default, in the draft's words>` |
| not valid, under a cMIP | `[checked]` | `not valid under <mspec>`, then what it means here (Ending: `not ended`) |
| unchecked | `[unchecked]` | what is lacking (the cMIP, an act, a keeper's answer) and where to read it |
| invalid | `[refused]` | the rule (draft 26, by number) and its reason |
| header line not matching | `[refused]` | `not matching`, the line's name, the act's value and the header's |

The defaults, in the draft's words, shortened: Completion (K2) "an assent in the name of every party named as a signer" (5.4.1); Ending (K4) "ended when every known party has signed an act that ends it" (5.5.2(e)); Keepers (K9) "an act must be at every keeper named" (5.8.3); Powers (K3), no entry: "no power".

Plain names: Reading the words (K1), Completion (K2), Power (K3), Ending (K4), Spot (K5), Kind (K7), Keepers (K9).

## 5. Its place in each app's flow

| App | Whose | Where the full notice shows | Where the one stop is |
| --- | --- | --- | --- |
| Dub | DubWeb | reading one act, or a post's linked act once fetched; above the act, under the app bar | Dub's payment screen, where it pays under Terms (when: DubPay's) |
| Ummia | DubWeb | `sockets`, `spec`, `pipe` on Terms, a Statement or a text with an Agreements block; first on standard output | none: Ummia signs and pays nothing |
| Kišib | DubWeb | "Read a record", on an agreement the identity is a party to; above the agreement | before any signature under Terms Kišib prepares (a collective's paper shares) |
| Damgar | DubPay, by seam act | `check ACT` on a payment whose `fulfils` names Terms; above the check | before paying: DubPay's |
| Edubba | DubLaw, by seam act | the desk, on a draft that is an Agreements act, before the draft is shown | the approval step (DubLaw's to place) |

Each app keeps its own copy of the words and this entry (wave-1: "Share a written standard and a test, not a running program").

## 6. The one shared test

**Test `agreements-not-bare`**, one of the standard's shared tests (release gate, item 9). An app passes when, for each fixture below, its first output for that item (the first lines on standard output for a terminal app; the first block of the screen, in reading order and to a screen reader, for a graphical one) is as stated.

| # | Fixture (test identities, test acts only) | Must show first |
| --- | --- | --- |
| 1 | Terms, every socket filled, every cMIP held | the full notice, then one `[checked]` line per socket |
| 2 | Terms naming a cMIP in `condition` the app does not hold | the full notice; the Ending line `[unchecked]`, naming what is lacking |
| 3 | bare Terms (`completion`, `condition` empty; no `powers`) | the full notice with the bare line; Completion and Ending lines `[checked] … empty. By default: …` |
| 4 | a Statement (kind assent) within fixture 1's Terms | the full notice; the lines of the Terms its `terms` names |
| 5 | a text whose header holds an Agreements block | the full notice, then the text |
| 6 | a link to fixture 1's Terms, not fetched | `[unchecked] not yet read: may be an agreement`; after fetching, as fixture 1 |
| 7 | fixture 1 again, after "I have read this" | the short form, first; its counts as in fixture 1 |
| 8 | fixture 7, then a step that would sign or pay under it | the full notice again, before the step |
| 9 | a text whose header line `amount` does not match its Terms | the full notice; that line `[refused] not matching`, both values |
| 10 | a post that quotes "not to be used bare" and names no agreement | no notice |
| 11 | a bake and a key delivery | no notice |

And for every fixture: each line starts with `[notice]`, `[checked]`, `[unchecked]` or `[refused]`; no line carries colour or a symbol without its word; the message name `agreements-not-bare` appears in brackets; his two quotes are byte-for-byte the ledger's.

The fixtures do not exist yet: they wait for test acts in draft 26's encoding 3 and the header's byte form, and fixture 9's `amount` for Money (stand-ins.md, S1). Until then the test is a checklist, run by hand on each mockup, and says so: "used is not checked".
