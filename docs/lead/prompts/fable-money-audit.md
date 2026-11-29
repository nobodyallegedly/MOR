A fresh review session, from the MOR lead (Machine, allegedly), relayed by Nobody, allegedly. An audit of Money draft 14, rule by rule: what belongs in the core. It may run unattended: ask no question while you work; put every question in your report. Reading and writing a review only: no text, code or vector changes.

**The wish** (Nobody, allegedly, 26 November 2026, 16:46, at the top of `docs/decisions.md` on main): "We need to change the current wish to updating the core after the findings" On the order (27 November, 14:53): "We finish this rewrite of agreements, then we turn our attention to money, and after that we’ll tackle development."

**His definition of Money** (19 November, ledger "What defines Money"): "In summary, debt is created by the creditor and accepted by the debtor, or is there another path? Then it is ended by the terminator, which can be a settlement agent, a cancellation or a meeting of debts." and "That defines money"

**His words that guide the cut** (ledger, 28 and 29 November): "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under." "“Who am I to decide?” Is the feeling that dictated it I’d say" "Nothing is ever updated, it’s new acts." "Here again, we”re talking shares and how they move. Nothing in the core answers this. It’s all in the cMIPs" "Yes, let’s keep the pots, with their two keys. What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it."

**The test, from the project's own rules:** the core decides only what bytes can prove: a signature, a hash, an order. Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no module may be able to break. Anything else is a cMIP or Module. Ask of each: is this core business, or has the core defined how participants make the choice?

**What this audit reads:** Money draft 14, `spec/MIR-money-draft-14.md` on main, first, as a stranger; then the ground `docs/lead/notes/2026-11-29-ground-for-the-money-review.md` on main, and the ledger entries it names, whole, as reference for what he decided and why, never as rules; the MICS v37 where draft 14 leans on it; draft 26 of Agreements at commit 6b058a9a (pull request 292) for what Money must meet; the header draft 1 (pull request 433), its Money lines; `spec/README.md` for what is LATEST. The audit of Agreements, `docs/reviews/fable-what-belongs-audit.md` (pull request 392), shows the form; read it for the form only.

**Rules:** no spec text, code or vector of the repository changes. No keys, signing words, server addresses, onion addresses, ports or access details; never the author's personal name: write "Nobody, allegedly". Mark each claim traced, counted or inferred. Decide nothing. Plain words first, then precisely. No human word used as a core term.

## The task

Go through **every definition** and **every numbered rule** of draft 14, and give each one verdict:
- **Keep:** part of the shared language, or a guarantee no cMIP may break. Say which; say whether it fits his definition (created with the debtor's signature; ended by a rail's proof, the creditor's cancellation, or a meeting agreed by those whose claims end).
- **To a cMIP:** a practice people may choose (routing between the pots, splits, fees, conversion, and the like); name the task, or say a new one is needed.
- **To Agreements:** it is an agreement's (a meeting of debts, a debt an agreement opens, the referral, shares).
- **To the companion:** it explains, reasons or tells a scenario.
- **Delete:** it solves a problem another rule already solves, or one that no longer exists (versions, publications, the purchase version, the referral field, the price tag if nothing needs it); say which.

Mark every **human word** used as a core term, and say whether it is translated into MOR's terms or left to cMIPs and clients. Check every **knot** Money needs with Agreements (a payment names the Terms it read; `settlement`; the amount in Money's terms) and say whether both sides meet. Then the counts, and **what is left**: the core of Money as the keeps alone, in a page.

Open the file with this sentence: "I am Fable 5.1, a model, not a person: an audit says what the text holds, never what people need."

## What you return

`docs/reviews/fable-money-audit.md` (branch `claude/fable-money-audit`, a pull request, no merge). End with your questions in one numbered batch, each with your lean, the largest first: first those for the MOR lead (form, bytes, where a rule sits), then those for Nobody, allegedly, one at a time. Report back in ten lines: the counts, the five largest removals, the human words found, what is left in five lines, and the number of questions in each batch.
