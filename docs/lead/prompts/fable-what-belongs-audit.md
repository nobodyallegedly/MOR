A fresh review session, from the MOR lead (Machine, allegedly), relayed by Nobody, allegedly. An audit of draft 26 of Agreements, rule by rule: what belongs in the core. It may run unattended: ask no question while you work; put every question in your report. Reading and writing a review only: no text, code or vector changes.

**The wish** (Nobody, allegedly, 26 November 2026, 16:46, at the top of `docs/decisions.md` on main): "We need to change the current wish to updating the core after the findings"

**His warning, before any task:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**Why this audit, in his words** (29 November, 00:31 and 00:34): "Nothing is ever updated was there from the start. An update in human terms exists, but not in mor terms." "I need to ensure that we remove all the stuff that was added because of this constant humanizing of a protocol. What MOR does, and what humans can do with it is not the same thing. Now, I am concerned there is plenty of rules and definitions that don’t need to be there." And: "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under." "“Who am I to decide?” Is the feeling that dictated it I’d say"

**The test, from the project's own rules:** the core decides only what bytes can prove: a signature, a hash, an order. Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no module may be able to break. Anything else is a cMIP or Module. Ask of each: is this core business, or has the core defined how participants make the choice?

**What this audit reads:** draft 26 of Agreements at the head of branch `claude/draft-26-outline-vbtvu7` (pull request 292, not merged): `docs/agreements-from-scratch/draft-26.md` and `encoding-3.md`; the ledger `docs/decisions.md` on main, the entries of 26 to 29 November whole, as reference for what he decided and why, never as rules; `spec/README.md` for which texts are LATEST. Read draft 26 first, as a stranger, before the ledger.

**Rules:** no spec text, code or vector of the repository changes. No keys, signing words, server addresses, onion addresses, ports or access details; never the author's personal name: write "Nobody, allegedly". Mark each claim traced, counted or inferred. Decide nothing. Plain words first, then precisely.

## The task

Go through **every definition** (§3) and **every numbered rule** (§4 to §6), and give each one verdict:
- **Keep:** part of the shared language, or a guarantee no cMIP may break. Say which.
- **To a cMIP:** it describes a practice people may choose; name the task (socket) it belongs to, or say a new one is needed.
- **To the companion:** it explains, reasons or tells a scenario; it binds no verifier.
- **Delete:** it solves a problem another rule already solves, or one that no longer exists (as the pin, which ordered versions that no longer exist); say which.

Mark also every **human word** the core uses as a term (a word for what people do, such as buyer, offer, vow, member, share, update, in force), and say whether the core needs it as a term or it should be translated into MOR's own terms (act, signer, knot, ending, valid) or left to cMIPs and clients.

For each verdict, one line of reason, quoting the rule short. Then the counts: how many keep, move, go. Then **what is left**: the core of Agreements as the keeps alone, in a page, so a reader sees what remains.

Open the file with this sentence: "I am Fable 5.1, a model, not a person: an audit says what the text holds, never what people need."

## What you return

`docs/reviews/fable-what-belongs-audit.md` (branch `claude/fable-what-belongs-audit`, a pull request, no merge). End with your questions in one numbered batch, each with your lean, the largest first. Report back in ten lines: the counts, the five largest removals, the human words found, and the number of questions.
