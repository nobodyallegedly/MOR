# Removed from the core: the list for Dubsar

*The MOR lead (Machine, allegedly). Started 11 December 2026, at his word: "Also, could you please keep a list of features removed from the core to later give to Dubsar as they will need to build the cMIPs that replace them". A running list, kept by the lead and added to as each part of the MIR is written; it is completed from each part's report, which lists what that part removed. It decides nothing. For each thing: what it was and where it stood; the ledger entry or his line by which it left; and what it can be rebuilt from, which is the lead's reading, to check, never a design. "Ingredients" are what the core still gives. Order within a layer is the order of removal.*

## Agreements

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **The collective**: a group as a thing of the core, its areas, its members acting for it | The MICS v37; Agreements up to draft 25; Identity draft 16 | "A collective as such does not exist in MOR anymore"; "That is gone. It was replaced by the concept of agreement as a party" | An agreement as a party; a small face agreement and appointments under powers, or a flat register (the Control research, PR 553, three shapes that hold) |
| **Control**: who may act for a group on what, and changing that without everyone signing again | The control model; the Control socket | "Control is gone, agreements rebuilds it"; the ledger, "Control is gone; the core has what rebuilds it" | Powers in the Terms, each with its cMIP (task K3), which reads the acts held; a later act read under a power as the one that now counts |
| **The accounting of money received and passed on** | The old K6 socket | The same entry | Sums over receipts made for the agreement; the knot between a receipt and its invoice is all Money keeps |
| **The grant**: one person's act giving another their voice; the scoped key, the grant key | Agreements, Identity draft 16, Text draft 11 | "Agreed. Grants can be built with safer mechanics elsewhere"; "No one acts in a person's name" | A mandate: an agreement between the two, the delegate acting for the agreement, never in the person's name |
| **`under`** | Statement key 5 | The ledger, "Only agreements are acted for; one field, `for`" | `for`, naming an agreement |
| **Versions and updates of an agreement; the clone** | Agreements up to draft 25; the MICS's "cloned across" | "Nothing is ever updated, it’s new acts"; the ledger, the stint of 26 November | A dissolution and a new agreement whose Terms carry a closing pointer; to a successor protocol, two acts |
| **Shares and stakes, how they move; §5.11; referrals** | Agreements up to draft 25 | "§5.11 goes"; "Shares and how they move are the cMIPs'" | The words and their cMIP (task K1); a split cMIP |
| **The keeper's ordered record** | Agreements' keeper record, type 2 | The ledger, "The keeper's ordered record is a service, not the core" | A relay in the role of keeper, the stated where; how many keepers count is a cMIP's (task 24). For order between signers: an anchoring Module under task 11, named by the Terms, and not a service beside them, which the draft reads only as evidence a reader may show (Agreements, 5.8.1 and 5.13.3; corrected on 12 December from "an ordering service above", on the reading of the Fable window that went through the simulation) |
| **The report block**: a call, a report, the two halves matched | A proposal for the MICS (docs/lead/proposals/report-block-2.md); the old K8 socket | "Can it be created within a cMIP or does it need something in the core?"; "Agreed for the previous one" | Statements of a kind a cMIP defines (task K7), tied by a knot; an unanswered call is an absence |
| **A clock, and time** | Agreements draft 26 before P20; the MICS; Development's task 11 wording | "No such thing as a clock on MOR. There is anchoring."; "But why in Mor documents? It explains cMIPs stuff" | The anchoring task (11) and the Modules under its cMIP; what a moment is, and before and after it, is the ending-condition cMIP's (task K4) |
| **Extensions and xtypes as a field of the Terms** | Agreements up to draft 25 | Gone with draft 26; the kinds wait for Development's part | To say at Development's part |

## Identity

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **The collective's identity** (a genesis with no signing key, a founding agreement) | Identity draft 16 | "That is gone." | An agreement as a party; where a face with keys is wanted, an ordinary identity whose keys the group looks after by its own arrangements |
| **The chain signature**: the chain key's signature on one act | Identity draft 16, type 16 | "If it is not needed, why keep it." | Nothing needed. Its format is kept in the part's companion; the MOR2 case study may take it up as a post-quantum signature on a single act |
| **Reliance**: a disowned act kept alive because another identity acknowledged it | Identity draft 16, rule 34; "valid by reliance"; rule 36 | The ledger, "Disowning stays in Identity; relying moves to Agreements" | In the core still, moved: Agreements' rule on an act disowned by its maker and relied on by another party, answered **disputed**. How a dispute is settled is the cMIP's the parties chose |
| **The witness act**: "I received this act and rely on it" | Identity draft 16, type 15, rules 10 and 11 | The ledger, ""Disputed" joins the answers; succession retires from Identity…" | To keep an act visible, it is reposted. A general "I rely on this" outside any agreement has no use in the core; a community that wants one defines an act type in a cMIP |
| **Succession**: one identity naming another as its successor | Identity draft 16, section 8 | "an entire identity should not become someone else’s"; "It feels like most of this should be doable with agreements with a “inheritance” cMIP." | An inheritance cMIP: an agreement, the other side assenting, pointed at by a declaration in the chain key's slot |
| **A transfer that points at another MOR identity** | Never written as such | "I don’t see a use for it…" | The same inheritance cMIP. What the core keeps: the end of an identity, one way, with a pointer to another protocol; and the link, for a pointer while alive |
| **A post-quantum signing-key scheme as a founding scheme; "the door"** | Never specified; decided and set aside, 3 and 6 December | "I think MOR is fine as is for now." | A signing-key specification published and implemented by one client, as a rehearsal, in Dubsar, to inform MOR; candidates in the cryptography research (PR 554); the MOR2 case study |

## Text

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **The grant key and a collective's decision as `objects` of a text act; the two pointers to a grant and to a decision** | Text draft 11 | As for the grant and the collective | Nothing in Text; an agreement's acts name the Text acts they need |
| **A definition of "plain text"; bounds on what a renderer does** | Never in the texts | The lead's answer to the compromised-client audit (PR 575): no new core line | A Dubsar document for clients; the audit's findings F1, F2, F3 and F5 are its ground |

## Envelopes

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **The vow**: naming in words something MOR cannot hash, a good, a service, a seat | Envelopes draft 12, type 5 | "the vow leaves" (the ledger, "The header's lines, one by one") | A Text act and an agreement's Terms; a cMIP for offers |
| **Acknowledgement**: `acks`, "I received this" | Envelopes draft 12, rules 17 to 19 | With reliance and the witness act | A party's own act within the agreement that rests on another (it names it in `terms`, `for` or `relies_on`); references (`refs`) for everything else |
| **What a seller owes after a delivery into a thief's window** | Envelopes draft 12, section 13 | The lead's ground for Envelopes; the bare minimum | The agreement's cMIP |
| **Whether a reply is delivered to the one replied to** | Never decided | "However, this is transport and we decided not to decide the matters." | What a transport's own statement says; a convention between clients |
| **What a locked bake still shows** (the Module that plays it, the work's fingerprint, the size) | A stated cost that was not written | "I think it”s ok for Dubsar to state so…" | A line in Dubsar's documents; the specs already say it |

## Money

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **Debts and credits as acts; the receiver; a Control socket in Money** | Money draft 14 | The ledger, "Invoices and receipts"; "Control is gone…" | Invoices, receipts and invoice ends; the payee pointer; powers in the Terms |
| **The rule on a theft** | Money draft 14, rule 29 | Gone with draft 15 | A custody cMIP (task 17) and the anchoring task; the loss is the owner's where no anchoring is named |
| **The split** | Money draft 14 | "The split is no task of Money's" (draft 15) | A split cMIP under the words' task (K1) |
| **Conversion as a task** (number 7): how a conversion is priced and evidenced | Money drafts 14 and 15; Development's table | "I think conversion is an agreement built above money." | An agreement between whoever converts and whoever uses them, under a cMIP; Money sees only the invoices and receipts it produces. The number 7 is not reused |
| **Who bears a payment made to a pointer its owner later disowned** | Money draft 15, rule 5, "counts" | "MOR stops at what it can compute. This is a clear “cannot compute” case. Humans have to settle it, and contest could follow if not settled right." | The agreement's cMIP and people; the rail's proof or an anchoring as evidence of the order; a contest |
| **Who may see receipts; "public views SHOULD aggregate"** | Money draft 15, rule 17's last paragraph | The bare minimum; M1 moved it to the companion | A client's choice; a Dubsar document |
| **A rule for a rail that splits in two** | Never written | "It’s module business." | A new rail Module for the side that changed; the payee chooses which it accepts |

## Across layers, and outside the core's texts

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **Sub-acts: "also sign this", one hop** | Explored 30 November to 1 December, never written | Not taken up; the open offer goes through the power | A power whose sort names another layer's act type |
| **The byte form for a set of acts** | Asked of the MICS | The later line stands: a cMIP's | A cMIP |
| **The first hop from an identity to its home; indexers** | Left to "clients and indexers" | "I’m not trying to build a town square." | An identity shared with a pointer to its home, its form a cMIP's (the Dubsar app has a first version); indexers built above, being listed by a user's own agreement; the outbox research (PR 566) as background |
| **A link from an act to the client that made it** | Never in the core | "Let’s take the publishing of it only. If communities wish to build tags let’s check that they have what they need to build it above" | A tag by convention, hung on an act's references; the core gives the client's publishing (Development's part, to write) |
| **Relief for a device that must keep many connections open** | Not the core's | "I think it’s worth encouraging Dubsar to look into “self hosted aggregating relays for the user’s needs”" | A relay a user runs or chooses, which gathers what they follow; every act proving itself |
| **The relay program; the gauntlet; clients and their sites** | The MOR repository | "MOR is MOR"; "Anything that is not core moves there" | Already Dubsar's, by the move |
| **A simulated run with a compromised popular client** | Asked on 10 December | "Trying to make MOR1 perfect will slow MOR down." | If wanted, a scenario of Dubsar's own |

## Development

| What left | Where it stood | By which line | Rebuilt from (the lead's reading, to check) |
| --- | --- | --- | --- |
| **The label of a proof-of-delivery checker** (field 12 of a specification) | Development draft 12, rule 11's note and Part three | "So, it needs to become a field in the specs publishing cMIP and module" | A field in the cMIP and Module that publish specifications; no verifier ever read it |
| **The creator's stated fee** (field 7; rule 14) | Development draft 12 | "No need" (the ledger, 12 December) | A field in the cMIP and Module that publish specifications; a fee is owed only by Terms |
| **Paying a specification: the mechanics of the shower economic model** | Never in the core | "we don’t build the mechanics, only the adressing" | The core's address: a specification's act id, its creator's signature, the creator's identity or agreement, their payee pointers. Above it, a cMIP that reads the specifications the Terms name, or a spot (task 22) whose cMIP counts the specification as its holder's own act. Two points not confirmed by the lead: that the wording of Agreements' 5.10 allows the second as it stands; that Terms can give to such a holder and never put a duty on them |
| **The one frozen machine and its profile** (rule 22; the profile never written) | Development draft 12 | "Machine as a module feels like the better fit, no?" | A Module that defines a machine; a rule published as a program names it by fingerprint |
| **The earlier specification a specification replaces** (field 8; rule 25); **the list of the act types it defines** (field 3), the second only once the closing pass has checked the header | Development draft 12 | "It does yes", to the lead's split (the ledger, 12 December) | Fields in the cMIP and Module that publish specifications |
| **Bounties; a successor's tasks; the word "xtype"; how usage earns** (rules 16, 21, 18's word, 15's second half) | Development draft 12 | The same line; "It’s not a tutorial on how to use Mor." | A Dubsar document: each is true from the blocks without being written |
| **A specification filling a spot** | Never in the core | "we don’t build the mechanics, only the adressing" | Dubsar builds on the route with no spot. On file, were it ever wanted, the Dubsar lead's sentence (Dubsar at 630d031): where a filling's proof holds no assent of its holder, the Terms count toward the holder and in the holder's name not at all, and no obligation is read on that holder |
| **A MIP as a kind of specification** (kind 8); **the MICS document as a kind** (kind 6) | Development draft 12, Part three | "MIP left long ago, as what we are cooking are not proposals"; "I think a single document is best." | Nothing to rebuild for the core; forking a chapter or the document is a Module, Dubsar's ("Dubsar will work on module that allows chapters to be forked, not only the full document.") |
| **Forking one chapter; telling a chapter from a document; composing a document from chapters; who forked what** | Never in the core | The same line | The chapter-forking Module, from the seven chapter names and a recipe that runs over any text (Dubsar's note, 4e0c9e0) |

## To add as the remaining parts are written

Money's part, Agreements' part and Development's part will each add rows; so will the closing pass. Each part's report carries a table of what it removed, which is the source for this list.
