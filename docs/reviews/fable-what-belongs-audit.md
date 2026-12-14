# What belongs in the core: an audit of Agreements, draft 26

I am Fable 5.1, a model, not a person: an audit says what the text holds, never what people need.

*Fable 5.1, the night of 28 to 29 November 2026, a fresh session that took no part in writing draft 26. Input: `docs/agreements-from-scratch/draft-26.md` and `encoding-3.md` at the head of branch `claude/draft-26-outline-vbtvu7` (commit 69f4d5c, pull request 292, not merged), read first and whole, as a stranger; then `docs/decisions.md` on main, the entries of 26 to 29 November, read whole, as the record of what Nobody, allegedly, said and why, never as rules; `spec/README.md` for which texts are LATEST (Agreements draft 24 is the LATEST spec; draft 26 is a working text in `docs/`); the MICS, version 37, for the admission test. A proposal, Fable's; it decides nothing. No text, code or vector of the repository is changed by it.*

*How each claim is marked.* **(traced)**: the text or the ledger says it, and the quotation or the number of the rule is given. **(counted)**: counted in the file by a search, and the search is named. **(inferred)**: my reading, under the test; every verdict is of this kind, even where its ground is traced.

## In plain words

Draft 26 holds a small core and a large coat. The core is what the bytes can prove and what no cMIP may break: who signed what, in whose name; what names what, and so what came after what; a fork, when two acts compete and nothing orders them; the stated where, where Terms name keepers; an anchoring, where Terms name a clock; and the protection of the one who joins through a spot. The coat is what grew around it when the text explained how people would use it: buyers and offers, legs and payouts, works and services and deals, constitutions and executives, a pin for versions that no longer exist, and a word, "in force", that he has since asked out.

Of 196 items audited (78 definitions, 37 field rows and paragraphs of §4, 67 numbered rules of §5, 14 items of §6), I read 126 as keeps, 31 as a cMIP's, 8 as the companion's and 31 as deletions (counted below, item by item). The keeps are not the half of the text they look: 47 of them are kept cut, renamed, merged or rewritten, a part of each moving out, and the single largest block, §5.11, goes whole (2,707 of §5's 14,526 words, counted by `wc -w` over the section). What is left fits on a page, and that page is written at the end: Terms, Statements, their fields, the nine sockets, and six guarantees.

The audit's one test is the MICS's (version 37, "Admission test", traced): "Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no module may be able to break." And its opening (traced): "MOR is the law where bytes can prove it, and keeps the record where they cannot." I read "shared language" as: the act types, their fields and the kinds of value each holds; the sockets, each with its one question and its default; and the words a verifier answers in, so that two verifiers written apart say the same thing. I read "guarantee" as the six draft 26 itself lists under every cMIP (§6, its first paragraph, traced): "who signed (§5.1, §5.4, §5.6, §5.7), what names what (§5.13), a fork (§5.12), the stated where (§5.8), an anchoring (§5.8), and the unknown party's protection (§5.10, 5.5.3)". Everything that is neither is a cMIP's, the companion's, or gone.

Two of his sentences guided where I hesitated (traced, the ledger, 29 November, 00:31 and 28 November, 15:35): "Nothing is ever updated was there from the start. An update in human terms exists, but not in mor terms." and "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under." Where a rule tells people how a thing is done rather than how a verifier reads bytes, I sent it out.

## 1. The verdicts, one by one

Each line: the item, its verdict in bold, one line of reason with the rule quoted short. **Keep** says which: *language* or *guarantee*; **Keep, cut** means a part stays and the rest moves, and says where. **To a cMIP** names the socket. **Companion** means it explains or tells a scenario and binds no verifier. **Delete** names the rule or text that already does the job, or the problem that no longer exists. Every verdict is inferred; every quotation is traced to draft 26 unless another source is named.

### 1.1 Definitions, §3.1: the acts and their parts (22)

1. **Act.** **Keep** (language). "a signed statement in the core's sense": the unit every rule reads; one line, pointing at the MICS.
2. **Fingerprint, act id.** **Keep** (language). "'Named by fingerprint' means referred to by that identifier and nothing else": how every act names another.
3. **Grammar rule.** **Companion.** "Always called a grammar rule; the word 'rule' alone is never used for one": a convention about the text's own words, binding no verifier.
4. **Task, socket.** **Keep** (language). "a field of an act where a cMIP plugs in and answers one question": the mechanism of "If agreements it’s always a cMIP" (his, 28 November, 13:58, traced). The example "the rule in `in_force` and the rule of a power are not one task" goes to the companion.
5. **Module.** **Delete** (another text's). "a part a cMIP uses to give its answer"; Development draft 12 defines Modules, and "no field of an act names it" (its own words): no grammar rule reads one.
6. **cMIP.** **Keep, cut** (language). "a document, named by fingerprint, that fills a socket"; the examples ("one for land, another for shares") and "Choosing a cMIP is how people choose their own rules" to the companion.
7. **Rule.** **Delete** (another text's, and a duplicate). "a cMIP, or a module of one, that computes": the rule-versus-module distinction is Development's; where the grammar uses the word (`powers`, "(sort, rule)") it means a socket, which §3.1 already defines.
8. **Terms.** **Keep** (language). "an act that states what is agreed, signed by an author of it": the first act type.
9. **Agreement.** **Keep** (language). "one Terms act, and every Statement whose `terms` names it"; "Its identifier is the fingerprint of its Terms act (the root)"; "no versions" (his, 28 November, 09:10 to 09:15, traced).
10. **Statement.** **Keep, cut** (language). "any other act made within an agreement. Its kind says what it is (task K7)": three of its four named kinds stay (assent, counter signature, resolve); the fourth, **contest**, is a K7 kind (item 21).
11. **Assent.** **Keep** (language). "a Statement by which its signer agrees to one Terms act": the act the binding guarantee is written on.
12. **Counter signature.** **Keep, cut** (language). "a Statement by which an earlier assent to one Terms act is cancelled": the kind and its one effect stay; "available only for as long as §5.4 allows" is 5.4.5's and is read there.
13. **Signature of an agreement.** **Keep** (guarantee: who signed). "an act made in an agreement's name, under a power its own Terms give (§5.1)": how an agreement signs, which no cMIP may redefine.
14. **The words (of Terms).** **Keep** (language). "the Text act ... that the Terms name, in `body`, by its act id": his ("the agreement act point to the text act", 27 November, 14:52, traced).
15. **The set of acts.** **Delete** (a problem that does not exist in this text). "one value that names a set of acts"; but §7 says "Which fields take the set form ... in this text none does" (traced). A value kind no field holds is the encoding's or Development's (a cMIP's parameter form), not Agreements' grammar.
16. **Report, call.** **Delete** (another text's). "words of MOR's shared language, whose block is the MICS's (§2); used here, not defined", followed by nine lines that define them ("In short: ..."). Agreements names them and stops; the "In short" is the report block's to say once. (Noted, traced: MICS version 37 holds no report block yet; draft 26 §2 says so.)
17. **Leg report.** **To a cMIP** (K6, with the MICS's report block). "a report that answers a call carried by Terms that hold the Control task": what a report about passing money on carries is the Control cMIP's and the block's, not the grammar's.
18. **Payment.** **Delete** (another text's). "an act of the layer that holds value (Money) ... This text gives it no fields": Money's act; the one grammar fact, that a payment names the Terms it read, is a knot and stands in 5.13.2.
19. **Settlement.** **Keep, cut** (language). "The Statement field `settlement` is where it plugs in (§5.9)": the field, one line; "Agreements names it and does not define it" says the rest.
20. **Vow.** **Delete** (a human word with no grammar meaning). "the same thing as an offer, without bytes attached. This text gives the word no more meaning than that ... no answer of a verifier turns on which of the two an agreement is" (its own words). Left to cMIPs and clients.
21. **Contest.** **To a cMIP** (K7: a Statement kind a cMIP defines). "a Statement of kind `contest` ... It reaches the signers of what it is made against": "reaches" is no fact of bytes; 5.11.8 itself says "What a contest does beyond standing on the record, who answers it and how ... are not these grammar rules'" (traced). A kind that does nothing in the grammar is a K7 kind. The **buyer's contest** goes with it.
22. **Data cMIP.** **To a cMIP** (K8), with question 4. "a path, beyond one leg, for the reports of the people bound by those Terms": the thing defined is a cMIP; whether the core must keep a socket for it in Agreements, rather than in the MICS's report block, is asked below.

### 1.2 Definitions, §3.2: parties (18)

23. **Two classes** (the paragraph). **Keep, cut** (guarantee: the unknown party's protection). His words (27 November, 18:47, traced): "It’s seems important to really make a point that these two are not the same class or IDs and are not bound by the same rules." One sentence stays: a known party is bound by what it signed, or by the scheme of signatures it signed; an unknown party is "bound by the Terms they accepted, and no later act reaches them". The eleven cross references and "Each word is defined below" go to the companion.
24. **Party.** **Keep** (language). "one named in Terms ... as a signer; as a role; as an agreement": the three forms of an entry of `parties`.
25. **Author.** **Keep** (language). "one of the parties whose words the Terms are, and who sign them ... The signer of a Terms act is its first author": his (27 November, 16:50, traced: "The person publishing the act is by default an author").
26. **Known party.** **Keep, cut** (guarantee's edge). "a signer the Terms name ... never one who takes part through a role": the set the default ending counts. "A buyer whom the Terms name as a signer is a known party: a partner" is a scenario, his (28 November, 08:38, traced: "Then Sam decided to enter a partnership with his customers"); companion.
27. **Unknown party.** **Keep** (guarantee). "a signer who takes part through a role, and so was not known when the Terms that name that role were made ... nothing that follows the Terms their proof names reaches their filling".
28. **Spot.** **Keep, cut** (language). "a role's place among the parties, before and after it is filled" stays; "It has a sort: done, received, holding, fits or future" goes to the K5 cMIP's parameters (rule 5.10.1, item 152).
29. **Fill, filling.** **Keep** (language). "a spot is filled when the cMIP its role names (task K5) says that a signer is linked to it by a proof": K5's output, which the guarantee is written on.
30. **Rights.** **To a cMIP** (K1), and the companion. "what Terms offer whoever earns a filling under them ... The grammar does not say what they are, or read them" (its own words): a human word for what K1 reads; the guarantee can be written on the filling and its Terms without it.
31. **Receiver.** **To a cMIP** (K6), or Money's; question 3. "whoever Terms name, in the field `receiver`, as receiving on the agreement's behalf": a routing word for payments; bytes can follow it, but no guarantee rests on it.
32. **Receiver for an act.** **To a cMIP** (K6), or Money's; question 3. "followed through any agreement it names until one of an agreement's own parties is reached": a computation the Control cMIP or Money's payee pointer can own.
33. **Work.** **Delete** (a human word). "A plain word for a use of the grammar, not a separate thing in it: every grammar rule reads a work as it reads any agreement" (its own words).
34. **Shares.** **Delete** (a human word; his). "The grammar gives them no form"; his words (28 November, 13:55, traced): "we”re talking shares and how they move. Nothing in the core answers this. It’s all in the cMIPs." The sentence "the grammar has no separate notion of a collective" is the companion's.
35. **Service, deal.** **Delete** (human words). "Plain words for a use of the grammar, as 'work' is" (its own words).
36. **Bound.** **Keep** (guarantee's word), with question 7. "a person is bound by an act when §5.6 says so": the one legal word the guarantee of who signed is written in; whether it should read "counts in a signer's name" is asked.
37. **Power.** **Keep, cut** (language, and guarantee). "an entry in Terms saying that a Statement of a given kind binds the parties when a given rule says yes": the K3 entry and its sort stay; "an assent that fills an unknown party's spot gives no power" is his (27 November, 18:46, traced) and stays as guarantee; "A power is for acting under the Terms as they are" is 5.6.5's and goes with it.
38. **Constitution, executive, judicial.** **Companion.** "three words for three things these grammar rules keep apart ... said once, in §5.6, and nowhere else": a frame for readers, binding no verifier.
39. **Buyer.** **Companion.** "a signer of an offer's Terms, whose identity was not known ... and whom those Terms require to pay": in the grammar this is a signer who fills a spot and signs an assent, both already defined; "Elsewhere ... the same person is called the payer" shows the word is for people.
40. **Offer.** **Companion.** "an agreement with a participant unknown at the time of signing": a name for a shape; 5.11.8 says "whether they name a party by role is shown beside it, and changes no answer" (traced).

### 1.3 Definitions, §3.3: ending, closing and forks (20)

41. **Chain.** **Delete** (duplicate of **Agreement**). "An agreement's own acts: its Terms act and the Statements made within it" is item 9 word for word; "Its two jobs are to guard the agreement's end and to give the knots that order acts" is his (28 November, 09:15, traced: "Guarding its end, and forcing the creation of knots used to order stuff") and is the companion's why.
42. **Sequence.** **To a cMIP** (K6). "agreements linked to one another, so that what one gives or owes reaches the next: a payment passing from a work to the works it stands on": how money moves between agreements is the Control cMIP's and Money's.
43. **Succession.** **Companion.** "not a term of this text" (its own words): a definition of what is not defined explains; 5.5.1 and 5.5.6 already say no act replaces another.
44. **Leg.** **To a cMIP** (K6). "one obligation carried out, between two sides": the unit of the Control cMIP's accounting, not of the grammar.
45. **Doer, receiving side.** **To a cMIP** (K6). "the two sides of a leg ... which lines of a report each side receives is the task's cMIP's" (its own words).
46. **Line.** **Keep** (language). "one signer's acts within an agreement, by `previous`": the field 5.7 reads; the second half ("by `prev`, are the layer below's") points at Envelopes and stays one line.
47. **Ending condition.** **Keep, cut** (language). "the cMIP that Terms name, by fingerprint, in the one field `condition`: the task K4"; his (28 November, 08:56, traced: "Those conditions should be renamed to ending conditions maybe"). The last sentence, on the plain word "conditions", is the companion's.
48. **Ending.** **Keep** (language). "the acts by which an agreement's ending condition is met ... or none, for a condition the bytes check without signatures, a clock among them": the K4 input, in his words ("Dissolved, by signatures or any other conditions the bytes can check, anchoring to a clock for example", 28 November, 08:56, traced).
49. **Ended.** **Keep, cut** (language). "an agreement is ended once its ending condition answers valid"; "An ended agreement is not in force" goes with "in force" (item 54).
50. **Dissolved.** **Keep** (guarantee's word), the human word flagged. "ended and no obligation toward an unknown party is open": his (28 November, 08:57, traced: "an agreement cannot be dissolved if it has open obligations towards unknown parties").
51. **Standing obligation.** **Companion.** "what an agreement owes under acts made within it before it was ended ... until it is delivered": the grammar reads one such obligation only, the unknown party's filling, through K1; the general word is for people.
52. **Closing pointer.** **Keep** (language). "It says two things, and no more: that agreement is no longer valid, and it once existed": his (28 November, 09:08, traced: "this act is not valid anymore, however, we want the users of this next act to know that it once existed. No more, no less.").
53. **Pin.** **Delete** (a problem that no longer exists). "An order shown, for the signatures that put Terms in force": his (29 November, 00:31, traced): "So the pin exists for a problem that has been killed elsewhere I think… versions?" The ledger's line, the MOR lead's, to check: "the pin goes: it ordered versions, and there are none." Counted: "pin", "pins" and "pinned" stand on 7 lines of the file (3.3, 3.6, 5.1.2, 5.4.1, 5.4.5, 5.13.3, 5.13.4).
54. **In force.** **Delete** (his). "said of an agreement, its Terms, only": the ledger (29 November, 00:31, the MOR lead's line, to check): "'In force' leaves the core's words and is human speech again." Translate everywhere into: Terms valid under K2 (named), anchored where they state a clock, and not ended. Counted: "in force" stands 42 times in the file (`grep -o -i 'in force'`).
55. **Fork.** **Keep** (guarantee). "two acts competing to change the same state, with no order shown between them ... Neither takes effect, and the earlier state stays, until the fork is resolved": his (27 November, 07:08, traced: "A fork is a fork").
56. **Rival.** **Delete** (duplicate). "each of two or more acts that compete ... the tips of a fork": **tip** is defined in the line above it.
57. **Apply, no longer applies.** **To a cMIP** (K1), and the companion. "plain words, and not an answer of a verifier" (its own words): what a filling's Terms give, and for how long, is the body cMIP's answer.
58. **Resolution, resolve.** **Keep** (language). "a Statement of kind resolve, which names every tip and says which one continues".
59. **Set aside.** **Keep** (guarantee: the fork's reading). "a tip is set aside when a resolve continues another tip. It never counted".
60. **Built on a tip.** **Keep** (guarantee: the fork's reach, defined by fields). "it names it, in `terms`, `under`, `answers` or `relies_on`, or was made within or under Terms of that branch".

### 1.4 Definitions, §3.4: order and time (6)

61. **Name (cite).** **Keep** (language). "an act names another act when it carries its fingerprint in one of its fields".
62. **Knot.** **Keep** (guarantee: what names what). "any fingerprint of an act, carried in a field of any act the verifier holds, is a knot, whatever layer either act belongs to": his (27 November, 07:49, traced: "Knots a cross acts by nature, and possibly cross layer").
63. **Shown after.** **Keep** (guarantee). "act B is shown after act A when the verifier holds acts, each naming the one before by fingerprint, that lead from B back to A. It proves that B came after A, and nothing more": the one reading he asked for.
64. **Keeper.** **Keep, cut** (guarantee: the stated where). "a relay that Terms name ... as the stated where of the agreement's acts": his (28 November, 08:36, traced: "it states a “where” in a way that can be leveraged to check that the “where” is not cheating"). "A keeper that keeps an ordered, signed record ... is a keeper service" is his too (08:34, traced: "It’s a service people can run to serve agreements, not a must") and is the companion's.
65. **Clock.** **Keep** (language). "what an agreement's Terms name as saying what time it was for that agreement".
66. **Anchoring.** **Keep** (guarantee). "An act that names a clock is anchored to it, and Terms that state a clock wait for their anchoring": his (28 November, 10:19 and 10:20, traced).

### 1.5 Definitions, §3.5: what relays do (3)

67. **Lodge.** **Delete** (another text's). "These three verbs are MOR's, for every layer" (its own words): his decision (27 November, 07:36, traced: "An uploader lodges, the relay relays, and the client fetches") is for the MICS or Envelopes to write once; Agreements uses the verbs and does not define them.
68. **Relay.** **Delete** (another text's), as 67. The one Agreements sentence in it, "A keeper is a relay the Terms name as the stated where", is item 64.
69. **Fetch.** **Delete** (another text's), as 67.

### 1.6 Definitions, §3.6: the verifier and its answers (9)

70. **Client.** **Delete** (another text's). "A client is not a verifier, and what a client shows a person is not an act": the MICS's "Client conformance" (version 37, traced); 5.12.9 names the one duty and needs no definition.
71. **Verifier.** **Keep** (language). "whoever applies these grammar rules to a set of acts. A verifier answers questions; it does not decide disputes".
72. **Answers.** **Keep, cut** (language). The words a verifier answers in, so that two verifiers agree: **shown**, **not shown**, **unchecked**, **invalid**, **valid**, **not valid**, **fork**, and the qualifiers **as shown** (his, 28 November, 09:59, traced: "As far as I can see is the honest answer"), **per anchoring**, **per clock**, **disputed**. **In force** goes out of the list (item 54). The paragraph "Not an Agreements act" stays (it is the border with the encoding); "A task's output" stays, rewritten to his 29 November, 00:02 ("valid" for every check, naming the cMIP).
73. **Shown.** **Keep** (language). "the acts held establish it under these grammar rules".
74. **Not shown.** **Keep, cut** (language). "the acts held do not establish it. Always given with its reason": the list of reasons shortens as the rules that give them move.
75. **Unchecked.** **Keep** (guarantee). "A missing act never becomes a yes, and never a no": his (27 November, 07:45, traced: "Missing act is always “I don’t know”").
76. **Invalid.** **Keep** (language). "an act cannot count as what it claims to be, and the act itself shows it: no act the verifier does not hold could make it count".
77. **Valid, not valid.** **Keep, rewritten**, with question 2. Draft 26: "In this text the word is said of an ending (§5.5)" (traced). The ledger is later (29 November, 00:02, the MOR lead's line, to check): "'valid' is the one word for every check the core makes in Agreements, each answer naming the cMIP it was checked under ... Terms in force (K2), an act under a power (K3), a filling (K5), an ending (K4), and the rest." The definition is stale against it.
78. **Disputed.** **Keep** (guarantee: what others relied on stands). "the qualifier of an answer that rests on what someone relied on in the branch of a tip set aside": his (27 November, 07:08, the ledger's line: "strangers who relied on one side keep it, disputed", traced).

**§3, counted:** 78 definitions: 45 keep (14 of them cut or rewritten), 10 to a cMIP, 6 to the companion, 17 delete.

### 1.7 The data each act carries, §4 (37: the two openings, 17 Terms fields, 12 Statement fields, 4 paragraphs, §4.4)

79. **§4, its opening.** **Keep** (language). "An act that lacks a field marked required, or carries a field these tables do not give, is not an Agreements act": the border between the encoding and the grammar.
80. **§4.1, the kinds of value.** **Keep, cut** (language). "Each field holds one kind of value ... a fingerprint; a list of fingerprints; an identifier ...; a socket ...; or one of the words the row names": the kinds stay; "the set of acts" leaves the list (item 81); the three exceptions stay, since they decide invalid against rejected.
81. **§4.1, the set of acts.** **Delete** (no field holds it). "whether a field of §4.2 or §4.3 takes it is open (§7)", and §7: "in this text none does" (traced). A parameter form for cMIPs is the encoding's or Development's.
82. **`parties`.** **Keep** (language). "each party: a signer; or a role (its sort, its `what`, and its spot socket ...); or an agreement (its root)": the sort and `what` move into the socket's parameters with 5.10.1 (item 152); the row stays.
83. **`authors`.** **Keep** (language). "one or more of the parties, each by its position among the parties".
84. **`body`.** **Keep** (language). "the act id of the Text act that carries the words (§5.2), and the socket for the cMIP that says how to read them": K1.
85. **`relies_on`.** **Keep** (language, and guarantee: what names what). "fingerprints of every other piece the Terms use, and of every act they relied on": his (26 November, 18:37, traced: "rely is the solution to all acts someone has to rely on").
86. **`closing_pointer`.** **Keep** (language). "the root of each earlier agreement these Terms say is no longer valid, and that it once existed": his.
87. **`in_force`.** **Keep, renamed** (language), with question 6. "a socket (task K2): the cMIP saying which assents put the Terms in force": the socket stays; its name carries the word he has asked out of the core (item 54).
88. **`powers`.** **Keep** (language). "list of (sort, rule) ... The rule of each entry is a socket of its own (task K3)".
89. **`keeper`.** **Keep** (language, and guarantee: the stated where). "one keeper or several, each by its identifier as a relay ... Beside them, a socket (task K9)": his (27 November, 23:52 to 28 November, 00:00, traced: "It’s own socket makes sense").
90. **`clock`.** **Keep** (language). "what says what time it was for this agreement, by the identifier its layer gives it".
91. **`receiver`.** **To a cMIP** (K6), or Money's; question 3. "one of the parties ... or an agreement, by its root": a field only §5.1's receiver rules read, and those rules route payments; if Money reads it, it is Money's field.
92. **`envelope`.** **Keep** (language: a field another layer reads), with question 8. "fingerprint of the envelope of the baked work these Terms are for", read by "the baker's rules, in Envelopes": the grammar reads it only as a knot.
93. **`envelope_at`.** **Keep** (language), as 92. "fingerprint of the act of that envelope's chain these Terms relied on".
94. **`condition`.** **Keep** (language). "a socket (task K4) ... the ending condition ... Empty means the default of §5.5, which asks for the signature of every known party": his.
95. **`control`.** **To a cMIP** (K6), the socket in question 3. "a socket (task K6): the cMIP by which what these Terms receive is passed on": whether Agreements keeps a socket for passing money on, or Money does, is asked.
96. **`calls`.** **Delete** (another text's). "calls for reports, as the MICS's report block gives them (§2)": the block's field, if it is anyone's; "These grammar rules read only a call attached to the Control task" goes with §5.11.
97. **`data`.** **To a cMIP** (K8), the socket in question 4. "a socket (task K8): a data cMIP ... a path beyond one leg for the reports": a report's path is the report block's subject.
98. **`previous`** (Terms). **Keep** (language). "the signer's previous act in this agreement, or none".
99. **`agreement`** (Statement). **Delete** (duplicate of `terms`). Its own row: "An agreement has one Terms act, so this field and `terms` name the same act" (traced); encoding 3 lists it as open item 16 for the same reason (traced).
100. **`terms`.** **Keep** (language). "fingerprint of the Terms act it is made within".
101. **`kind`.** **Keep, cut** (language). "`assent`, `counter_signature`, `contest`, `resolve` ..., or a socket (task K7)": `contest` leaves the fixed list and becomes a K7 kind (item 21).
102. **`content`.** **Keep** (language). "what is stated, by fingerprint or inline as the kind says".
103. **`for`.** **Keep** (language, and guarantee: in whose name). "the person, or the agreement (by its root), in whose name the act is made".
104. **`under`.** **Keep** (language). "fingerprint of the Terms that give the power to act for that person or agreement".
105. **`previous`** (Statement). **Keep** (language), as 98.
106. **`answers`.** **Delete** (duplicate as a knot), with question 9. "fingerprints of acts this one replies to": the grammar reads it only as a naming (5.12.3, 5.13.1), which `relies_on` already is; what a reply means is a cMIP's.
107. **`relies_on`** (Statement). **Keep** (language, and guarantee), as 85.
108. **`settlement`.** **Keep** (language: a field another layer fills). "fingerprint of a settlement this act is tied to".
109. **`resolves`.** **Keep** (language). "fingerprints of every tip of a fork".
110. **`continues`.** **Keep** (language). "one of the fingerprints in `resolves`: the tip that continues".
111. **"An assent's `content` is empty ..."** **Keep, cut** (language). The three empty contents stay; "A contest's `terms` field names the Terms of the offer or vow" goes with the contest.
112. **"An author's first act."** **Keep** (language). "The act that publishes Terms is its signer's assent to them": his (27 November, 20:50, traced: "I don’t see the need to have her sign twice").
113. **"What a resolve carries."** **Keep, merged** (language). "A Statement of kind `resolve` carries `agreement`, `terms`, `kind`, `previous`, `resolves` and `continues`, and MAY carry `for` and `under` ...": a presence rule that belongs in the table's rows, not a paragraph.
114. **The report and payment paragraph.** **Delete** (other texts'). "A report (§3.1) is one act type, defined once, in the MICS's report block ... A payment (§5.11) is an act of the layer that holds value": two sentences that say other layers own these; §2 already says so.
115. **§4.4, one fault, one grammar rule.** **Keep, cut** (language: verifier determinism). "a verifier that finds several faults in one act names the first, in this order": the order stays, shorter by the cases that move (case 7, Envelopes'; the words-only part of case 8).

**§4, counted:** 37 items: 29 keep (6 of them cut, renamed or merged), 3 to a cMIP, 0 to the companion, 5 delete.

### 1.8 Rules, §5.1: an agreement as a party (5)

116. **5.1.1.** **Keep** (language). "Terms MAY name a party as an agreement, by its root fingerprint."
117. **5.1.2.** **Keep, cut** (guarantee: who signed). The core of it: "An act is signed by an agreement x when its `for` names x, by its root; its `under` names x's Terms ... which give a power for acts of that kind; and that power's rule ... says yes"; with none, "x signs by every one of its signers"; "Which acts are one signing"; "One level". It is 583 words (counted by `wc -w` on its line); the pin's sentence goes (item 53), and the retellings ("Whoever signs such an act ... signs on behalf of x's parties") are the companion's.
118. **5.1.3.** **To a cMIP** (K6), or Money's; question 3. "Terms MAY name a `receiver`": goes with the field (item 91).
119. **5.1.4.** **To a cMIP** (K6), or Money's; question 3. "Whatever a payer, an act or a rule of one agreement gives or owes to an agreement, it gives or owes to that agreement's receiver for the act ... and so on, until one of an agreement's own parties is reached": who is paid is routing, not a guarantee; the loop and depth cases ("an agreement is met a second time", "How far a verifier follows", §7) show a cMIP's shape.
120. **5.1.5.** **Delete** (says nothing a verifier applies). "A rule (§6), in any socket, MAY take as an input a receiver for an act": cMIPs take the inputs their text names; Development says so.

### 1.9 Rules, §5.2: the words, and what the Terms use (3)

121. **5.2.1.** **Keep** (language). "The `body`, every piece in `relies_on`, and every cMIP named anywhere in a Terms act MUST be named by fingerprint."
122. **5.2.2.** **Keep** (language). "The words of Terms MUST be a Text act ... and the Terms MUST name it in `body` by its act id": his; the key-change sentence stays (Identity, rule 34, traced).
123. **5.2.3.** **Keep, cut** (language). "Anything a Terms act refers to in another way is not part of those Terms": the list of "what is left unread" shortens by the call (goes with §5.11) and the `what` on a role of sort future (goes with 5.10.4).

### 1.10 Rules, §5.3: authors (2)

124. **5.3.1.** **Keep** (language). "`authors` MUST name one or more of the parties ... The signer of a Terms act is its first author, whether or not `authors` names them": his (27 November, 16:50).
125. **5.3.2.** **To a cMIP** (the Judge module, under K3 or K7). "The authors are the parties who bear the failure of the words to mean one thing. A cMIP that reads a judge's decision ... MUST accept `authors` as an input": a MUST on cMIPs about a judge, a module Agreements does not read; the first sentence is the companion's.

### 1.11 Rules, §5.4: coming into force, and what an assent binds (5)

126. **5.4.1.** **Keep, cut** (language, with a guarantee inside). Stays: "Terms come into force when the assents their `in_force` rule requires are present (task K2). Where they carry no `in_force` ... an assent to them in the name of every party they name as a signer, the Terms act itself being its signer's"; "Where the Terms state a clock, they are in force only once anchored (5.8.5)"; "each act the pin counts counts only where it is at the stated where (5.8.2)", rewritten without the pin. Goes: "**The pin.** They are in force once the order of the signatures ... is shown, by knots" and everything that hangs on it (item 53). "In force" is translated to valid under K2 (item 54).
127. **5.4.2.** **Delete** (a problem the default does not have), with question 10. "Terms that name a party by role MUST carry `in_force`": the default of 5.4.1 counts "every party they name as a signer", and a role is not a signer, so Terms with a role and no `in_force` come into force by their signers' assents as any Terms do. If the rule guards something else, the text does not say what.
128. **5.4.3.** **Keep, cut** (guarantee: who signed, and the unknown party's protection). "An assent binds its signer only while the Terms it names are in force, with one exception: an assent by which its signer earned an unknown party's filling ... binds that signer, and binds the known parties to them, as the Terms it names say ... whether or not the agreement has since ended": his (27 November, 07:55). The verifier's answer list is the companion's.
129. **5.4.4.** **Keep, merged** into 126 (language). "A party named as an agreement is not counted by the default of 5.4.1": one clause of the default.
130. **5.4.5.** **Keep, cut** (language, and guarantee: a fork). Stays, in a few lines: a counter signature "cancels that assent, and no one else's"; it cancels only an assent shown before the Terms' completion, "one shown after them comes after the completion, cancels nothing"; where nothing orders it against the completing assents, "the counter signature and the acts that would put the Terms in force are a fork", and a verifier "MUST NOT choose between them". The rest of its 755 words (counted) explains: "A signer may assent, cancel, and assent again", the agent's cases, "Which is first is read by knots only", the one-level case for an agreement as party, "Its answer". Companion.

### 1.12 Rules, §5.5: the ending condition, and the closing pointer (6)

131. **5.5.1.** **Keep** (guarantee: no act changes an act). "Terms are never replaced ... A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another": his ("Nothing is ever updated, it’s new acts.", 28 November, 08:53, traced).
132. **5.5.2.** **Keep, cut** (language: the K4 socket and its default). Stays: the socket and its one output, "valid or not valid"; (a) what it is given; (c) and (d) the two answers, named; (e) the default, "every known party has signed an act that ends it ... never a party named by role"; (g) unchecked without the cMIP. Goes to the companion: (b) "It runs from the bytes", (f) "By a clock" (an instance of (a)), (h) "Output, and nothing more ... no value 'locked'" (an argument against an old draft).
133. **5.5.3.** **Keep, cut** (guarantee: the unknown party's protection; the answers' honesty). Stays: "nothing made within it after its ending counts under it"; "An ended agreement is dissolved only once no obligation toward an unknown party is open under it" (his, 28 November, 08:57); "Answers of absence ... as shown ... never as a proof that nothing came after" (his, 09:59). Goes to the companion: "It MAY take a new commitment with the signatures of those the commitment is with" (his, 15:28: "cMIP business", traced) and "Once ended, with a filling open", which repeats 5.10.5 and 5.1.4.
134. **5.5.4.** **Keep, cut** (language). "A closing pointer closes the agreement it names only where its signatures meet that agreement's ending condition (5.5.2)"; "It closes wherever the Terms that carry it are kept" (his, 28 November, 10:01, traced). The two sentences on what a pointer is not ("no continuation ... no reliance") and "Where a pointer closes nothing ..." are the companion's.
135. **5.5.5.** **Keep** (guarantee: a fork). "Two acts that each end the same agreement ..., neither shown after the other, are a fork."
136. **5.5.6.** **Keep, cut**, with question 5 (guarantee: who signed, as he put it). "An agreement that is a known party of another agreement is ended only where each known party of every agreement it is a known party of signs an act within the agreement that ends, unknown parties excluded": his (28 November, 15:31, traced: "That agreement cannot come to an end unless all parties agree"). "No succession" is the companion's: 5.5.1 already says no act replaces another.

### 1.13 Rules, §5.6: who is bound (6)

137. **5.6.1.** **Keep, cut** (guarantee: who signed; in whose name). (a) "they signed it in their own name"; (b) "the act's `for` names them ...; its `under` names Terms by which they are bound ...; their own signature is on those Terms ...; those Terms give a power for acts of this kind; and that power's rule ... says yes", with the unknown party's clause ("an assent that fills an unknown party's spot gives no power"); (c) "the act ends an agreement by which they are bound as a known party". The filling-holder's own grant ("a Statement in their own name, of a kind a K7 cMIP gives") stays as the one way a filling gives a power. Clause (b) alone is 205 words (counted); it is cut to its tests.
138. **5.6.2.** **To a cMIP** (K3). "An assent so made to Terms that carry a closing pointer signs that pointer for the party ... unless the power's rule says otherwise (K3)" (its own words): what a power to assent reaches is the power's rule's.
139. **5.6.3.** **Keep** (guarantee: in whose name). "An act with no `for` and no `under` is made in its signer's own name only. It MUST NOT later be counted as made for anyone else"; "it binds the grantor ... and never its signer, the agent": his (27 November, 16:53, traced: "Ana took the risk, she bears the responsability").
140. **5.6.4.** **Keep, cut** (an application of shown after). "they are bound by the act if it was made before that ending, and not bound if it was made after. A verifier MUST answer from knots": one sentence; the clock case is 5.8.5's.
141. **5.6.5.** **Companion.** "Constitution, executive and judicial. Three things are kept apart, and this rule is the one place that says so": a frame; every MUST in it ((d): "A verifier MUST NOT read an act made under a power as naming or replacing a judge") follows from 5.5.1 (no act changes Terms) and from a judge being named in Terms, by fingerprint (5.2.1).
142. **5.6.6.** **Companion.** "Nothing an agent made is set aside": every act is a new act (5.5.1), a counter signature is 5.4.5's, an ending 5.5's, a fork 5.12's; the rule lists them and adds no test. The one word it coins, **grantor**, is the `for` field's value and needs no name.

### 1.14 Rules, §5.7: a signer's own line (2)

143. **5.7.1.** **Keep** (language, and guarantee: who signed). "Every act within an agreement MUST name in `previous` its signer's previous act within the same agreement, or none if it is the signer's first ... An act whose `previous` names ... anything that is not an act of the same signer within the same agreement ... is invalid."
144. **5.7.2.** **Keep** (guarantee: a fork). "Two acts by one signer within one agreement that name the same `previous` ... are a fork ... It MUST NOT choose between the tips."

### 1.15 Rules, §5.8: the keeper, and the clock (6)

145. **5.8.1.** **Keep, cut** (guarantee: the stated where). "A keeper so named is the stated where of the agreement's acts"; "The core asks of a keeper what it asks of any relay"; "A keeper gives no order and vouches for nothing": his (28 November, 08:34 and 10:01, traced). The reason ("the way the drafters of the agreement agree on where its acts are") is the companion's.
146. **5.8.2.** **Keep** (guarantee: the stated where). "Where the Terms name keepers, an act counts for the agreement where it is at the where they state ... An act that is not there is no act of the agreement: it counts for no answer, and makes no fork": his ("act exists @", 27 November, 21:42, traced).
147. **5.8.3.** **Keep, cut** (language: the K9 socket and its default). "at how many of them an act must be is said by the cMIP the same Terms name beside them (task K9) ... Where that socket is empty, an act must be at every keeper named": his (28 November, 00:00, traced: "Do we force cross verification, or simply redundancy ... Agreed, and there is a socket to lift it"). "A keeper that cannot be reached" stays as the unchecked case, one line. "A keeper service" is the companion's (item 64).
148. **5.8.4.** **Delete** (duplicate of §5.13 and 5.12.1). "Order between an agreement's acts is what their knots show (§5.13). A keeper gives no order ... Where knots show no order between two acts that compete to change the same state, they are a fork (§5.12)": three pointers, no rule.
149. **5.8.5.** **Keep** (guarantee: an anchoring). "An act that names a clock is anchored to it"; "Terms that state a clock are provisional until their anchoring to it is shown"; "A keeper or an anchoring of the reader's own choosing ... gives an answer only as that reader's": his (28 November, 10:19 and 10:20, and 26 November, 18:30, traced).
150. **5.8.6.** **Keep, cut** (guarantee: an anchoring), with question 11. "A condition in time that names no clock the Terms state ... is refused, not answered: where the bytes show it, the Terms are invalid": his (26 November, 18:30, traced: "Yes, condition is missing, it should be refused"). "Where only the words show it ... a verifier gives no answer" is client conformance, the companion's; how a cMIP "declares what it needs" is Development's (§7 says so).

### 1.16 Rules, §5.9: the settlement (1)

151. **5.9.1.** **Keep, cut** (language: a field another layer fills). "A Statement MAY name a `settlement` it is tied to ... This field is where that layer's proof plugs into Agreements": one sentence; "What is done with it ... is a rule's" is the companion's.

### 1.17 Rules, §5.10: spots, and the unknown party (8)

152. **5.10.1.** **Keep, cut** (language). Stays: a role in `parties` names "its spot socket (task K5): the cMIP that says who fills it, by fingerprint, with its parameters". Goes to the K5 cMIP's parameters: "its sort ..., one of: done ..., received ..., holding ..., fits ..., or future" and "its `what`: the X, Y, Z or W": five sorts of human situation ("whoever proves they have done X") are a taxonomy the socket's cMIP can carry; the grammar reads none of them (its own words: "The role (its sort and its `what`) is that task's input, and not a task of its own").
153. **5.10.2.** **Keep, cut** (language). "A spot is filled, by a signer, when its K5 cMIP, applied to the acts held, names that signer on the strength of a proof"; "A filling is read from the Terms its proof names ... and nothing a later agreement made" (the guarantee's root). The verifier's reporting detail is the MICS's (its own words: "each act reported by who signed it (the MICS, §2)").
154. **5.10.3.** **Keep** (guarantee: who signed). "They are bound only by their own assent (§5.6). Filling a spot does not bind any other party."
155. **5.10.4.** **To a cMIP** (K5), with the sorts (item 152). "A role of sort future names no `what`: its K5 cMIP defines who the participant is as well as how they are confirmed": a parameter the cMIP's text defines; "whether it was is the authors' word" says no verifier checks it.
156. **5.10.5.** **To a cMIP** (K5), and a duplicate. "Whether a spot still takes new identities is said by its K5 cMIP" (its own words): K5's row says so; "once the agreement is ended, its spots take no new identities" is 5.5.3's ("nothing made within it after its ending counts under it").
157. **5.10.6.** **Keep** (guarantee: the unknown party's protection). "No ending of the agreement, no new agreement, and no closing pointer reaches a filling in any way, and no power the Terms carry is used for its holder but one they gave in an act of their own": his (27 November, 07:55, traced: "There is no valid update for her anymore. Only a valid agreement, this is because she is the unknown party the network protects").
158. **5.10.7.** **Keep, cut** (guarantee). "An unknown party's filling has exactly the rights offered by the Terms it was earned under"; "An assent that fills an unknown party's spot gives no power": his. "Rights" is translated into "what those Terms give, as K1 reads it" (item 30); the verifier's naming duty ("MUST name, with each filling, the Terms it was earned under") stays as the answer's form.
159. **5.10.8.** **To a cMIP** (K1), and a duplicate. "The cMIP that reads those words (task K1) ... answers whether what the filling gave still applies" (its own words): K1's row says so; "The agreement's ending does not end what an unknown party's filling gave" is 5.10.6's; "measured on the clock those Terms name, from the anchoring of the purchase" is his (27 November, 07:53) and is the parameter the K1 cMIP reads, not a grammar rule.

### 1.18 Rules, §5.11: legs of a sequence (9)

The whole section goes: 2,707 words (counted), nine rules, none of them a guarantee and none a field's definition. It tells how money and reports move between the people of a sale; the core's part of it is the Control socket (if it stays, question 3), the `settlement` field, the knot a payment makes by naming Terms (5.13.2), and the report block, which is the MICS's.

160. **5.11.1.** **To a cMIP** (K6). "What one agreement gives or owes reaches another through a party named as an agreement or a receiver that is an agreement; a payment to an agreement ... is a leg": the Control cMIP's accounting.
161. **5.11.2.** **To a cMIP** (K6), and the report block. "Terms hold the Control task (K6) where their field `control` names a cMIP; or, with that socket empty, where they name as `receiver` one of their own parties and give a part to any other party": the second case reads shares from the body's words through K1 to decide whether a socket is "held", which is a cMIP deciding a cMIP; 460 words (counted).
162. **5.11.3.** **To the MICS's report block**, with K6. "A leg report is a report that answers such a call ... Beyond that, it carries what K6's row says": the block's and the cMIP's.
163. **5.11.4.** **To a cMIP** (K8), and the companion. "Asked which agreements of a sequence carry a call for reports, a verifier answers from their Terms alone": a question the core is asked about fields a cMIP owns; "Before paying" is a client's moment.
164. **5.11.5.** **To the MICS's report block**, and K8. "A report is data. A path by which a report ... reaches anyone who is not a side of its leg is a path the people whose data it carries agreed to, with their signature": the one guarantee in it ("no call, no field and no answer of this text carries a report beyond its leg") is the block's to state once, for every layer.
165. **5.11.6.** **To a cMIP** (K8). "A verifier MUST NOT read the people of a leg as having agreed to be read from beyond their leg unless Terms they signed say so": a reading of consent to data, decided by the data cMIP; "a member who was outvoted" (the one use of "member", counted) is a cMIP's scenario.
166. **5.11.7.** **To a cMIP** (K6), with Money and the companion. "Paying an agreement is a leg ... The buyer also signs the payment ... After the confirmation comes access to what was bought ... By default the buyer is shown nothing further": 421 words (counted) of a sale told as a story; the one grammar fact, that every payment carries a call by default, is Money's or the block's to say.
167. **5.11.8.** **To a cMIP** (K7: the contest kind). "A contest is an act of these grammar rules: a Statement of kind `contest`. It is made against an offer or a vow ... Whom it reaches follows from what it is made against": 450 words (counted); the grammar does nothing with it (its own words, item 21). A cMIP that defines the kind says whom it reaches and what follows.
168. **5.11.9.** **To a cMIP** (K7), with Envelopes. "The holder of the baker's rights in an envelope ... MAY make a contest against Terms that name another envelope of the same work": a scenario of one trade; who holds the baker's rights is Envelopes' (its own words).

### 1.19 Rules, §5.12: forks (9)

169. **5.12.1.** **Keep, cut** (guarantee: a fork). "Where two acts compete to change the same state, with no order shown between them, these grammar rules know one thing: the fork ... A verifier answers fork, and MUST NOT choose between its sides": his. "there may be a race between its sides, or it may be resolved among all involved" is his too (27 November, 07:08) and is the companion's.
170. **5.12.2.** **Keep** (guarantee). "These grammar rules see three: a fork of one signer's line, by `previous` (5.7.2); two acts that each end the same agreement (5.5.5); and Terms coming into force against a counter signature (5.4.5)".
171. **5.12.3.** **Keep** (guarantee). "While a fork stands, neither tip counts, and nothing built on either tip counts ... A verifier MUST show both tips ... and MUST NOT choose between the tips."
172. **5.12.4.** **Keep, cut** (language). "A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves` ... and one of them in `continues`"; who may sign it (the forked signer, or a power to resolve); "After a line's fork is resolved". Its 476 words (counted) carry the cases of a resolve that fails ("there is no fork", "does not name every tip"); the answers stay, the retellings go to the companion.
173. **5.12.5.** **Keep** (language: a K3 sort). "Terms MAY give, in advance, a power (§5.6) to sign the resolve of a fork: an entry in `powers` of sort `resolves`": his (26 November, 17:46, traced: "we forced the deadlock and push them to resolve it"). "A power to resolve is part of the judicial" goes with 5.6.5.
174. **5.12.6.** **Keep, cut** (guarantee: what others relied on stands). "An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch, stands ... A verifier MUST show that act, and every answer resting on it, as disputed": his. The three worked cases (a payment, a filling, an assent) are the companion's.
175. **5.12.7.** **Delete** (duplicate). "A fork that no resolve has resolved stands: in one signer's line, as 5.7.2 says; of two endings, as 5.5.5 says; of a counter signature, as 5.4.5 says": three pointers.
176. **5.12.8.** **Keep** (guarantee). "Two resolves of the same fork ... that continue different tips are themselves a fork."
177. **5.12.9.** **Keep** (client conformance, marked as such). "A client that holds both tips of a fork MUST NOT show either tip ... as a resolved act ... This is a duty of clients and not a grammar rule a verifier applies": the MICS asks that such rules be written and marked (version 37, "Client conformance", traced); it stays where the fork is.

### 1.20 Rules, §5.13: knots (5)

178. **5.13.1.** **Keep** (guarantee: what names what). "An act is read against the acts it names, in any field that holds a fingerprint ... A verifier reads knots in fields, never in an act's content": his (27 November, 07:49).
179. **5.13.2.** **Keep** (language). "A naming in `relies_on` says that what it names still stands, and is relied on; a naming in `closing_pointer` says the opposite": his (28 November, 09:08); "A payment to a work names the Terms of the work agreement it read" stays as the one knot Money makes into an agreement.
180. **5.13.3.** **Keep** (guarantee). "Act B is shown after act A when the verifier holds acts, each naming the one before by fingerprint, that lead from B back to A ... A missing act ... the answer is unchecked: never a yes, and never a no. No grammar rule goes around it": his (26 November, 18:57). The list of the rules that use it shortens by the pin.
181. **5.13.4.** **Keep, cut** (guarantee). "An act that names another, directly or through acts that name it, came after it ... Between two acts of which neither so names the other, no order is shown"; "before or after ... the agreement ended" stays; "before or after Terms came into force ... and be pinned" goes with the pin.
182. **5.13.5.** **Delete** (duplicate of 5.8.5). "Whether anything is later than an act, and what time it was, are never shown by naming ... A verifier MUST NOT give, per a reader's own anchoring, an answer that the clock the agreement names gives": 5.8.5 says each sentence; the one addition ("holds two that contradict each other, every answer that rests on it is unchecked") moves into 5.8.5.

**§5, counted:** 67 rules: 44 keep (23 of them cut, merged or rewritten), 16 to a cMIP (one of them to the MICS's report block), 2 to the companion, 5 delete.

### 1.21 Tasks handed to cMIPs, §6 (14: the opening, nine rows, the payment paragraph, the modules table, two closing paragraphs)

183. **§6, its opening.** **Keep** (language, and the list of guarantees). "Beneath every cMIP, these grammar rules keep what no cMIP may break: who signed ..., what names what ..., a fork ..., the stated where ..., an anchoring ..., and the unknown party's protection": the sentence this audit's test is read from (traced; the ledger has it as the MOR lead's reading, 28 November, 13:58, to check).
184. **K1, Body.** **Keep, cut** (language). "What do these words say?": the socket, its input (the Text act) and its output for the grammar (whether what a filling gave still applies). "the part each party is given (5.11.2)" goes with §5.11; "It gives nothing for the baker's rights" is the companion's.
185. **K2, In force.** **Keep, renamed** (language), question 6. "Are the assents that put these Terms in force present?": the socket; its name carries "in force".
186. **K3, Power.** **Keep, cut** (language). "Does this act, of the kind this power's sort names, bind the parties: was it made by those who may?"; "receivers for acts and what leg reports state (5.1.5)" leaves "Accepts" with §5.11; "whether an assent made under it reaches Terms that carry a closing pointer (5.6.2)" is one example of the cMIP's own answer.
187. **K4, Ending condition.** **Keep** (language). "Is the agreement ended by these acts?": valid or not valid; "the default, every known party".
188. **K5, Spot.** **Keep, cut** (language). "Who fills this spot, by which proof, and on whose word; and does it still take new identities?": the socket; the "Trust" cell ("for done, a witness or the counterparty; for received, the previous holder ...") goes with the sorts to the cMIP's parameters (item 152).
189. **K6, Control.** **To a cMIP**, the socket in question 3. "Has what these Terms receive been passed on as they say?": the row is 289 words (counted), most of them the leg report's lines ("what was received ... what was passed on ... the doer's own part ... what was kept (a fee) ... what is still owed"), which are the report block's and the cMIP's; "hand (the Money layer)" as its trust says whose it is.
190. **K7, Kind.** **Keep** (language). "What does a Statement of this kind state, and which cMIPs read it?": the socket every Statement kind beyond assent, counter signature and resolve plugs into, the contest among them.
191. **K8, Data.** **To a cMIP**, the socket in question 4. "May this reader read this report, or what it states, beyond its own leg?": a question about reports, the block's subject.
192. **K9, Keepers.** **Keep** (language). "Is this act at enough of the keepers named?": his socket; "a count or a set, never an order".
193. **The payment paragraph.** **Delete** (another text's). "A payment holds the task of paying, the Control task (K6) ... Which field of a payment holds it, and what fills it, is the layer that holds value's to say (Money, §2)": Money's.
194. **§6.1, modules, the table.** **Delete** (another text's). "A module is a way of answering, not a task: no field of an act names it" (its own words): seven rows (Rule, Identity, Assurance, Witness, Tally, Delivery, Judge) describe what cMIPs may lean on, which is Development's to list and the cMIP's text to name; "Each says whom an answer makes you trust, and a verifier reports that" is the MICS's rule on saying who said it.
195. **"The keeper and the clock ... are named by Terms by an identifier, not as cMIPs."** **Delete** (duplicate of §3.4 and §5.8).
196. **"Standing."** **Delete** (not a rule). "A reader chooses the cMIP; no act names it, so it is no task of an act" (its own words): a thing that is no socket and no guarantee, in a section about sockets; a client's and a cMIP's.

**§6, counted:** 14 items: 8 keep (4 of them cut or renamed), 2 to a cMIP, 0 to the companion, 4 delete.

### 1.22 Outside the task's scope, noted

§0 (the introduction), §1 (the purpose), §2 (the dependencies) and §7 (open parameters) were not asked for. Two notes. §0's first line, "Agreements is not to be used bare", is his and he asked for it bigger (28 November, 14:06, traced); the rest of §0 and all of §1 explain, and would read as the companion's by the same test. §7 lists two open values that this audit removes the need for: the set of acts (items 15 and 81) and the closing pointer's field name, which is a byte choice, not a grammar one.

## 2. The human words the core uses as terms

Counted with `grep -o -i -w` over `draft-26.md`, whole words, both cases; the count is of uses, not of definitions. Verdict: **term** (the core needs the word), **translate** (into act, signer, knot, ending, valid, filling), or **leave** (to cMIPs and clients, and the companion). All verdicts inferred; his words cited where they bear.

| Word | Uses | Verdict | Into what, or why |
|---|---|---|---|
| power | 100 | term | the K3 entry's name; "a power" is a socket with a sort. Could read "a K3 entry", but the word names a field value the grammar reads |
| report | 64 | leave | the MICS's word; Agreements names it once |
| leg | 64 | leave | K6's and the report block's; no grammar rule needs it once §5.11 goes |
| filling | 58 | term | K5's output; the guarantee is written on it |
| call | 45 | leave | the report block's |
| payment | 44 | leave | Money's act; one knot sentence stays (5.13.2) |
| spot, role | 43, 43 | term, one of them | two words for one thing ("a role's place among the parties" is a spot); question 12 asks which |
| contest | 43 | leave | a K7 kind |
| bound | 43 | term, question 7 | or translate: "counts in X's name"; the guarantee of who signed is written in it |
| in force | 42 | translate | his (29 November, 00:31): valid under K2, anchored, not ended |
| receiver | 35 | leave, question 3 | K6's or Money's |
| buyer | 34 | leave | "a signer who fills a spot" says what the grammar reads |
| offer | 27 | leave | "Terms that name a role"; "changes no answer" (5.11.8) |
| service | 25 | leave | "Plain words for a use of the grammar" (§3.2) |
| receiving side | 24 | leave | K6's |
| people, person | 19, 17 | translate | "a signer"; "A person is bound" (5.6.1) reads "a signer counts as bound" |
| rights | 17 | translate | "what the filling's Terms give, as K1 reads it" |
| doer | 17 | leave | K6's |
| judge | 15 | leave | a module a cMIP names; the grammar reads none |
| work | 13 | leave | "not a separate thing in it" (§3.2) |
| obligation, owes, owed | 13, 10, 4 | translate | the one the grammar reads: "whether what a filling's Terms give still applies (K1)" |
| vow | 12 | leave | "no more meaning than that" (§3.1) |
| sequence | 12 | leave | K6's |
| payer | 12 | leave | Money's word for a payment's signer |
| agent, grantor | 11, 10 | translate | "the signer of an act made for another"; "the one `for` names" |
| pin | 10 (7 lines) | delete | his: the problem is gone |
| confirmation | 10 | leave | the report block's |
| deal | 9 | leave | "Plain words" (§3.2) |
| apply, applies | 7 | translate | K1's answer: "still gives" |
| judicial, executive, constitution | 6, 3, 3 | leave | the companion's frame |
| dissolved | 6 | term, flagged | his word for the guarantee (28 November, 08:57); or translate: "ended, and no filling still bound" |
| shares, share | 4, 2 | leave | his: "It’s all in the cMIPs" |
| payout, fee | 4, 2 | leave | K6's lines |
| vote, majority, teller | 3, 2, 3 | leave | modules; cMIPs' |
| drafters | 3 | leave | the companion's |
| controller | 3 | leave | K6's |
| rival | 3 | delete | "tip" |
| bought, access | 3, 1 | leave | 5.11.7's story |
| partner | 2 | leave | his scenario (28 November, 08:38) |
| member | 2 (1 as a person) | leave | 5.11.6's "a member who was outvoted"; the other is a set's member |
| maker | 2 | leave | "the Terms' signer" |
| succession | 2 | leave | "not a term of this text" |
| race | 1 | leave | his word for what may happen inside a fork; the companion's |
| collective | 1 | leave | his: "A collective as such does not exist in MOR anymore" (28 November, 15:31) |
| update | 0 | done | counted: the word is gone from draft 26, as he asked |
| ending, ended, ending condition | many | term | his words (28 November, 08:56) |
| known party, unknown party | many | term | his words (27 November, 18:47); the two classes the guarantee tells apart |
| keeper, clock, anchoring | many | term | his words; the stated where and the time |
| party, author, signer | many | term | the forms of `parties` and `authors` |
| client, verifier | many | term | the MICS's; Agreements uses them |
| chain | 7 lines | translate | "the agreement's acts" (item 41); "line" where it means one signer's |
| standing obligation | 1 | leave | the companion's |

Counted in all: 52 words or word groups; 10 the core keeps as terms (two of them flagged, one pair to be made one), 7 to translate, 2 to delete, 32 to leave to cMIPs, clients and the companion, and 1 ("update") already gone.

## 3. The counts

| Part | Items | Keep | of which cut | To a cMIP | Companion | Delete |
|---|---|---|---|---|---|---|
| §3 definitions | 78 | 45 | 14 | 10 | 6 | 17 |
| §4 fields and paragraphs | 37 | 29 | 6 | 3 | 0 | 5 |
| §5 rules | 67 | 44 | 23 | 16 | 2 | 5 |
| §6 tasks | 14 | 8 | 4 | 2 | 0 | 4 |
| **All** | **196** | **126** | **47** | **31** | **8** | **31** |

Counted from the verdict lines above (`awk` over the file, by section). "To a cMIP" includes two items sent to the MICS's report block (162, 164), since the block is a text above Agreements that cMIPs and the MICS share. Of the 31 deletions, 12 are "another text's" (the MICS's, Money's, Development's, Envelopes'), 9 are duplicates of a rule kept, and 10 solve a problem that no longer exists or never did (the pin, "in force", the set of acts, twice, vow, work, shares, service and deal, 5.4.2, "Standing").

By weight, counted by `wc -w` over the sections: §5 is 14,526 words; §5.11, which goes whole, is 2,707 (19 per cent of §5); §3.2, of which 11 of 18 definitions leave, is 1,290; §6.1, which goes, is 419. The 47 cuts are not weighed: the page below is what they leave.

**The five largest removals**, by words and by how far they reach:

1. **§5.11 whole**, with the definitions it rests on (leg, leg report, sequence, doer and receiving side, receiver and receiver for an act, data cMIP, contest, buyer, offer, vow, payment, report and call): nine rules, 2,707 words, and 14 definitions. To K6, K8, a K7 kind, the MICS's report block and Money.
2. **The pin and "in force"**: two definitions, the pin's sentences in 5.1.2, 5.4.1, 5.4.5, 5.13.3 and 5.13.4, 42 uses of "in force" to translate, and the field and socket name `in_force` to rename (question 6). His (29 November, 00:31).
3. **§3.2's cast and §5.6.5 and 5.6.6**: work, shares, service and deal, buyer, offer, rights, constitution, executive and judicial, succession, standing obligation; and the two rules that frame them. To the companion or deleted.
4. **The receiver and its following**: `receiver`, `control`, 5.1.3, 5.1.4, 5.1.5, 5.11.2, K6's row. To K6 or Money, with question 3.
5. **The spot's five sorts and the filling's clockwork**: 5.10.1's sorts and `what`, 5.10.4, 5.10.5, 5.10.8, K5's "Trust" cell. To the K5 and K1 cMIPs' parameters.

After these, the smaller ones: §6.1's modules and "Standing", §3.5's three verbs, the set of acts, `agreement` on a Statement, `answers`, `calls`, 5.8.4, 5.12.7, 5.13.5.

## 4. What is left: the core of Agreements, as the keeps alone

In plain words: two kinds of act, their fields, nine holes for cMIPs, and six promises. Then precisely.

**Acts.** Agreements has two act types. **Terms** state what is agreed and are signed by one author; publishing them is that author's assent. A **Statement** is any act made within an agreement: its `terms` names the Terms act. An **agreement** is one Terms act (its **root**, by fingerprint) and every Statement whose `terms` names it. It has no versions: no act changes what Terms say, and no act makes one agreement go on as another. A verifier is whoever applies these rules to the acts it holds; it answers questions and decides no dispute.

**Terms carry:** `parties` (each a signer by identity, a role with its K5 socket, or an agreement by its root; each once), `authors` (positions among the parties, signers only; the Terms act's signer is an author whether named or not), `body` (the act id of a Text act, with its K1 socket), `relies_on` (fingerprints of what the Terms use or relied on), `closing_pointer` (roots of agreements these Terms say are no longer valid and once existed), a K2 socket (which assents complete the Terms; default, an assent in the name of every party named as a signer), `powers` (entries of sort and K3 socket), `keeper` (relay identifiers, with a K9 socket; default, every keeper named), `clock` (an identifier), `condition` (a K4 socket; default, an act that ends in the name of every known party), `envelope` and `envelope_at` (read by Envelopes), and `previous`. **Statements carry:** `terms`, `kind` (assent, counter signature, resolve, or a K7 socket), `content` as the kind says, `for` and `under` together, `previous`, `relies_on`, `settlement` (a Money act), and, for a resolve, `resolves` and `continues`. Each field holds one kind of value; an act with a field these tables do not give, or lacking a required one, is not an Agreements act and gets no answer. Every cMIP and every piece is named by fingerprint. The words of Terms are a Text act, named in `body` by its act id; the grammar does not read them.

**The nine sockets, each with one question:** K1 body (what do these words say, and does what a filling gave still apply), K2 completion (are the assents that complete these Terms present), K3 power (does this act of this sort count for the parties), K4 ending condition (is the agreement ended by these acts), K5 spot (who fills this spot, by which proof, and does it still take new identities), K6 control and K8 data (held or moved, question 3 and 4), K7 kind (what does a Statement of this kind state), K9 keepers (is this act at enough of the keepers named). What an agreement does is always a socket's answer; a verifier passes it on as the cMIP's, named, and answers **unchecked** where it lacks the cMIP.

**The six guarantees, which no cMIP may break:**

1. **Who signed, in whose name.** A signer counts as bound by an act they signed in their own name; by an act whose `for` names them, whose `under` names Terms they assented to, that give a power for that kind, whose K3 socket says yes; and by an ending of an agreement they are a known party of. An act with `for` and `under` binds the one `for` names, never its signer as their own. An agreement signs by an act `for` its root `under` its own Terms, through a power they give, or by one such act from each of its signers; one level. An assent binds its signer while the Terms are valid under K2, anchored where they state a clock, and not ended, with the one exception below. A counter signature cancels the assent it names, only one shown before the Terms' completion; unordered against the completion, it is a fork. Every act within an agreement names, in `previous`, its signer's previous act there; one that names another signer's act, or another agreement's, is invalid.
2. **What names what.** Any fingerprint in any field of any act held is a knot, whatever the layer. B is shown after A when acts held, each naming the one before, lead from B to A; it proves after, never before, never absence. A naming in `relies_on` says what it names still stands; in `closing_pointer`, the opposite. A missing act named in a field leaves the answer **unchecked**: never a yes, never a no. Anchorings place acts in time, not after one another.
3. **A fork.** Two acts that compete to change the same state, with no order shown (a signer's line forked by `previous`; two endings; a counter signature against a completion), are a fork: neither counts, nothing built on either counts, the earlier state stays, and a verifier shows both and chooses neither. It is resolved by a Statement of kind resolve naming every tip and the one that continues, signed by the forked signer or under a power of sort `resolves`; two resolves continuing different tips are a fork. What a stranger built on a set-aside tip stands, shown **disputed**.
4. **The stated where.** Where Terms name keepers, an act counts for the agreement only where it is at as many of them as the K9 socket says (default, all); an act not there is no act of the agreement and makes no fork. A keeper is a relay: it accepts, relays and serves, and gives no order and no truth. A keeper that cannot be reached leaves the answer **unchecked**, the signed acts that bear on it shown beside as evidence.
5. **An anchoring.** An act that names a clock is anchored to it. Terms that state a clock are provisional until anchored: nothing counts under them before. Every answer in time is per the clock the Terms name, from each act's own anchoring; a reader's own anchoring answers only as that reader's. A condition in time with no clock the Terms state is refused: the Terms are invalid.
6. **The unknown party's protection.** A signer who fills a spot is bound only by their own assent, to the Terms their proof names, which bind the known parties to them as those Terms say, for as long as K1 says they still apply on the clock those Terms name, whether or not the agreement has ended. No ending, no new agreement, no closing pointer and no power the Terms carry reaches a filling; a filling gives no power; only an act of the holder's own does. An ended agreement is not dissolved while any such filling still applies. An agreement that is a known party of another ends only with every known party of every agreement it is bound to.

**Ending and closing.** An agreement is ended when its K4 socket answers valid on the acts held, or by its clock; nothing made within it after counts under it. A closing pointer in new Terms closes the agreement it names where the pointer's signatures meet that agreement's ending condition, wherever the new Terms are kept. Two endings nothing orders are a fork.

**The answers.** **shown** and **not shown** (with the reason) for what the acts establish; **unchecked** where an act, a cMIP or a keeper's answer is lacking; **invalid** where the act itself shows it cannot count; **valid** and **not valid** for every check made under a named cMIP or default; **fork**; qualified **as shown** (as far as the acts held show, naming how many keepers), **per clock** or **per anchoring**, and **disputed**. Where one fault fits two rules, a verifier names the first in §4.4's order. One client duty, marked as conformance: a client holding both tips of a fork shows neither as resolved.

That is the page. It is written from the keeps, in the text's own words shortened; it decides nothing, and where it reads two of his decisions as one sentence (the two classes; the keeper as a where), the ledger holds the longer form.

## 5. Questions, in one batch, the largest first

Each with my lean. None is decided here.

1. **Does §5.11 go whole, with the Control socket's accounting?** The nine rules describe how money and reports move between the people of a sale. Nothing in them is a guarantee of the six, and the one sentence that is one ("no answer of this text carries a report beyond its leg") is the report block's. *Lean: yes, whole; the core keeps `settlement`, the knot a payment makes, and whichever sockets question 3 and 4 leave it.*
2. **One word, "valid", for every check (his 29 November, 00:02), or draft 26's "valid" for endings and "shown" for the rest?** The ledger's later line widens it; draft 26's §3.6 still narrows it. Two verifiers written to the two texts would answer the same fact in different words. *Lean: his later line: valid, naming the cMIP or the default, for every check under a socket; shown and not shown stay for what the acts alone establish (an order, a presence); unchecked, invalid and fork as they are.*
3. **Are `receiver` and `control` (K6) Agreements' or Money's?** They route what is paid to an agreement and account for passing it on. Bytes can follow `receiver` from agreement to agreement, but no guarantee rests on it, and §7 already leaves "How far a verifier follows" open. *Lean: Money's, as a payee pointer's cMIP; Agreements keeps no field for who is paid.*
4. **Is `data` (K8) Agreements' socket or the report block's?** The question it answers is about reports, and the block is the text that says where a report goes. *Lean: the block's; if the block wants a socket in Terms for it, the block names the field, and Agreements carries it as it carries `envelope` for Envelopes.*
5. **Does 5.5.6 override an ending condition the parties chose?** His sentence of 28 November, 15:31 ("That agreement cannot come to an end unless all parties agree") is read in 5.5.6 as a rule beside K4, so an agreement that is a party ends only with every known party of every agreement it is bound to, whatever its own condition says. That is a guarantee for known parties, by their signature; but it also means a K4 cMIP the parties chose is not the whole answer for such agreements. *Lean: keep it as he said it, as the one place a guarantee sits above K4, and say so in the rule.*
6. **Rename `in_force` and K2?** The field and the task carry the word he asked out of the core. *Lean: rename to `completion`, "Are the assents that complete these Terms present?", and let a verifier answer "valid under K2"; a byte change for the codemeister, a word change for the text.*
7. **Keep "bound", or translate it?** It is the one legal word the first guarantee is written in, 43 uses. "Counts in X's name" says the same of bytes. *Lean: translate; "bound" is what people feel, "counts in their name" is what a verifier shows.*
8. **Do `envelope` and `envelope_at` stay in Agreements' table?** The grammar reads them only as knots; Envelopes reads them. *Lean: stay, as fields another layer reads, one row each, as `settlement` stays for Money.*
9. **Does `answers` go into `relies_on`?** The grammar reads it only as a naming. A reply that does not rely on what it answers would then say more than it means. *Lean: keep one naming field, `relies_on`, and let a K7 kind that wants a reply field carry it in `content`; small, and I may be wrong about replies that do not rely.*
10. **Does 5.4.2 guard anything?** "Terms that name a party by role MUST carry `in_force`": the default counts signers only, so Terms with a role complete by their signers' assents without it. If the rule was written for an older default (every party, roles included), its problem is gone. *Lean: delete.*
11. **Where does "a cMIP declares what it needs" live?** 5.8.6 refuses Terms that do not supply a clock or keeper a named cMIP needs, and reads the need from the cMIP's own published text "in the form Development fixes". The guarantee (no condition in time without a clock) is Agreements'; the declaration's form is Development's and still open (§7). *Lean: Agreements keeps the refusal in one sentence and cites Development for the form; nothing more here until Development is rewritten.*
12. **Spot or role?** Two words for one thing, 43 uses each. *Lean: "spot", his word ("spot" corrected from "spit", 12 November, in the ledger's own note); "role" stays only as the name of the entry's form in `parties`, if the encoding needs one.*
13. **Does "dissolved" stay as a term?** It names the sixth guarantee's end state in his word. *Lean: keep it, defined in one line as "ended, and no filling still applies"; it is one of his words, and the guarantee is easier to state with it.*
14. **Are the three verbs (lodge, relay, fetch) the MICS's or Envelopes'?** He decided the verbs; draft 26 defines them in §3.5 "for every layer". *Lean: the MICS's, in its common conventions, once; Agreements uses them.*
15. **Who writes the companion's share?** Eight items go to the companion and 47 cuts leave text behind; the companion for draft 26 already runs to 575,634 bytes (counted). *Lean: the scribe, in the pass that applies what he decides; this audit does not move text.*

*End of the audit. Fable 5.1; a proposal; nothing here is decided.*
