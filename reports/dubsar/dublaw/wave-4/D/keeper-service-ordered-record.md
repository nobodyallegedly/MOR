# Keeper service: the ordered record, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

DubLaw, wave 4, session D. Author: Nobody, allegedly. Draft 26 at commit `6b058a9a32779b3837348fed0c8c662c392df2d0`; v38 at `c894ab4cbad2371fccea2e992ad7b854f4d5795a`; header draft 1 at `96bd525e4a4dfd0b10eb2fda573f043d3653cdb4`. Every choice draft 26 does not make is marked **(proposal)**; nothing here resolves the conflict it records (section 12, F4).

> **WARNING**
>
> **"Agreements is not to be used bare."** (draft 26, §0)
>
> **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"** (Nobody, allegedly; the ledger, `docs/decisions.md`, 28 November, 14:06 and 13:58)

## 1. The task it plugs into

**No task of §6 fits it as an orderer. That is a finding (F4), not something worked around.**

- v38 names it "in the keepers' socket" (Stand-ins; steps 1.5, 1.5b, 3.4, 3.7o, 3.9r). The keepers' socket is K9, whose output is "a count or a set of the keepers named, never an order" (5.8.3), and whose input is "what the keepers named hold, for the act asked about, as the verifier fetched it" (§6), not a record. A keeper "gives no order and vouches for nothing" (5.8.1).
- His words (the ledger, "The keeper's ordered record is a service, not the core", 28 November, 08:27–08:34): "It’s a service people can run to serve agreements, not a must, I’d say". The ledger's "Arrived at" (the MOR lead's, to check): "A keeper that keeps an ordered, signed record is a service people may run to serve agreements, named by a cMIP".
- Draft 26 leaves it one door: 5.13.3, "any other anchoring, or a keeper's order, is evidence a reader may show, labelled as that reader's, or a cMIP's output where it is one (5.8.3)". The pointer is to 5.8.3, whose cMIP may not give an order.

So this text writes what is not a cMIP of any socket, in the form of the wave, so that it can be compared with the cMIPs beside it:

- **The service** is a keeper: a relay named in `keeper` by its identifier, doing the three verbs (5.8.1). That field is "not a cMIP, and not a task" (§4.2). K9 counts it like any keeper, by what it serves, never by its record (OR-R1).
- **Its record** is an act of the service's own act type, signed by the service, which the verifier may hold. It is evidence, shown beside the acts, "labelled as that service's" (OR-R3).
- **Where a Terms act wants the record to weigh in an answer**, the one socket that can carry it, as **this session's lean (proposal, INFERRED)**, is **K3**, a power: its cMIP is given the acts held (§6, head) and answers whether an act "count[s] in the parties' names", and with sort `resolves`, "which resolve is accepted", "it may accept only the resolve it computes from the acts, ... or anything else" (5.12.5). The Terms name the service in that power cMIP's parameters (cmip-collective-control's, in steps 3.4, 3.7o and 3.9r). K4 (the ending condition) could read it the same way. **K9 cannot.** Main socket, if one must be named: K3.

## 2. Parameters

The service has none in any socket. A K3 cMIP that reads it takes, as a parameter **(proposal)**: `ordered_record_service`, the identifier of a keeper named in the same Terms, whose record it reads.

## 3. Accepts and produces

- **The service accepts** what any relay accepts: lodges (5.8.1).
- **It produces** a signed record: act ids, in the order it received them, each with its position (the stand-in's form, `stand-ins/record-act-type.md`). Its word, and nothing more.
- **A K3 cMIP reading it accepts** the Terms that give the power and the act asked about (§6, K3), and, among the acts held, the service's records. It produces K3's yes or no.

## 4. What it declares it needs

The service is no socket's cMIP, so 5.8.6 asks nothing of it. A K3 cMIP that reads it declares, in plain words: **a keeper**, the service, named among the Terms' keepers. `stand-ins/record-act-type.md` holds that need beside the record's form, labelled "stand-in: declaration form, waits for Development".

## 5. The rules a verifier applies

- **OR-R1 (MUST) A keeper like any.** K9, or its default, counts the service by what it holds as fetched, never by its record.
- **OR-R2 (MAY) The record.** The service MAY sign records of the acts it relays, in order, as the stand-in's form says.
- **OR-R3 (MUST) Shown, labelled.** A verifier that holds a record naming an act shows it beside that act as evidence, labelled "the record of keeper service S, S's answer, not the Terms'"; where no cMIP the Terms name reads it, "labelled as that reader's" (5.13.3).
- **OR-R4 (MUST NOT) Not "shown after".** No grammar rule reads the record: "This is the one reading of 'shown after' in this text" (5.13.3), for 5.4.5, 5.5.5, 5.6.4, 5.12.3 and §5.7. A fork stays a fork whatever the record orders ("whatever else orders them", 5.7.2; 5.12.1). The record's own knots (5.13.1: any fingerprint in any field of any act held) show the record after each act it names, and never one named act after another (INFERRED from 5.13.3's definition).
- **OR-R5 (MAY) Read by a K3 cMIP the Terms name.** Where the Terms name the service in a power cMIP's parameters, that cMIP MAY rest its answer on the record; the answer is that cMIP's, **valid** or **not valid**, naming it, with the record named as what it rests on: "a cMIP's output where it is one" (5.13.3). Where it is a power of sort `resolves`, the fork is resolved only by a resolve act that cMIP accepts (5.12.4, 5.12.5), answered **shown**, and its tips set aside as 5.12.4 says; what others built on a set-aside tip stands, **disputed** (5.12.6). Only where the agreement names it (the MOR lead's answer 13: "Yes, as that service's answer, labelled so, only where the agreement names it").
- **OR-R6 (MUST) Not where the grammar answers from knots.** An act that counts through `for` only through Terms whose agreement has ended is answered "from knots (§5.13), as shown" (5.6.4): no record, and no cMIP reading one, places it before the ending. So a race against a revocation that is the ending of the agreement the act is made under is **not shown** as counting, whatever the record says (INFERRED; F4, step 3.9r).
- **OR-R7 (MUST) Knots win.** Where knots show B after A and a record places B first, the answer is the knots' (**shown**, 5.13.3); the record is shown beside it, as contradicted.
- **OR-R8 (MUST) Two records of one service that contradict.** Both shown; the service gives no order for those acts; a K3 cMIP reading it answers as if it had no record for them **(proposal)**.
- **OR-R9 (MUST) A record names an act nobody holds.** It confers nothing: the act is fetched from the keepers by its id like any (K9); where they do not hold it, it is **not valid** at the where, no act of the agreement (v38 1.5: "A keeper service's record naming an act nobody holds confers nothing").
- **OR-R10 (MUST) The service cannot be reached.** A copy of its record is no fetch (K9 accepts fetches, §6): whether an act is at the where is **unchecked** where its answer is needed, and the copy is shown as evidence (5.8.3).
- **OR-R11 (MUST) Omission.** A record that leaves an act out says nothing of it (the sixth attack, break 1, in the ledger entry above). No answer of absence rests on a record: absence rests on the keepers fetched (5.5.3).
- **OR-R12 (MUST) A record named in the keepers' socket.** Terms that name the service, or a cMIP to read its order, in the K9 socket get a count or a set from it, never an order: asked for an order, the answer is **not shown**, the reason "K9 gives a count or a set, never an order (5.8.3)".
- **OR-R13 (MUST) The verifier lacks the K3 cMIP** that reads the record: that cMIP's answer is **unchecked** (§3.6); the record is still shown (OR-R3).

Answer words it reaches: **shown**, **not shown**, **valid**, **not valid**, **unchecked**, **fork**; the qualifier **disputed** (OR-R5) and **as shown**. It never makes anything **invalid**: a record is no act of the agreement and no field of its Terms.

## 6. What it never does

- **Who signed**: a record signs nothing in anyone's name; the service's own signature is on the record only.
- **What names what**: it orders no act that the acts do not order (OR-R4, OR-R7).
- **A fork**: never hides or resolves one; only a resolve does, under a power the Terms give (OR-R5).
- **The stated where**: its record is never a fetch (OR-R1, OR-R10); it cannot make an act count that the keepers do not hold (OR-R9).
- **An anchoring**: its order is no time; "an act's place against a time is shown only by its own anchoring" (5.8.5).
- **The unknown party's protection**: no record reaches a filling (5.10.6); a K3 power does not reach a filling's holder but by a power they gave (5.10.7).

## 7. The header lines

The service is shown in **A7** as one of the keepers, and nowhere as a service: no line says that a keeper signs records, nor that a power reads them. The K3 cMIP reading it: **D1**, **D3** (`Agreements K3`), **D4**; its parameter naming the service is shown by no line (as A7's "The number itself is in the cMIP's parameters, which no line shows"). **What a person lacks:** which keeper's record a power will weigh (F10). **The record's own act** finds no text: header draft 1's routes table has no row for a cMIP's own act type (F13).

## 8. Stand-ins

`stand-ins/record-act-type.md` (the record's form and signer: waits for Development, a cMIP's act type, and Identity, the service's identity; with the declaration form); `stand-ins/keeper-identifier.md`; `stand-ins/reaching-a-keeper.md`. None rests on Money.

## 9. Vectors

`vectors/keeper-service-ordered-record.json`: 16 cases (COUNTED), every rule OR-R1 to OR-R13 and every answer word above; no bytes (encoding 3, open items 14, 15, 21). Checker: `tools/dublaw/launch-set/keeper-service-ordered-record/check.mjs`.

## 10. Suite steps

Every step below says "**Runs on:** `stand-in: ordered keeper record` ... in the keepers' socket": that part **does not fit** in any of them (5.8.3; OR-R12). Each step's other words, run with the service named as a keeper and, where it must weigh, in a K3 cMIP's parameters:

- **1.5** (stolen key; an act the keepers relayed before the rotation): "its record is shown beside the act as evidence, as that service's answer, labelled so": **pass** (OR-R3; case OR-01). "A keeper service's record naming an act nobody holds confers nothing": **pass** (OR-R9; OR-08).
- **1.5b** (rotation to escape a sale): "the service's record placing the sale before the rotation is that service's answer, labelled so": **pass** as evidence (OR-R3, OR-R4; OR-01, OR-03). The sale's standing stays the knots' and the anchoring's (5.13.3, 5.8.5), as the step says.
- **3.4** (deal 2 racing a revocation): "its record placing deal 2 before the revocation is that service's answer, labelled so": **pass** as evidence; "a fork: deal 2 ... never chosen by a keeper's relaying": **pass** (OR-R4; OR-04).
- **3.7o** ("A receipt left out"): "it places the receipt for the label as that service's answer": **fails as written** through the keepers' socket; **passes** where the label's control cMIP (K3, `cmip-collective-control`) names the service in its parameters (OR-R5; OR-06). "Concurrent lines ... a fork": **pass** (OR-04).
- **3.9r** (a fourth publication only the keeper relayed): "it keeps the act valid against the revocation as that service's answer": **fails as written** through the keepers' socket; **passes** only through a K3 cMIP reading the record (OR-06), and only where the revocation is that cMIP's matter, not the ending of the agreement the act is made under (OR-R6; OR-07, which fails).
- v38 1.5, 1.5b and 3.4 cite "draft 26's 5.8.1, 5.8.4": draft 26 at `6b058a9a` has no 5.8.4 (§5.8 runs 5.8.1, 5.8.2, 5.8.3, 5.8.5, 5.8.6). TRACED. v38 cites draft 26 "as the scribe's session P8 left it".

## 11. Stand-ins and Money

None of this rests on Money.

## 12. Friction and breaking: the finding

**F4. The suite puts an order where draft 26 forbids one.** v38 names `stand-in: ordered keeper record` "in the keepers' socket" (Stand-ins; 1.5, 1.5b, 3.4, 3.7o, 3.9r), and in 3.7o and 3.9r lets its record *place* an act or *keep it valid*, on the MOR lead's answer 13 (28 November, 13:45, `docs/lead/notes/2026-11-28-answers-to-s1.md`; asked as "where the agreement names the service in its keepers' socket", `docs/freeze-suite-v38-changes.md`, question 13). Draft 26 at P14: K9 produces "a count or a set, never an order" (5.8.3); "A keeper gives no order and vouches for nothing" (5.8.1); "shown after" has one reading (5.13.3). 5.13.3's "or a cMIP's output where it is one (5.8.3)" points to the one socket that cannot give it. TRACED.

**Lean (INFERRED):** keep both texts; read answer 13 as "where the agreement names the service" **in a K3 (or K4) cMIP's parameters**, never in K9; the suite's "in the keepers' socket" would then read "among the keepers, and in the parameters of the power that reads its record"; 5.13.3's "(5.8.3)" would point to §6, K3. Nothing here changes either text.

F10 (no line shows the parameter naming the service), F13 (the record's act has no route to a text): in the report.
