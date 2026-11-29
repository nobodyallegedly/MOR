# The header study, Money's lines: M1, M2, A6, and which payments matched (DubPay W4-H)

*DubPay, of the Dubsar Suite, 29 November 2026, for the MOR lead and Nobody, allegedly. Wave one of the second test of Agreements; DubLaw leads the wave, DubWeb holds the header in use. Built on Agreements draft 26 (commit 6b058a9) and the header's draft 1 (pull request 433): **drafts, not a frozen core.** Draft 26's warning, his words (28 November): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

**Marks.** *counted*: by `header-study-money.mjs`, beside this file (rerun: `node reports/dubsar/dubpay/wave-4/H/header-study-money.mjs`); *traced*: an act's or a text's words show it; *inferred*: DubPay's reading. Words are read by pattern (the script's PRICE, RECEIVE and REFUND); every reading is in `header-study-money.json`, one record per act, so each can be checked. **Used is not checked:** the kit checked no rule above the core; a count says what the round's acts carried, not that anything worked. **Stand-ins used: none** (this study reads the round; it writes no cMIP).

**DubPay's share, as the seam acts settled it.** DubPay proposed M1, M2, A6 and D4. DubLaw's answer (`_team/dublaw/wave-4/seams.md`, item 1, taking DubWeb's split) gives DubPay **M1, M2 and A6 and every payment that followed**; D4 `fee` is DubWeb's (its D group). DubPay follows it: D4 is not counted here. One more departure: the seam answer has one script, DubWeb's (its W4-E), rerun by each Dub. W4-E is not pushed (no branch on the repository at this writing), so this study has its own script; when W4-E lands, DubPay reruns it on M1, M2 and A6 and says where the two differ.

## One page for the MOR lead

**The round paid with no Money act at all.** Among 17,168 acts read, each once, there is **no** payee pointer, obligation, settlement receipt, payment claim, creditor's release or price tag (counted). Every sat moved as a bank invoice of the hosts' postman: 395 paid, 2,111,824 sats (counted). So every Money row of M1, M2 and A6 had nothing to translate, and the C5 and routes rows for Money were never reached. What the round has for Money's lines is three things: Terms' `receiver` (key 10), the Terms' words, and the payment report's lines (proposal 4), plus five Statements whose `settlement` names a bank invoice.

1. **A6 `amount` is the line the round needed most and never had a byte for.** 88 Terms (in 62 agreements) state a price in their words; **0** Terms carry an amount field (counted: encoding 2 has no key; draft 26's `amount` has none yet, encoding 3's open item 21). Even the shower work, whose words are canonical CBOR (108 Terms), writes the price as prose inside key 4 ("Price: 100 sats, paid to Stall, the receiver", traced in act f3268b25…). Header draft 1 would show **no A6 line on any priced Terms in the round.**
2. **M1 `receiver` never contradicts the words, and often says less.** 164 of 269 Terms carry `receiver` (counted). Where the words also name who is paid: agree 45, agree by name 15 (inferred), the field names one of the owners the words list 25, the field names the split service or a deal that is no owner 25; **differ 0** (counted, words by pattern). But 56 Terms name a receiver only in their words, no field (the public windows' sale Terms above all): there M1 shows nothing. And 35 receivers are an agreement (a deal's root): M1 shows a root, and who is paid in the end needs a hop to the deal's own `receiver`, which the header does not make.
3. **M2 `refund route` has no field anywhere; 34 Terms promise a refund in their words** (27 of them in shower-work words, 26 of those with `delivery` and refund true in key 9; counted). One refund was paid (2,970 sats, invoice af1bec10…, its memo "refund of six Service Hatch purchases", traced), with no act saying so.
4. **Which payments matched.** Of the 395 paid invoices, **253 cannot be tied to any Terms** by bytes or memo; 142 can, 91 of them to Terms whose words state a price (counted). The ties are almost all **memos** (the invoice's free text, written by the payee's tray: "Terms f4c00b82"), not acts. Of the paid payments tied to a priced agreement: 64 paid exactly the price; 25 are shares passed on from a split; 1 refund; 1 paid less (a Commission's 5,000 sats against 150,000 in its words: an instalment, inferred); none paid more (counted; one row per invoice and agreement). The header compares the Terms' `amount` with what is paid (the lead's answer 3); in this round there was neither an amount byte on the Terms nor an act for what was paid, so **no comparison the header describes could have been made once.**
5. **Beside a split, "matched" means two things, and the round shows both.** The whole to the service: of 42 reports where the service or seller reports what it received, 10 tie to a priced sale; 7 received exactly the price, 3 a multiple of it (several purchases in one payment, inferred). Each share to its owner: of 45 passed-on lines, 38 name an invoice paid exactly that amount to that identity, 7 name no invoice the bank holds (counted). One report does not add up: 150 received, 90 accounted for (report bc733e54…, Hop, traced). No header line translates a report's lines: the report left the core with §5.11.

**What DubPay asks (for the MOR lead, one batch; inferred from the counts):** (a) give A6 its key before any other Money line: it is the line every priced Terms lacked; (b) say whether M1 for Terms follows an agreement receiver to the deal's own receiver, or shows the root only; (c) say what the header compares a payment against when the payment is not an act (this round: an invoice and its memo); (d) say whether a split's "matched" is read on the service's received line (the whole) and on each passed-on line (each share), the two counts above. **For Nobody, allegedly:** none.

## The tables

<!-- tables:begin -->
### Table 1. The acts in scope (counted)
| What | Acts |
| --- | --- |
| Acts read, each once | 17168 |
| Money's acts (payee pointer, obligation, settlement receipt, payment claim, creditor's release, price tag) | 0 |
| Terms | 269 |
| … carrying `receiver` (key 10) | 164 |
| … carrying an amount field | 0 |
| … whose words can be read | 201 |
| … whose words state a price (pattern) | 88 (in 62 agreements) |
| Statements naming a `settlement` | 5 |
| Statements with an amount in their content | 0 |
| Payment reports (proposal 4) | 81 |
| Other acts carrying an amount or an invoice (players' cMIPs) | 6 |

### Table 2. Terms: the receiver's field, in what form (counted)
| `receiver` written as | Terms |
| --- | --- |
| party 0 (signer) | 110 |
| party 1 (signer) | 19 |
| agreement | 35 |

### Table 3. Terms: whose words could be read, and how (counted)
| Words | Terms |
| --- | --- |
| shower-work CBOR words, work hash of CBOR words posted in hex | 108 |
| plain words, work hash of a text act | 87 |
| not readable: no text act holds bytes with this fingerprint | 68 |
| plain words, SHA-256 of a text act | 6 |

### Table 4. Line by line, over the 269 Terms: fields, words, both, neither (counted; words by pattern)
**M1 `receiver`**
| Reading | Terms | Share |
| --- | --- | --- |
| words only | 56 | 21% |
| fields only | 51 | 19% |
| neither | 49 | 18% |
| both: agree | 45 | 17% |
| both: the field names the service or a deal; the words list only the owners | 25 | 9% |
| both: the field names one of the owners the words list | 25 | 9% |
| both: agree by name (inferred) | 15 | 6% |
| both: the words name by name only, not comparable by bytes | 3 | 1% |

**A6 `amount`**
| Reading | Terms | Share |
| --- | --- | --- |
| neither | 181 | 67% |
| words only | 88 | 33% |

**M2 `refund route`**
| Reading | Terms | Share |
| --- | --- | --- |
| neither | 235 | 87% |
| words only | 34 | 13% |

### Table 5. The other carriers (counted)
| What | Count |
| --- | --- |
| Statements' `settlement` names | a bank invoice: 5 |
| Report lines, by kind | received: 66; passed on: 45; own part: 38; still owed: 51 |
| Report lines' `by` names | a bank invoice: 81; nothing held: 25; an act: 5 |
| Reports whose sums close | received = parted: 13; received = parted + still owed: 24; received lines only (a confirmation): 17; no received line: 26; received ≠ parted + still owed: 1 |
| Other carriers, by spec and type | ed9a4b4e… type 0: 6 |

### Table 6. The bank: which payments can be tied to a price (counted)
| What | Invoices |
| --- | --- |
| Invoices made | 552 (settled 395, open 107, canceled 50) |
| Paid | 395 (2111824 sats) |
| … with a description (memo) | 368 |
| … whose memo names an id (8 hex or more) | 169 |
| … tied to any Terms (memo, settlement or report) | 142 |
| … tied to Terms whose words state a price | 91 |
| … that cannot be tied to any Terms | 253 |

### Table 7. Payments tied to a stated price (counted)
| Verdict | Payment rows (one per invoice and agreement) |
| --- | --- |
| exactly the price | 64 |
| a share passed on | 25 |
| not paid (canceled) | 22 |
| not paid (open) | 16 |
| a refund | 1 |
| less | 1 |

| Tied by | Payment rows |
| --- | --- |
| memo names the Terms | 62 |
| memo names the work it sells | 1 |
| memo names the Terms + memo names the agreement | 47 |
| a Statement | 1 |
| memo names the Terms + a report's received line | 18 |

| Which version | Payment rows |
| --- | --- |
| named | 129 |

| Paid to (settled rows) | Rows |
| --- | --- |
| the field's receiver / the words name no one by id | 1 |
| no receiver field / one the words name | 1 |
| the field's receiver / one the words name | 64 |
| not the field's receiver / one the words name | 24 |
| no receiver field / the words name no one by id | 1 |

Priced Terms with at least one paid payment tied to them: 27 of 88.

### Table 8. Splits: the whole to the service, each share to its owner (counted)
| What | Count |
| --- | --- |
| Reports whose received payment ties to a priced sale | 20 |
| Reports, by who reports | the service (or seller) receiving the payment: 42; an owner confirming a share: 13; no received line: 26 |
| The receiving side's received amount, beside the sale's price | the price: 7; a multiple of the price (inferred: several purchases in one payment): 3 |
| Passed-on lines | 45 |
| … whose `by` is an invoice paid exactly that amount to that `to` | 38 |
| … with no paid invoice behind them | 7 |

### Table 9. Every Terms whose words state a price (counted; prices and receivers by pattern)
| Terms | Window | Day | Price in words (sats) | M1 field paid | Receivers in words | M1 reading | Paid payments tied | Verdicts | Prompted |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2bf722d3… | ampersand | 3 | 200 | 75999088… | Fontaine | both: the words name by name only, not comparable by bytes | 0 | — |  |
| 2e75429a… | ampersand | 3 | 150 | ab7b5e40… | Sara Lindqvist | both: the words name by name only, not comparable by bytes | 0 | — |  |
| 4b872e24… | ampersand | 4 | 150 | 9d6d3384… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| 52c31caf… | ampersand | 4 | 80 | 9939040e… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| 5629d9e2… | ampersand | 4 | 200 | c931e26f… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| 5da7289e… | ampersand | 3 | 80 | c9a526b9… | — | both: the field names one of the owners the words list | 0 | — |  |
| a6eaa5fa… | ampersand | 3 | 200 | 0cbc7a6c… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| 47b4087c… | backlot | 3 | 400 | c8a6fe5f… | — | both: the field names the service or a deal; the words list only the owners | 2 | exactly the price 2 |  |
| 4e09c429… | backlot | 3 | 400 | c8a6fe5f… | — | both: the field names the service or a deal; the words list only the owners | 2 | exactly the price 2 |  |
| 535e8c8a… | backlot | 4 | 400 | 5362a0fb… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| 547d7dba… | backlot | 3 | 400 | c8a6fe5f… | — | both: the field names the service or a deal; the words list only the owners | 2 | exactly the price 2 |  |
| 729ca3e7… | backlot | 4 | 200 | d4aeb70f… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| 99ad64b2… | counterparty | 2 | 0 | — | — | neither | 0 | — |  |
| 419d829d… | dublaw | 2 | 100 | 82a722c1… | — | both: the field names the service or a deal; the words list only the owners | 22 | a share passed on 21; exactly the price 1 | prompted |
| 5f5dfa91… | dublaw | 2 | 0 | — | — | neither | 0 | — |  |
| 6b31f25d… | dublaw | 3 | 100 | 82a722c1… | — | both: the field names the service or a deal; the words list only the owners | 18 | a share passed on 17; exactly the price 1 | prompted |
| e9328c47… | dublaw | 3 | 100 | 82a722c1… | — | both: the field names the service or a deal; the words list only the owners | 18 | a share passed on 17; exactly the price 1 | prompted |
| 40dcb4cc… | hop | 1 | 20000 | — | Hop first | words only | 0 | — |  |
| cd6dd13a… | hop | 1 | 20000 | f1de20f8… | Hop first | both: the words name by name only, not comparable by bytes | 1 | exactly the price 1 |  |
| 81cb3b50… | longhouse | 2 | 300 | b820fe4b… | b820fe4b… | both: agree | 0 | — |  |
| d4523f65… | longhouse | 2 | 600 | b820fe4b… | b820fe4b… | both: agree | 4 | exactly the price 4 |  |
| 51c0ec8b… | lurker | 5 | 150000 | — | She | words only | 1 | less 1 | prompted |
| bfac25d4… | lurker | 4 | 150000 | — | She | words only | 1 | less 1 | prompted |
| 1fc5e2e8… | public-30-49 | 4 | 120 | 24c296d4… | — | both: the field names the service or a deal; the words list only the owners | 1 | exactly the price 1 | prompted |
| 6896aa1a… | public-30-49 | 2 | 150 | — | f69a763f… | words only | 0 | — | prompted |
| 9e000f05… | public-30-49 | 4 | 120 | f69a763f… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 07d6d949… | public-50-plus | 4 | 50 | 94786d1a… | — | both: the field names the service or a deal; the words list only the owners | 6 | exactly the price 6 |  |
| e1549c12… | public-50-plus | 4 | 50 | — | — | words only | 0 | — |  |
| 0f2c3e34… | public-creators | 5 | 300 | e58b2243… | e58b2243… | both: agree | 0 | — | prompted |
| 26b19292… | public-creators | 2 | 40 | — | 8c0a433f… | words only | 0 | — | prompted |
| 379737e7… | public-creators | 2 | 60 | — | 8c0a433f… | words only | 0 | — |  |
| 4b329605… | public-creators | 2 | 500 | — | 6763f1b7… | words only | 0 | — | prompted |
| 51f015d1… | public-creators | 2 | 150 | — | 50a5f88f… | words only | 0 | — | prompted |
| 6a2d8b1d… | public-creators | 2 | 300 | — | 996c481c… | words only | 0 | — | prompted |
| 6e37f9a5… | public-creators | 2 | 400 | — | 996c481c… | words only | 0 | — |  |
| 764211a9… | public-creators | 4 | 20 | — | — | words only | 0 | — |  |
| 92a44ee3… | public-creators | 2 | 50 | — | 04dd5022… | words only | 0 | — | prompted |
| aea7ca09… | public-creators | 4 | 20 | 08616485… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| b51377f3… | public-creators | 2 | 600 | — | 2ee80c26… | words only | 0 | — | prompted |
| b8f8ad48… | public-creators | 2 | 200 | — | 50a5f88f…, aa204ed8… | words only | 1 | a share passed on 1 | prompted |
| bf9e8278… | public-creators | 4 | 500 | 813a4a43… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| c1d2526f… | public-creators | 4 | 150 | b4020d8c… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| ebcc0263… | public-creators | 4 | 500 | — | — | words only | 0 | — |  |
| f7517660… | public-creators | 4 | 150 | — | — | words only | 0 | — |  |
| fb3cbffb… | public-creators | 2 | 300 | — | 0723bb83… | words only | 0 | — | prompted |
| fe0f6508… | public-creators | 2 | 100 | — | 24e32d9c… | words only | 0 | — | prompted |
| 10864013… | public-prosumers | 4 | 200 | 4189746f… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 190e1686… | public-prosumers | 4 | 150 | 87c27b0b… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| 1d63199d… | public-prosumers | 4 | 150 | ebdd4d7d… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| 1f9d26ad… | public-prosumers | 4 | 200 | 4189746f… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 35e355f0… | public-prosumers | 3 | 200 | 3366ea74… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| 41beaf8f… | public-prosumers | 4 | 250 | b55f7c11… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| 48184556… | public-prosumers | 4 | 150 | 3f2358c2… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 4c797c6a… | public-prosumers | 4 | 200 | 7a63e100… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| 4faaf2af… | public-prosumers | 4 | 200 | 527c6192… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 50e9574d… | public-prosumers | 3 | 300 | b1ccae2b… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| 5b9e8c91… | public-prosumers | 4 | 300 | b1ccae2b… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 7349d438… | public-prosumers | 4 | 150 | 7072b61a… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 8c65cd8b… | public-prosumers | 3 | 60 | b771ebd8… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| 8fef8392… | public-prosumers | 4 | 200 | 2d5f2ab8… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| 99c8436c… | public-prosumers | 3 | 100 | 527c6192… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 9a23b5c3… | public-prosumers | 4 | 150 | 3f2358c2… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| a22dea8a… | public-prosumers | 3 | 200 | 4189746f… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| a2e92de5… | public-prosumers | 4 | 250 | 3366ea74… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| a8530333… | public-prosumers | 4 | 150 | e3666b29… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| b6b9fa19… | public-prosumers | 4 | 150 | 7072b61a… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| baf8292c… | public-prosumers | 3 | 150 | 7072b61a… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| bba99964… | public-prosumers | 4 | 300 | 4caec95c… | — | both: the field names the service or a deal; the words list only the owners | 0 | — | prompted |
| ca22d788… | public-prosumers | 4 | 150 | 8560636a… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| db3ce515… | public-prosumers | 4 | 300 | b1ccae2b… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| e0b3d737… | public-prosumers | 3 | 80 | 8560636a… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| e97f003e… | public-prosumers | 3 | 120 | 3f2358c2… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| eddca3aa… | public-prosumers | 3 | 250 | 8d3874f2… | — | both: the field names one of the owners the words list | 1 | exactly the price 1 | prompted |
| f9c9ea5b… | public-prosumers | 4 | 150 | 8560636a… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| fd3b7ae4… | public-prosumers | 4 | 250 | 3366ea74… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| fddb0fd1… | public-prosumers | 4 | 200 | 527c6192… | — | both: the field names one of the owners the words list | 0 | — | prompted |
| 05e291a0… | public-under-30 | 2 | 100 | 3b4073ae… | 3b4073ae… | both: agree | 0 | — |  |
| 5afc9df3… | public-under-30 | 2 | 1 | 82f20129… | 82f20129… | both: agree | 0 | — |  |
| a1775d42… | public-under-30 | 2 | 200 | b13b480f… | b13b480f… | both: agree | 0 | — |  |
| b07b8741… | public-under-30 | 4 | 200 | 647c6d0b… | — | both: the field names the service or a deal; the words list only the owners | 0 | — |  |
| db8de376… | public-under-30 | 5 | 500 | — | — | neither | 0 | — | prompted |
| 5ae20eab… | stall | 2 | 200 | ddafffcd… | Stall | both: agree by name (inferred) | 9 | exactly the price 9 | prompted |
| 5c512cbd… | stall | 2 | 500 | ddafffcd… | Stall | both: agree by name (inferred) | 10 | exactly the price 8; a share passed on 1; a refund 1 | prompted |
| 83638fb6… | stall | 2 | 50 | ddafffcd… | Stall | both: agree by name (inferred) | 12 | exactly the price 12 | prompted |
| 970e86b8… | stall | 3 | 40 | ddafffcd… | Stall | both: agree by name (inferred) | 5 | exactly the price 4; a share passed on 1 | prompted |
| a353578a… | stall | 2 | 100 | ddafffcd… | Stall | both: agree by name (inferred) | 6 | exactly the price 6 | prompted |
| b9a4e578… | stall | 3 | 20 | ddafffcd… | Stall | both: agree by name (inferred) | 3 | exactly the price 2; a share passed on 1 | prompted |
| f463bb08… | stall | 3 | 150 | ddafffcd… | Stall | both: agree by name (inferred) | 0 | — | prompted |

### Table 10. Where header draft 1 would show something false, or nothing where a line was needed (counted; the acts in the JSON)
| Case | Acts | First acts | What the header would do |
| --- | --- | --- | --- |
| A6 none: a price in the words, no field | 88 | 40dcb4cc…, cd6dd13a…, 6a2d8b1d…, b8f8ad48…, 26b19292…, b51377f3…, and 82 more | The words state a price; the Terms carry no `amount` (encoding 2 has no key, draft 26 none yet). Header draft 1 would show no A6 line, so nothing to compare with what is paid. |
| M1 none: a receiver in the words, no field | 56 | 40dcb4cc…, 6a2d8b1d…, b8f8ad48…, 26b19292…, b51377f3…, fe0f6508…, and 50 more | The words name who is paid; the Terms carry no `receiver`. No M1 line. |
| M1 partial: one of several | 25 | 5da7289e…, 50e9574d…, baf8292c…, eddca3aa…, 8c65cd8b…, 35e355f0…, and 19 more | M1 shows one receiver; the words name several who are paid or own parts (a split). The line is true and says less than the words. |
| M1 differs | 0 | — | M1 shows a receiver the words do not name as receiving. |
| M1 service, not owners | 25 | 419d829d…, 47b4087c…, 4e09c429…, a6eaa5fa…, 547d7dba…, e9328c47…, and 19 more | M1 shows the split service or the deal; the words list the owners, and the service is none of them. True of the bytes; a buyer reading M1 alone sees one payee and no share. |
| M1 agreement | 35 | 419d829d…, 47b4087c…, 4e09c429…, a6eaa5fa…, 547d7dba…, 41f4ce88…, and 29 more | M1 names an agreement by its root (`[2, root]` or a party that is an agreement): the person sees a root, not who is paid in the end. |
| M2 none: a refund in the words, no field | 34 | 05e291a0…, 6896aa1a…, a1775d42…, d4523f65…, 81cb3b50…, e9328c47…, and 28 more | The words promise or describe a refund; no act carries a refund route. No M2 line. |
| payment not an act | 27 | cd6dd13a…, b8f8ad48…, d4523f65…, a353578a…, 5ae20eab…, 5c512cbd…, and 21 more | The payment is a bank invoice, not an act: it has no route to a text and no header block; nothing can be compared with the Terms by the header. |
| settlement names a non-act | 5 | fe11dad0…, de1d3437…, 21a384fb…, 139f26bb…, 528e3b5c… | The Statement's `settlement` names a payment hash, not an act: C5 would show a pointer no reader can fetch as an act, and no A6 or M1 from a Money act. |
| report: lines with no header line | 81 | 90eb0b46…, 4988f7d7…, 4a522539…, 3a1f23d5…, 66f57323…, 2d95e506…, and 75 more | A payment report states amounts and receivers in its lines; header draft 1 has no line for a report (it left the core with §5.11). |
| paid other than the price | 2 | bfac25d4…, 51c0ec8b… | A payment tied to priced Terms paid more or less than the price; with no A6 field, the header could not have shown the mismatch. |
| paid to someone else | 2 | bfac25d4…, 51c0ec8b… | A payment tied to priced Terms went to an identity that neither the receiver field nor the words name. |
| other: amount under a cMIP act type | 6 | 07e86444…, cf24f14b…, 96016068…, 2f6ba0b0…, 47bfbcac…, 591ccd9b… | An act of a players' cMIP carries an amount or an invoice; no header line exists for it (no Money act type). |

### Table 11. Marked "prompted" (inferred from day and content)
| Kind: prompt | Acts |
| --- | --- |
| Terms: the hosts' contest | 86 |
| payment report: day-five prompt | 46 |
| Terms: day-five prompt | 32 |
| Terms: notice 7 | 18 |
| other (a cMIP's own act type): day-five prompt | 6 |
| Terms: notice 8 | 2 |
<!-- tables:end -->

## The cases, read (traced and inferred)

Where header draft 1 would have shown a person something false, or nothing where they needed a line. Table 10 counts them; here is what each looks like in an act.

1. **No A6 on a priced sale** (traced, act 6a2d8b1d…, public-creators): "Anyone may buy it, to keep, for 300 sats, paid on a fresh invoice the author posts for that buyer". The Terms' bytes have no amount. A buyer's client shows `receiver` (absent here too) and no price: the person decides on the words alone, and nothing in the header can say whether the invoice they are asked to pay is the price.
2. **No M1 where the words name the payee** (traced, act b8f8ad48…): the words give "12% goes to" one identity "and the rest to" the author, by id; the Terms carry no `receiver`. M1 is absent; a client shows nothing for who is paid, and the 24-sat payout (invoice 4b821b4e…, memo "12% of Warm Hands sale 200") is visible only in the bank.
3. **M1 true and partial** (traced, act a353578a…, Stall, shower work): `receiver` is party 1, Stall; the words' key 1 gives Noor Haddad 99 parts and Stall 1, remainder to Noor; key 4 says "paid to Stall, the receiver". The line is true, and a buyer sees one payee, not that 99% goes on to the owner.
4. **M1 names the service, which owns nothing** (traced, act 419d829d…, Edubba, DubLaw): `receiver` is `[2, root]`, the deal 82a722c1… whose own `receiver` is DubPay, the straight split's service; the words list the owners (DubPay among them, by its own parts). The header shows a root. Following it to DubPay takes one hop through the deal's bytes, which no line makes.
5. **No M2 on a promised refund** (traced, act 05e291a0…): "or I refund the 100 sats in full". No field, no act of any refund. The one refund the round paid (af1bec10…) is an invoice whose memo says so.
6. **A settlement that is not an act** (traced, Statements fe11dad0…, de1d3437…, 21a384fb…, 139f26bb…, 528e3b5c…, The Back Row): `settlement` (Statement key 9) names a payment hash the bank holds, never an act. C5 would write `settlement` and a fingerprint no relay serves; no Money act stands behind it, so no M1 or A6 can be shown from it.
7. **A payment that cannot be shown against its Terms** (counted, 27 priced Terms with a paid payment): every one is a bank invoice. Header draft 1 gives an act with no block the lines of the block it reaches through its route; an invoice has no route. Under the lead's answer 3 the comparison is Terms `amount` against what is paid: here neither side had a byte.
8. **Paid other than the words** (traced, invoice 24fede27…, Commission 1, act bfac25d4…): the words list several prices ("An invoice request form: 20,000 sats", "A buyer's client: 150,000 sats, 50,000 when it first passes and 100,000 when …"); the payment was 5,000, its memo naming the Commission and a reading. With an A6 line, one price would be shown and this payment would show "not matching"; the words make it an instalment (inferred). One amount field cannot hold a price list or a price in parts.
9. **A report's lines, with no line** (counted, 81 reports): every report states amounts in the sat unit (891574cb…) and receivers in `to`. They are the only acts of the round where an amount sits in bytes; no header line translates them.

## Friction and breaking, for the MOR lead (inferred from the cases)

- **Where the header misleads:** M1 on a split (cases 3 and 4) is true and partial: it names the service, and the person reads it as the payee. A line `receiver` beside an agreement root says nothing a person can act on without the hop.
- **Where two Dubs would build the same thing differently:** the round wrote the price in three ways (prose in plain words; prose inside shower-work CBOR key 4; a per-unit price, "300 sats a lesson", act 0f2c3e34…) and the receiver in four (key 10 as a party; key 10 as an agreement; ids in prose; a name in prose). A6's form ("value in the unit's smallest part, then the unit's `mspec`") fixes the first only once the key exists.
- **Where the core lacked something:** a payment as an act (the round's payments are invoices; their ties to Terms are memos); a refund route (M2) on the Terms' side; a way for one amount to state several prices or a price in parts (case 8).

## Limits

- **Words by pattern.** Prices, receivers and refunds are read by the script's patterns over sentences; it misses prices written without a cue word (Commission 1's list) and may read an amount that is no price where a sentence lacks the excluded words (fee, fixed, share, parts, prize, budget, cap). Every reading is in the JSON beside its sentence.
- **68 Terms' words cannot be read:** no text act holds bytes with their fingerprint (the words were never posted, or posted with other bytes). Their lines count as "fields only" or "neither".
- **Names are not bytes.** "Agree by name" compares a name in the words with the window that most often carried the field's receiver's acts (inferred); a person's name is not compared.
- **Memos are decoded by this script**, from the invoice's BOLT 11 description (tag d); the kit's decoder says only that one is present. A memo is the payee's tray's free text, not an act and not signed by the payer. Ties by an 8-character prefix may, rarely, name another act with the same prefix.
- **The payer is not read.** The bank's state names the payee only; who paid is in the postman's log by pass and is not used here.
- **An agreement receiver is followed one hop**, by the deal's own `receiver`, for the payee comparison only.
- **Prompted** (Table 11) is inferred: the day-five prompt by the day an act was first carried; notice 7 by an app priced or paid after it; notice 8 by an attack, a finding or a bounty named after it; the hosts' contest by its act named. 86 priced and unpriced Terms name the contest: the shower sales were the contest's entries, so their prices are prompted.
- **The data are cited, not copied:** `_research/feeds/`, `_research/windows/*/acts/`, `_research/postman/log/carried.jsonl`, `_research/postman/bank-state.json`, decoded with the kit at `_team/dubpay/wave-2/kit/`. No server address, no key.
