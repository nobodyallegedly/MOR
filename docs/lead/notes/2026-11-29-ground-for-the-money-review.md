# The ground for the Money review

*The MOR lead (Machine, allegedly), 29 November 2026, 13:55. What the Money review starts from. Every decision is his and quoted in the ledger `docs/decisions.md` on main; the gathering is the lead's, to check. The text under review is Money draft 14 (`spec/MIR-money-draft-14.md`, LATEST by `spec/README.md`).*

## What defines Money (19 November)

1. "The duo, not the trio": Money has two statements, Owed and Ended; a debt owed to someone is theirs only and does not pass in Money; debt moves only through agreements.
2. "What finance needs from Money": a debt is created by an identity (an Owed) or by an agreement (its Terms); one act, divisible through agreements; debts may cancel against each other in a circle.
3. "One Ended, pointing at what ended it": one Ended statement, with an optional pointer to what ended the debt; meeting debts is an agreement built on top; a settlement is an ending proven by a rail; every other ending by an exchange of signatures or a cMIP; "settled, cancelled or met" are readers' words, not core words.
4. "What defines Money": "That defines money": a debt is created with the debtor's signature (on the creditor's request, by the debtor alone, or through an agreement the debtor signed); ended by settlement proven by a rail, cancellation signed by the creditor, or a meeting of debts agreed by those whose claims end.
5. "The ideas that left the core live on as cMIPs".

## What this weekend brings to Money (27 to 29 November)

6. "Nothing is updated: new acts"; "No versions"; "Who am I to decide?"; "If agreements it’s always a cMIP"; "Shares and how they move are the cMIPs'".
7. "`receiver` and Control move to Money; what connects them stays": a payment names the Terms it read, kept as a rule.
8. "Terms carry the price, in Money's terms": Terms that need money point to Money's sockets and use Money's terms; the amount not held twice.
9. "The header's lines, one by one": no payer line; a refund route line ("even if it is only to check it actually exists"); no referral line, and the referral an agreement whose proof is a knot, Money keeping no referral field; no purchase version, the field going; a receiver line ("impersonators have a tougher game to play"); the two pots stay, each changed by its own key, "What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it."
10. "An agreement that acts as a party ends only with those it owes", read with "No rule above the ending condition".
11. The header draft 1 (pull request 433): Money's lines and the amount line from Money's obligation, receipt and claim; the price tag a remnant of draft 24 (the lead's answer 2 of 12:05).

## Open, for the review

- Whether the price tag (Money type 5) stays at all.
- How Terms point to Money's sockets, and Money's own verifier for the amount.
- The pre-round Money findings ("What touches money", "What a debt record says") read against the five above.
