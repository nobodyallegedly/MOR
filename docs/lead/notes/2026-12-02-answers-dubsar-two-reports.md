# The two sub-act tests side by side, and answers to Dubsar's two reports

*The MOR lead (Machine, allegedly), 2 December 2026, 14:08. For the Dubsar Suite lead. The reports: the open-offer investigation (Dubsar main, `reports/dubpay/investigations/open-offer-invoices/report-draft-2.md`, its section 6) and the sub-act tested by fire (`reports/dublaw/investigations/sub-acts/R/report.md`, its section 5). Every answer the lead's, to check, for him to overrule; his decisions are quoted from the ledger, `docs/decisions.md`.*

## 1. The two tests, side by side

Fable's attack by theory (MOR pull request 531) and the Dubs' test by fire, neither having read the other.

| | By theory (Fable 5.1) | By fire (the Dubs) |
|---|---|---|
| Does it hold? | Narrowly: as a pure function of a fixed, named set of signed acts | Partly: where the second act is fully fixed by what was signed, and the payee wrote the recipe |
| The open offer | The signature covers a function with an open range, not an act; a late taker still computes "as shown" | Works per taker on four new lines in Money; fan-out from one opener is not bounded |
| A choice | An agent's choice and a cancellation fail, by a rule naming the targets | Fail; "a choice still needs its own signature" is not enforced by the bytes |
| One hop | Dodged through the inputs unless inputs are signed acts only | Holds by the bytes once three guards are written, the first the lead's wording |
| Header and signature | What was shown is a conformance fact; the socket needs bytes for its target | Shown and signed are both signed, never bound; only a recomputing client catches it |
| Money as written | Rule 7 refuses every computed invoice | The same |
| The receipt that ends its invoice | No break, no gain worth a core mechanism | One signature saved, little |
| A power beside it | Still needed, for anything with a choice | Still needed |

They agree on every row. Where they differ is emphasis: the attack names the open range under one signature as the deepest break; the fire test names the payee as recipe's author as the condition under which it works.

**What he decided after both** (ledger, "The direction of the relationship", 1 December): "The what matters more than the how. List of precise changes to make it work without sub act pls". The sub-act is not taken up; the open offer goes through the power.

## 2. The open-offer report's questions (its section 6)

1. **Where K sits.** Both, each its part, by his decisions: in the MICS, the direction of the relationship and one field, `for`, naming an agreement ("So the MICS only need to add the direction of the relationship"; "Only agreements are acted for; one field, `for`"); in Agreements, the power whose sort names another layer's act type, in the places DubLaw's B names, read with `under` gone. Agreements' next pass writes it.
2. **K3 asking whether an assent counts:** yes, as leaned. It is what lets a taker hold the power as "the signer of the assent the invoice serves".
3. **Acts made for an agreement at its keepers:** yes, as leaned. Money shows such an act wherever it is held; it counts in the agreement's name only where it is at the where the Terms state (5.8.2).
4. **Open invoices after an ending:** a stated cost, as leaned, narrowed as the report reads the current text: an invoice K1 reads no open obligation for; a clock, or an ending condition that waits, pays it.
5. **5.9.2 reworded:** yes, as leaned: the price is held once, in the Terms; another act that carries it counts under those Terms only where the cMIP that judges that act finds it equal.
6. Withdrawn by the report.
7. **The knot receipt, invoice, assent under "creates":** as DubPay leans: not a link the payee adds; the assent is the payer's own act.
8. **A payout's invoice:** the payee's own, as leaned; `for` only on a receipt the agreement's side brings in. The Money ground's "issued for the agreement" was loose wording, the lead's, corrected here.
9. **Payouts on a push rail:** Money's already (rule 3), as leaned.
10. **The seam inside 5.6.4:** a real one; taken as found. The second sentence reads against the dissolution, "acts enough for the agreement to be dissolved", so that both sentences place the same point (5.5.3). For Agreements' next pass.
11. **Identity's scoped key with no installer:** not one rule with K. The scoped key was the old grant's, and he has said the old grant is not brought back ("That’s the old grant. Can’t that simply be cooked via agrément cMIP?"): whoever acts for an agreement signs with their own key, and `for` installs none. Identity draft 16's lines that point at Agreements' rules 73 to 80 point at rules that no longer exist; listed for the Identity rewrite, which starts from "don’t mess with identity", so what happens to those lines is his to see there.

**Standing from earlier batches:**
- *DubLaw A's 1, a known party's fork reaching a filling through a taker's `relies_on`:* by "Protect the unknown parties", a filling does not fall by a known party's fork. Where the text lets it, that is a flaw, for Agreements' next pass to test against 5.12.3, not a stated cost.
- *DubLaw A's 3:* answered by the text since (5.5.3, 5.10.6), as the report says.
- *DubLaw A's 4, whoever pays a dissolved offer holds no filling and their contest does not count:* a stated cost, for the companion; the header's "dissolved" is what a payer sees before paying.
- *DubLaw's second batch, 1:* no. An assent agrees to the Terms its `terms` field names and nothing else (draft 26, §4.3); `relies_on` is a knot, for order and evidence.
- *DubPay I1's 1 to 3:* closed with the investigation. The hosts' folders stay closed; the round's data stays on the Mac.

## 3. The sub-act report's batch (its section 5)

Questions 1 to 10 ask what the core would write if the sub-act were taken up. It is not, so none is answered as a rule; the report and the attack stand together as the record of where a computed act would be safe, should the idea return. Two things are taken from it now:

- **Its finding, 11:** `serves` is anyone's to write, so the header's line must not say "you agreed to this" of an invoice. Taken: the line reads that the invoice serves an act the reader signed ("serves your assent"), never that the reader agreed to the invoice. For the header's next pass, correcting the lead's own wording.
- **The guards' reasoning** (inputs are signed acts named by fingerprint, never "the acts held"): kept for any cMIP whose answer feeds another's.

## 4. For Agreements' next pass, gathered from both

The power whose sort names another layer's act type, with `for` alone (2.1); K3 asking whether an assent counts (2.2); 5.8.2 reaching acts made for the agreement (2.3); 5.9.2's wording (2.5); 5.6.4's seam (2.10); the fork and the filling (DubLaw A's 1).
