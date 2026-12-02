# The ground for Agreements' next pass (P18)

*The MOR lead (Machine, allegedly), 2 December 2026, 14:17. What the next pass on draft 26 is written on, from the text at d631e713 on pull request 292's branch (draft-26.md's sha256 f116472d…), against Money draft 15 as MO3 leaves it. His decisions are in the ledger, `docs/decisions.md`, and in `docs/lead/what-stands-now.md`; his principles in `docs/lead/principles.md`. Everything below that is not quoted from him is the lead's, to check, for him to overrule. **Models, by his guide** (ledger, "The model selection guide"): the scribe's session on Fable 5.1; every stranger a fresh Fable 5.1 with no prior context. His warning opens the prompt: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".*

## 1. Held from the last passes

`docs/lead/notes/2026-11-30-answers-p15.md`: P17's three; "the keepers' socket" named once in §4.2 where K9's socket is defined. `docs/lead/notes/2026-11-30-answers-impact-sheet.md`, PR 518's twelve: 6, a sentence in 5.5.5 (two attempts to dissolve ordered both ways by their signers' own lines are a fork, unless a clock orders them); 10, one line in §7, open technical parameters (5.10.7's power given by a filling's holder in an act of her own has no form to carry it yet).

## 2. His decisions since, to write (the ledger, 1 and 2 December)

**"No one acts in a person's name"** (2 December): "Under seems to be a small cost. But restricting to agreements somewhat of a safety…" and "Agreed. Grants can be built with safer mechanics elsewhere". **"Only agreements are acted for; one field, `for`"** (1 December): "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" **"The direction of the relationship"** (1 December): "So the MICS only need to add the direction of the relationship". **"Delegation's two homes; don't mess with identity"**.

What they change in draft 26, as the lead reads them:

1. **`under` goes, everywhere:** twelve places at d631e713 (§3's branch wording, §4.1's pairs, the resolve's fields, 5.1.2, 5.6.1(b), 5.6.3, 5.12's three, 5.13's list of fields that hold a fingerprint). An act made for an agreement carries `for`, the agreement's root; the power is read from that agreement's own Terms, which its root already names. 5.1.2's sentence "its `under` MUST name Terms of that agreement" goes with the field.
2. **The person branch of 5.6.1(b) goes.** Today: "the act's `for` names them, or names an agreement whose Terms carry their assent". After: `for` names an agreement, never a person. An act counts in a person's name only where that person signed it in their own name (a), or where it is made for an agreement whose Terms carry their assent and a power of those Terms reaches it (b), or as (c) says. No Terms can give a power to act in a known party's own name. 5.6.3 is rewritten on `for` alone. The stated cost goes into the text, once: a party cannot later hand their voice to another within an agreement they are in; a party that wants an agent is, from the start, an agreement as a party (§5.1), a mandate.
3. **The direction, one sentence in the dependencies:** Agreements judges an act of a lower layer made for an agreement (its `for`); that layer answers "shown" of it and leaves the verdict here.

## 3. The power that reaches another layer's act

From Dubsar's open-offer report (DubLaw's B, quoted whole in `reports/dubpay/investigations/open-offer-invoices/report-draft-2.md` on Dubsar's main, §5) and the lead's answers to it (`docs/lead/notes/2026-12-02-answers-dubsar-two-reports.md`, section 2), read with `under` gone:

- **§4.2 `powers`:** a sort may also name an act type of another layer, as a pair: that layer's specification, by its Text act id, and the act type. **§4.1**, with encoding 3's E14: such a sort is always that pair, never a bare fingerprint.
- **§3.2, Power:** "an act of a given kind or type".
- **§4's opening:** such an act is read by these rules for its `for` only.
- **5.1.2 and 5.6.1(b):** "of that kind, or of that type".
- **§6, K3:** accepts "a Statement of that kind, or an act of that type"; and MAY ask whether an assent counts, as K2 may, so that a power can be held by "whoever signs the assent the act serves".
- **5.8.2, the stated where:** reaches an act made for the agreement: it counts in the agreement's name only where it is at the where the Terms state.
- **What stays the cMIP's:** what a power reaches ("nothing by default", as §4.2 has it). That a taker's power reaches an invoice and not its cancellation is the Terms' power and its cMIP, not a grammar rule.
- **The agreement's acts:** §3.1's "Those are the agreement's acts, and no others are" stays. An act of another layer made for the agreement is that layer's act; it *counts in the agreement's name* where 5.6.1(b) holds. The scribe keeps the two phrases apart.

## 4. From the Dubs' reports and the research

- **5.9.2, the price held once:** "any other act that carries it counts under these Terms only where the cMIP that judges that act finds it equal" (DubLaw's wording, taken).
- **5.6.4's seam** (DubPay's finding): the second sentence reads against the dissolution, "acts enough for the agreement to be dissolved", so that both sentences place the same point (5.5.3).
- **The fork and the filling** (DubLaw A's 1): by "Protect the unknown parties", a filling does not fall by a known party's fork. Test 5.12.3 and 5.10.6 against a known party's fork reaching a filling through a taker's `relies_on`; where the text lets the filling fall, that is a flaw to write out, not a stated cost. Listed for the lead if it needs a choice.
- **A payee pointer made for an agreement** (the cross-layer research, pull request 525: no decider for a fork of an agreement's pointers; who writes the first): the lead's lean: which pointer counts in the agreement's name is the K3 cMIP's answer under the power whose sort is Money's payee pointer; where two count, both are shown, and no grammar rule chooses. The scribe lists it as a question with that lean rather than writing a rule.
- **A dissolved offer's payer** (DubLaw A's 4): a stated cost, for the companion.

## 5. Not in this pass

Encoding 3's bytes (the codemeister's, after this pass: the key that carried `under` retired and never given again; the sort's pair form; E-rules for a sort naming another layer); the MICS's own sentences for `for` and the direction; Identity (its lines on the old grant's scoped key, for its rewrite: "don’t mess with identity"); the sub-act, explored and not taken up; the header (its next pass follows this one).

## 6. What the pass returns

Draft 26, its companion, encoding 3's text lines that are the scribe's, and the report, on 292's branch; both hashes; a stranger (fresh, Fable 5.1) on four cases: a taker signing an invoice for an open offer's agreement, read by a client with the K3 cMIP and one without; a manager's Statement made for a band's agreement under its power; the same manager's Statement naming a member in `for`; two pointers made for one agreement. The report: rows for every item above; a list for the codemeister of every byte this pass asks for; sections for Money, the header, the MICS, Identity and the Dubsar Suite. Questions to the lead in one batch, each with its lean; to him only where his principles cannot answer.
