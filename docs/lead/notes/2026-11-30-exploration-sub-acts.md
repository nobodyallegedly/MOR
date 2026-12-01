# An exploration: sockets feeding sockets, and sub-acts

*The MOR lead (Machine, allegedly), 30 November 2026, 20:36; added to 1 December, 06:57. **Exploration, nothing decided**: a conversation with Nobody, allegedly, between 20:23 and 20:36, after reading the cross-layer research (pull request 525). He chose to share it with the Dubsar Suite for its reaction and to sleep on it; it is not in the ledger. His lines are quoted as he wrote them; everything else is the lead's.*

## The thread

**Which way reading works.** He: "I read and act according to what I have read works top down only?" The lead: naming works in every direction (any act may point at any act by fingerprint); judging works top down (a layer gives "valid" only by rules it holds, so of an act above it, only "shown"); acting is a person's, on anything they read.

**A socket feeding a socket.** He: "What about a socket feeding info to another socket, but not on the same layer" The lead: one cMIP's answer as another cMIP's input. A cMIP is not the core and is not bound by layers; "valid" always names its cMIP, so the answer reads "valid under Y, given what X answered". Safe, as the lead reads it, if three hold: inputs declared (Development's task table says what each task accepts, another task's answer included); no loops; reproducible from bytes (without both cMIPs and the acts, "unchecked"). No new rule in the core: the table carries it.

**The open offer, in sockets.** He: "So, the agreement cMIP take the assent from unknown party and plugs it into a cMIP on the Money layer" The lead: Ana's Terms with a price and an open spot; Ben's assent; the agreement's cMIP answers that he filled the spot; a Money-side cMIP takes that answer, the price and Ana's pointer and gives the invoice; Ben's receipt answers it. Nobody needs to be awake to issue anything.

**The friction.** He: "The friction is signing the invoice?" The lead: yes. An invoice was said to be a MOR act ("Invoices and receipts", 30 November), so it has a signer, and a thousand takers would need a thousand signed invoices: the simulation's manual and batched invoices. Computed from Ana's Terms and Ben's assent, the open offer's invoice would carry no signature of its own; the signatures sit in the acts it comes from.

**A sub-act.** He: "Ok, it’s a sub act isn’t it" The lead: something the bytes can name and answer, whose signatures sit in the acts it comes from. It needs a name, so that a receipt can answer it and an invoice end close it: computed, as the fingerprint of the acts it comes from with the cMIP that combined them; anyone holding them computes the same name. Its trust is the computing cMIP's; without it, "unchecked".

**A sub-act socket, and its line.** He: "So, there could be a sub act socket. The header would show it exists, and what it plugs into" The lead, as three small things in the core: a task in Development's table ("from these signed acts, compute this sub-act"), naming what it accepts and which task its result plugs into; the computed name; a header line on the act that opens it, shown before anyone signs ("assenting opens a sub-act: an invoice of 10 to Ana, by cMIP X, into Money"), by his test, "what is needed in order to decide must have the human translation of the bytes". What a sub-act computes and when stays the cMIPs'. He: "Yes, I think we got to something interesting. Worth sharing with the Dubsar team just to see reaction and then sleep on it"

## The morning after (1 December, 06:46–06:56)

*Still exploration, nothing decided; Dubsar's report on the open offer (DubPay I5, draft 2) read beside it.*

**The report, in short (DubPay's).** By the texts nothing is missing where the seller signs each taker's invoice, by hand or from her own node with her own key; by his measure one ingredient is missing, a power whose sort names another layer's act, for a push rail with only the taker online, or a signer narrower than the seller's whole key.

**Sign one, get two.** He: "The idea of the sub act is that it sits under the signed acts that requests it and inherit its signature. It’s a sign one get two combo, in theory" The lead: it holds where the signed act names the cMIP that computes the sub-act; a signature covers only the bytes it signed, so the signer signs the recipe as well as the ingredients.

**Where it can sit.** He: "Who holds authority? The identity layer. So, that is not a layer… then, development is also not a layers it’s a free electron. We’re left with text, envelopes, money and agreement. Question is… should sub-acts only sit under agreement layer acts, or is there an utility to have it elsewhere." The lead: a sub-act can only be what public bytes fully determine. Text, little (human words cannot be computed); Envelopes, none (a secret cannot be computed from public bytes; a key released after payment is a service); Agreements, the clear home (an assent opening the taker's invoice; a split's payouts); Money, the invoice end computed from a receipt that meets it. The lead read his framing of Identity and Development as a thought to hold; the MICS still counts six layers.

**Chaining or not.** He: "The money example you used is money to money through. Isn’t that just acts chaining?" The lead agreed, then he: "Wait… no, I was wrong. The second act does not inherit the signature, which is the purpose of the sub act" The lead's reading, which he confirmed: chaining gives two signed acts; a sub-act gives one signed act and a second carried by its signature. Inside a layer it is useful where the second act is fully decided by the first; in Money, only where the receipt is signed by the one who could have closed the invoice, the payee.

**"Also sign this."** He: "Yes, sub-act socket really means “also sign this”" The lead: one signature covers two acts, the one signed and a second a named cMIP computes from it; safe where the signer sees the second before signing, and where what computes it is fixed in what is signed. A choice (a cancellation; an agent deciding what to sell) still needs its own signature.

**Its text.** He: "Yes, the sub act needs its full text somewhere so naturally it’s on the same header as the act above"

**Never bare; one hop.** He: "So, sub-acts is not be used bare. It plugs into a cMIP on the target layer. Its purpose is to sign multiple acts with a single signature. Question? Can it be chained? Why and why not?" The lead: chaining would carry whole workflows, but a person could no longer read what a signature covers past one step, the recipe would drift from what was signed, chains could loop or fan out, "unchecked" would spread, and a chain could run a lower layer into a higher one; the lead leaned one level, as draft 26's "One level" for an agreement's signature. He: "That is what I also thought. One hop, never more. How can that be ensured? Have the sub act socket only on the agreement layer?" The lead: by a rule in the MICS rather than a layer limit: only an act with its own signature may open a sub-act; a sub-act has none of its own, so it cannot open another; any verifier checks it from bytes. He: "True, the verifier sees the unsigned act, the socket and the signature. It knows it’s a hop." Then: "Yes pls. I think we can start to test the idea"

**The outline, as it stands (the lead's gathering of his lines, to check):** a sub-act socket means "also sign this": one signature covers the signed act and a second that a cMIP named in it computes; never used bare, it plugs into a cMIP on the target layer; its full text sits on the parent's header, shown before signing; one hop, never more, by the rule that only an act with its own signature may open one. A choice still needs its own signature.

## Open, for the morning

Whether an invoice is always a signed act, or may also be a sub-act; whether "sub-act" is a word of the MICS; how this sits beside the cross-layer research's N1 to N3 and Dubsar's report on the open offer.
