# The ground for Money's third pass (MO3)

*The MOR lead (Machine, allegedly), 2 December 2026, 14:02. What the third pass on Money draft 15 is written on, from the text at 50dc49b6 (`docs/money-redraft/`, pull request 509). His decisions are in the ledger, `docs/decisions.md`, and in `docs/lead/what-stands-now.md`; his principles in `docs/lead/principles.md`. Everything below that is not quoted from him is the lead's, to check, for him to overrule. **Models, by his guide** (ledger, "The model selection guide"): the scribe's session on Fable 5.1, since it extends an existing text; every stranger a fresh Fable 5.1 with no prior context.*

## 1. Held from the second pass

`docs/lead/notes/2026-11-30-answers-mo1.md`: MO2's eleven, all as leaned (on 9: "closed" is a fact about the acts held, never a third answer); tasks 16 and 17 kept for routing and custody.

## 2. His decisions since, to write (the ledger, 1 December)

**"The direction of the relationship"**: "So the MICS only need to add the direction of the relationship". A layer judges only by its own rules and those below it; of what rests on a layer above, it answers "shown", the verdict left to the layer that holds the rule.

**"Only agreements are acted for; one field, `for`"**: "I’d make it agreement only, with the under still needed?" and "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" One field, `for`, naming an agreement; `under` goes; a mandate is an agreement of its own.

**"Delegation's two homes; don't mess with identity"**: "Something tells me… don’t mess with identity". Nothing in this pass changes what Money asks of Identity.

What they change in Money, as the lead reads them:

1. **`under` goes, everywhere.** Rule 4, the three field tables' rows ("`for`, `under`: together, or neither" becomes `for` alone), the dependency line, the open parameters' line, the companion. An act made for an agreement carries `for`, the agreement's root, and nothing more: an agreement has one Terms act, so its root already names the Terms that hold its powers.
2. **Rule 7 accepts an invoice made for the payee agreement.** Today "an invoice signed by anyone else is invalid". Where the invoice's payee is an agreement's pointer and the invoice carries `for` naming that agreement, it is not invalid for its signer: Money shows it, "made for" that agreement, and whether it counts in the agreement's name is Agreements'. An invoice whose signer is neither its payee nor acting for a payee agreement stays invalid.
3. **Money stops at what it sees.** The cross-layer research (pull request 525, its section 4.2) found Money's own answers in rules 5, 7, 14 and 15 turning on a name Money says it does not read. In each of those rules, where the answer depends on whether an act counts in an agreement's name, Money answers from its own facts (the signature, the amount, the pointer entry, a receipt meeting an amount) and answers **shown** for the rest, naming the agreement the act is made for. "Settled", "closed" and "invalid" in an agreement's name are never Money's alone. The scribe locates each sentence, quotes it in the report, and writes it so.
4. **The dependency line** says it once, in the words of his decision: Money judges by Money's rules and those below; of an act made for an agreement it answers "shown".

## 3. Not in this pass

- **The power that reaches a Money act** (a power's sort naming another layer's act type; whoever signs an assent holding it; its reach being invoices and not a cancellation): Agreements' next pass, where powers live. Money names no power.
- **A payee pointer made for an agreement:** who may write its first version, and what decides a fork of an agreement's pointers (the research's finding: draft 26's resolve reaches Statements only). For Agreements' next pass; Money shows such pointers and decides nothing between them. The scribe lists what Money's text needs from that pass.
- **The MICS's own sentence** for the direction and for `for`: the MICS rewrite. Money writes `for` as its own field until then, as draft 15 already says of the common fields.
- **The sub-act:** explored and not taken up (ledger, "Sub-acts: "also sign this", one hop"; "The direction of the relationship").

## 4. What the pass returns

The MIR, its companion and the report, on 509's branch; both hashes; a stranger (fresh, Fable 5.1) on three cases: an invoice a taker signs for a payee agreement, read by a Money-only client and by one that reads Agreements; a receipt answering it; an invoice signed by a stranger for an agreement it has nothing to do with. A report with rows for every item above and sections for Agreements, the header, the MICS, the Dubsar Suite and the codemeister. Questions to the lead in one batch, each with its lean; to him only where his principles cannot answer.
