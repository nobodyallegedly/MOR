# The rewrite: the seams. The seam table

Rule numbers in this file are those of the text of 22 December, sha256 2a6d3bd5…; the concordance is `concordance.md`.

*The cross-reading session's. Read on `docs/mir/next/MIR.md` as main holds it at 13dbc004 (1,686 lines; sha256 e033cc65f12f3c0426632e0136a40f094cb8f7c659219577ff4635b277f49de8, checked), before any change of this pass. Seven chapters, each written by a session that saw only the chapters before it; this table reads only where one chapter cites, borrows from or leans on another. Nothing here is a decision: a fix is the least change that makes a seam hold, and where a seam cannot hold without a choice, both texts are listed and neither is changed. The fixes themselves, with before and after, are in `report-seams.md`.*

## How the table was made

- **The citations.** Every parenthesis and every inline phrase in the new MIR that names another chapter (the frame by "the frame", a part by its layer's name) with or without a number: "§n", "§n, heading", "rule n", "rules n and m", "5.x.y", "task n", "type n", "field n", a header line by its letter, a part by name alone. Extracted by script (every parenthesis split on ";", every "X, rule n" outside a parenthesis), 399 citations; then the bare citations the script cannot see, the ones that name a chapter once and then its places in a row ("of Identity, this part reads the declarations (§2 and rule 31), which key signs what (rules 7 and 13) …"), read by hand from each part's §1 and from the places the reports name: 12 more. 411 rows.
- **Lands on** gives the place the citation names in the cited chapter, with that place's title, so that the subject can be read off: a rule by its number and title, a section by its number and heading, a subsection by its heading, a task, a type or a header line by its name.
- **Holds the subject?** says whether the cited place holds what the citing line means, and not merely a rule with that number. "holds" where it does; a note where it does not, or holds in part, or holds with something to say. The notes carry the fix number of `report-seams.md`, or the letter S of a seam that needs a choice.
- **The terms** (second table): every term one chapter sets in bold that another chapter uses; where it is defined, and whether the use matches the definition.
- **The answer words** (third table): every place one chapter hands an answer word to another ("as Identity says", "the frame's answer", "Money's answer stands beside"); whether both chapters say the same of it.

## The citations

| line | citing part | citation, as written | lands on | holds the subject? |
| --- | --- | --- | --- | --- |
| 32 | the frame | Identity | the part by name | the keys that sign for an identity: Identity, §2 and §3 |
| 35 | the frame | Identity, rules 1, 5 and 27 | rule 1 "Genesis"; rule 5 "The verifier runs the checks"; rule 27 "A valid rotation" | holds |
| 36 | the frame | Text | the part by name | holds |
| 41 | the frame | the frame: (rules 7 and 8) | (rules 7 and 8) | no numbered rule of the frame; the old frame's rules 7 (a public act's key opens it) and 8 (a private act unopened decides nothing), now the frame's §3, Public and private (line 140). **Does not hold: repointed (fix 1).** |
| 42 | the frame | Identity | Identity, by name; "rule 4" (see the note) | "(Identity; rule 4)": Identity's rule 4 is self-hosting; the subject, `prev`, position and summary, is the frame's own §3, Sequences. The old frame's number. **Does not hold: repointed (fix 2).** |
| 46 | the frame | Envelopes, rule 6 | rule 6 "Hints never decide" | holds |
| 54 | the frame | Text | the part by name | holds |
| 67 | the frame | Envelopes | the part by name | holds |
| 82 | the frame | Identity | the part by name | holds |
| 90 | the frame | Envelopes | the part by name | holds |
| 121 | the frame | Identity | the part by name | holds |
| 154 | the frame | Envelopes, type 4 | type 4 "Encryption key" | holds |
| 154 | the frame | Envelopes, rule 8 | rule 8 "Identity acts are public" | rule 8 groups the encryption key with Identity's acts as public |
| 154 | the frame | Text, type 0 | type 0 "Text act" | holds |
| 165 | the frame | Development, §2 (the pointer fix 9 placed) | §2 Definitions, "Adoption"; rule 1 "Named by its act" | "does not implement … has not adopted" is §2's; "does not hold … cannot have adopted" is rule 1's ("not held, and every question the specification answers is unchecked"). **Holds in part: repointed to §2 and rule 1 (fix 15, after the review).** |
| 197 | the frame | Development | the part by name | holds |
| 200 | the frame | Development | the part by name | holds |
| 202 | the frame | Development | the part by name | holds |
| 227 | the frame | Agreements, task 11 | task 11 "Anchoring" | holds |
| 227 | the frame | Money | the part by name | holds |
| 231 | the frame | Envelopes, type 4 | type 4 "Encryption key" | holds |
| 255 | the frame | Identity, §3, Identity's conventions | §3 The data each act carries, "Identity's conventions" | holds |
| 257 | the frame | Agreements, task 11 | task 11 "Anchoring" | holds |
| 267 | Identity | the frame, §4 | §4 The common fields | holds |
| 278 | Identity | the frame, §3, Sequences | §3 The act, "Sequences" | holds |
| 281 | Identity | the frame, §7 | §7 The header, and the three verbs | holds |
| 310 | Identity | the frame, §9 | §9 Open technical parameters | holds |
| 313 | Identity | the frame, §3 | §3 The act | holds |
| 314 | Identity | the frame, §3, Written for people | §3 The act, "Written for people" | holds |
| 326 | Identity | the frame, §7 | §7 The header, and the three verbs | holds |
| 475 | Identity | the frame, §3, Opening | §3 The act, "Opening" | holds |
| 475 | Identity | the frame, §7 | §7 The header, and the three verbs | holds |
| 493 | Identity | Envelopes | the part by name | Envelopes' rule 29 says it, and cites Identity's rule 12 back for it: each part names the other as the source; both say the same |
| 495 | Identity | Envelopes | the part by name | holds |
| 495 | Identity | Money | the part by name | holds |
| 515 | Identity | the frame, §7 | §7 The header, and the three verbs | holds |
| 525 | Identity | Development | the part by name | holds |
| 552 | Identity | the frame, §3, Sequences | §3 The act, "Sequences" | holds |
| 564 | Identity | the frame, §5 | §5 The answers | holds |
| 613 | Identity | the frame, §5 | §5 The answers | holds |
| 626 | Text | the frame, §4 | §4 The common fields | holds |
| 632 | Text | the frame, §4, `text` | §4 The common fields, "`text`" | holds |
| 636 | Text | the frame, §5 | §5 The answers | holds |
| 642 | Text | Identity, §2 | §2 Definitions | holds |
| 643 | Text | the frame, §3, Sequences | §3 The act, "Sequences" | holds |
| 645 | Text | the frame, §7 | §7 The header, and the three verbs | holds |
| 666 | Text | the frame, §3, Opening | §3 The act, "Opening" | holds |
| 678 | Text | the frame, §4, `text` | §4 The common fields, "`text`" | holds |
| 682 | Text | the frame, §3 | §3 The act | holds |
| 698 | Text | Identity, rule 7 | rule 7 "A chain key signs only rotations" | holds |
| 698 | Text | the frame, §3 | §3 The act | holds |
| 698 | Text | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 698 | Text | the frame, §5 | §5 The answers | holds |
| 702 | Text | the frame, §5 | §5 The answers | holds |
| 716 | Envelopes | the frame, §4 | §4 The common fields | holds |
| 723 | Envelopes | Money, rule 2 | rule 2 "The two pots change with different keys" | holds |
| 723 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 724 | Envelopes | the frame, §3, The shape of an act | §3 The act, "The shape of an act" | holds |
| 729 | Envelopes | Identity, §2 | §2 Definitions | holds |
| 735 | Envelopes | Identity, §2 | §2 Definitions | holds |
| 735 | Envelopes | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 736 | Envelopes | the frame, §3, The shape of an act | §3 The act, "The shape of an act" | holds |
| 738 | Envelopes | the frame, §3, Written for people | §3 The act, "Written for people" | holds |
| 746 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 746 | Envelopes | the frame, §4 | §4 The common fields | holds |
| 764 | Envelopes | the frame, §4 | §4 The common fields | holds |
| 798 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 816 | Envelopes | Identity, rule 7 | rule 7 "A chain key signs only rotations" | holds |
| 816 | Envelopes | the frame, §3, How an act is signed | §3 The act, "How an act is signed" | holds |
| 818 | Envelopes | Text, rule 1 | rule 1 "Every text field is canonical" | holds |
| 818 | Envelopes | the frame, §3, Text in an act | §3 The act, "Text in an act" | holds |
| 818 | Envelopes | the frame, §3, Order | §3 The act, "Order" | holds |
| 826 | Envelopes | Identity, rule 17 | rule 17 "Private links" | holds |
| 826 | Envelopes | the frame, §3 | §3 The act | holds |
| 828 | Envelopes | the frame, §3, Fresh values | §3 The act, "Fresh values" | holds |
| 832 | Envelopes | Identity, §2 | §2 Definitions | holds |
| 832 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 836 | Envelopes | the frame, §5 | §5 The answers | holds |
| 842 | Envelopes | Identity, rules 33 and 34 | rule 33 "Kept acts stay valid"; rule 34 "Acts left out or disowned are not valid" | holds |
| 842 | Envelopes | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 842 | Envelopes | the frame, §3, Chains | §3 The act, "Chains" | holds |
| 843 | Envelopes | Identity, rule 13 | rule 13 "A stolen signing key and the inbox" | holds |
| 843 | Envelopes | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 857 | Envelopes | Money, rule 2 | rule 2 "The two pots change with different keys" | holds |
| 859 | Envelopes | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 859 | Envelopes | the frame, §2 | §2 The six layers, and the direction | holds |
| 861 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 865 | Envelopes | Identity, §2 | §2 Definitions | holds |
| 865 | Envelopes | Identity, §2 | §2 Definitions | holds |
| 865 | Envelopes | Identity, rule 24 | rule 24 "A home's own acceptance conditions" | holds |
| 865 | Envelopes | the frame, §7, §9 | §7 The header, and the three verbs (the relay); §9 The identifier of a relay | holds |
| 865 | Envelopes | the frame, §5 | §5 The answers | holds |
| 867 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 867 | Envelopes | the frame, §3, The shape of an act | §3 The act, "The shape of an act" | holds |
| 867 | Envelopes | the frame, §5 | §5 The answers | holds |
| 869 | Envelopes | Development, §3 | §3 The data each act carries | holds |
| 869 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 871 | Envelopes | Development | the part by name | Development's statement "says nothing of a running relay: not its price, not how long it keeps, not whom it serves"; rule 29 has the whole policy "stated as its relay program's statement says". **Holds in part: reworded (fix 5, the clause the running list asks for; refined by fix 13 after the review: the statement also says what kinds it keeps and which verbs it answers).** |
| 871 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 871 | Envelopes | the frame, §3, Held, or not held | §3 The act, "Held, or not held" | holds |
| 872 | Envelopes | Identity, §2 | §2 Definitions | holds |
| 878 | Envelopes | Development, rules 10 and 11 | rule 10 "Unchecked until adopted"; rule 11 "Adoption by opt-in" | holds |
| 878 | Envelopes | the frame, §7 | §7 The header, and the three verbs | holds |
| 880 | Envelopes | Text, rules 3 and 4 | rule 3 "Plain text, always"; rule 4 "A text format the client lacks still shows its text" | holds |
| 880 | Envelopes | the frame, §5, unchecked | §5 The answers, "unchecked" | holds |
| 884 | Envelopes | Identity, rules 7 and 34  | rule 7 "A chain key signs only rotations"; rule 34 "Acts left out or disowned are not valid" | holds |
| 884 | Envelopes | the frame, §4 | §4 The common fields | holds |
| 884 | Envelopes | the frame, §4 | §4 The common fields | holds |
| 888 | Envelopes | the frame, §5 | §5 The answers | holds |
| 888 | Envelopes | the frame, §6 | §6 Sockets | holds |
| 894 | Envelopes | the frame, §9 | §9 Open technical parameters | holds |
| 895 | Envelopes | the frame, §3, Sequences | §3 The act, "Sequences" | holds |
| 898 | Envelopes | Identity, rule 17 | rule 17 "Private links" | holds |
| 898 | Envelopes | the frame, §4 | §4 The common fields | holds |
| 906 | Money | Identity: which key signs what (rules 7 and 13) | rule 7 "A chain key signs only rotations"; rule 13 "A stolen signing key and the inbox" | rule 13 is the stolen key's reach, which Money reads at rule 2, not which key signs. **Does not hold: reworded (fix 3).** |
| 906 | Money | Development: fields 5, 11 and 13 | fields 5, 11 and 13 | the specification act's fields 5, 11 and 13 (Development, §3). Holds. |
| 906 | Money | Envelopes: §2 (the bare bake); rule 11 (sealing) | §2 (the bare bake); rule 11 (sealing) | holds |
| 906 | Money | Identity: §2 and rule 31 (the declarations) | §2 and rule 31 (the declarations) | rule 31 "Declarations ride on the chain key"; §2 Declaration. Holds. |
| 906 | Money | Identity: rules 33 and 34 (what a rotation keeps) | rules 33 and 34 (what a rotation keeps) | holds |
| 906 | Money | the frame, §4 | §4 The common fields | holds |
| 910 | Money | the frame, §4, `for` | §4 The common fields, "`for`" | holds |
| 912 | Money | the frame, §6 | §6 Sockets | holds |
| 919 | Money | Identity, §2, Declaration | §2 Definitions, "Declaration" | holds |
| 932 | Money | Identity, §2 | §2 Definitions | holds |
| 932 | Money | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 933 | Money | Identity, §3, `declaration` | §3, Identity's conventions, the form `declaration` | holds |
| 933 | Money | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 933 | Money | Identity, §3 | §3 The data each act carries | holds |
| 936 | Money | Agreements | the part by name | holds |
| 940 | Money | the frame, §3 | §3 The act | holds |
| 941 | Money | the frame, §7 | §7 The header, and the three verbs | holds |
| 942 | Money | Agreements | the part by name | holds |
| 942 | Money | the frame, §4 | §4 The common fields | holds |
| 942 | Money | the frame, §3, Held, or not held | §3 The act, "Held, or not held" | holds |
| 943 | Money | the frame, §7 | §7 The header, and the three verbs | holds |
| 944 | Money | the frame, §7 | §7 The header, and the three verbs | holds |
| 956 | Money | the frame, §4 | §4 The common fields | holds |
| 970 | Money | the frame, §4 | §4 The common fields | holds |
| 972 | Money | the frame, §4 | §4 The common fields | holds |
| 985 | Money | the frame, §4 | §4 The common fields | holds |
| 1003 | Money | the frame, §7 | §7 The header, and the three verbs | holds |
| 1009 | Money | Agreements, §3 | §3 The data each act carries | holds |
| 1009 | Money | Agreements | the part by name | holds |
| 1014 | Money | the frame, §5 | §5 The answers | holds |
| 1014 | Money | the frame, §7 | §7 The header, and the three verbs | holds |
| 1020 | Money | Identity, rules 33 and 34 | rule 33 "Kept acts stay valid"; rule 34 "Acts left out or disowned are not valid" | holds |
| 1020 | Money | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1022 | Money | Envelopes, §2 | §2 Definitions | holds |
| 1022 | Money | Identity, rules 7 and 31 | rule 7 "A chain key signs only rotations"; rule 31 "Declarations ride on the chain key" | holds |
| 1022 | Money | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1023 | Money | Identity, rule 13 | rule 13 "A stolen signing key and the inbox" | holds |
| 1028 | Money | the frame, §4 | §4 The common fields | holds |
| 1030 | Money | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1034 | Money | Development | the part by name | holds |
| 1034 | Money | the frame, §6 | §6 Sockets | holds |
| 1036 | Money | the frame, §4, `for` | §4 The common fields, "`for`" | holds |
| 1040 | Money | the frame, §5 | §5 The answers | holds |
| 1040 | Money | the frame, §5 | §5 The answers | holds |
| 1047 | Money | Envelopes, rule 11 | rule 11 "A private act reaches its recipients with its key" | holds |
| 1050 | Money | Agreements | the part by name | holds |
| 1062 | Money | Identity | the part by name | holds |
| 1064 | Money | Identity, rules 7 and 34  | rule 7 "A chain key signs only rotations"; rule 34 "Acts left out or disowned are not valid" | holds |
| 1064 | Money | the frame, §4 | §4 The common fields | holds |
| 1064 | Money | the frame, §4 | §4 The common fields | holds |
| 1068 | Money | the frame, §6 | §6 Sockets | holds |
| 1075 | Money | the frame, §9 | §9 Open technical parameters | holds |
| 1089 | Agreements | Envelopes: §2 (the bake); rule 26; rule 11 | §2 (the bake); rule 26; rule 11 | holds |
| 1089 | Agreements | Identity: rule 7; rules 33, 34 and 35 | rule 7; rules 33, 34 and 35 | holds |
| 1089 | Agreements | Money: §3 (amount); rules 13 and 15 | §3 (amount); rules 13 and 15 | holds |
| 1089 | Agreements | Text: rule 6 | rule 6 | holds |
| 1089 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1093 | Agreements | the frame, §4, `for` | §4 The common fields, "`for`" | holds |
| 1105 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1106 | Agreements | the frame, §3, Anchoring | §3 The act, "Anchoring" | holds |
| 1107 | Agreements | the frame, §3 | §3 The act | holds |
| 1111 | Agreements | Money | the part by name | holds |
| 1118 | Agreements | Identity, §2 | §2 Definitions | holds |
| 1118 | Agreements | the frame, §3 | §3 The act | holds |
| 1118 | Agreements | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 1120 | Agreements | the frame, §3 | §3 The act | holds |
| 1120 | Agreements | the frame, §4 and §9 | §4 `for`; §9 "`for` is one field, key 11, in Terms and Statements too" | holds |
| 1121 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1122 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1123 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1123 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1124 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1128 | Agreements | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 1130 | Agreements | Money, §2 | §2 Definitions | holds |
| 1131 | Agreements | Envelopes, rule 26 | rule 26 "Operated by identities" | holds |
| 1131 | Agreements | the frame, §9 | §9 Open technical parameters | holds |
| 1157 | Agreements | the frame, §3 | §3 The act | holds |
| 1174 | Agreements | the frame, §3, inside key 1 | §3, The shape of an act, the inside's key 1, `type` | holds |
| 1175 | Agreements | Money, §3 | §3 The data each act carries | holds |
| 1177 | Agreements | the frame, §3, Text in an act | §3 The act, "Text in an act" | holds |
| 1181 | Agreements | the frame, §3 | §3 The act | holds |
| 1199 | Agreements | Money, §3 | §3 The data each act carries | holds |
| 1214 | Agreements | Envelopes, type 0 | type 0 "Bake" | holds |
| 1215 | Agreements | Envelopes: `bake_at`: "the act of that bake's chain"; "What follows from the act it names is Envelopes'" | `bake_at`: "the act of that bake's chain"; "What follows from the act it names is Envelopes'" | as line 1422: Envelopes defines no chain of a bake. **Needs a choice (S1).** |
| 1227 | the frame | Money: task 6 through the rail Module's field 5 | task 6 through the rail Module's field 5 | Money, rule 6 says the same. Holds. |
| 1249 | Agreements | Money | the part by name | holds |
| 1252 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1260 | Agreements | the frame, §3, Order | §3 The act, "Order" | holds |
| 1264 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1268 | Agreements | Development | the part by name | holds |
| 1269 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1270 | Agreements | Development | the part by name | A3's clause "also beside the body's socket as the cMIP's own lines show it (Development)" expects a line showing an answer; D1, D3 and D5 translate fields, and the frame keeps every answer out of the header (§7). **Does not hold: the clause dropped (fix 6, as the running list asks).** |
| 1273 | Agreements | Money, M4 | M4 `amount` | holds |
| 1273 | Agreements | Money, M4 | M4 `amount` | holds |
| 1274 | Agreements | Development | the part by name | holds |
| 1275 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1281 | Agreements | the frame, §5 | §5 The answers | holds |
| 1285 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1287 | Agreements | the frame, §5 | §5 The answers | holds |
| 1287 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1289 | Agreements | Identity, Money | the part by name | "(Identity, Money)": no vault and no routing declaration are Money's (§2), no rotation Identity's |
| 1289 | Agreements | Money, rule 4 | rule 4 "For an agreement" | holds |
| 1295 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1295 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1299 | Agreements | Text, rule 6 | rule 6 "What you sign is what you saw" | holds |
| 1299 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1301 | Agreements | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1301 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1333 | Agreements | Identity, §2, End | §2 Definitions, "End" | holds |
| 1337 | Agreements | the frame, §5 | §5 The answers | holds |
| 1341 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1341 | Agreements | the frame, §4, its stated cost | §4 `for`, the stated cost (a party cannot later hand their voice to another) | holds |
| 1349 | Agreements | Identity, rule 35 | rule 35 "Sequences a rotation does not name" | holds |
| 1349 | Agreements | the frame, §3, Fork | §3 The act, "Fork" | holds |
| 1353 | Agreements | Envelopes, rule 26 | rule 26 "Operated by identities" | holds |
| 1353 | Agreements | the frame, §7 | §7 The header, and the three verbs | holds |
| 1361 | Agreements | Development, §3, field 14 | §3, Type 0, field 14 `needs` | holds |
| 1363 | Agreements | the frame, §3 | §3 The act | holds |
| 1363 | Agreements | the frame, §5 | §5 The answers | holds |
| 1363 | Agreements | the frame, §5 | §5 The answers | holds |
| 1363 | Agreements | the frame, §3 | §3 The act | holds |
| 1370 | Agreements | Money, §2 | §2 Definitions | holds |
| 1370 | Agreements | Money, rule 15 | rule 15 "Settled or not settled" | holds |
| 1370 | Agreements | Money, rule 13 | rule 13 "A payment names what it answers"; rule 14 "Who closes an invoice" | "the invoice a receipt answers" is rule 13's; "the invoice end that closes it" is rule 14's. **Holds in part: repointed to rules 13 and 14 (fix 16, after the review).** |
| 1372 | Agreements | Money, §5 | §5 The tasks | holds |
| 1372 | Agreements | Money, rule 8 | rule 8 "An invoice binds nobody" | holds |
| 1404 | Agreements | the frame, §5 | §5 The answers | holds |
| 1404 | Agreements | the frame, §3, Knot | §3 The act, "Knot" | holds |
| 1406 | Agreements | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1406 | Agreements | Money | the part by name | holds |
| 1406 | Agreements | the frame, §5 | §5 The answers | holds |
| 1406 | Agreements | the frame, §5 | §5 The answers | holds |
| 1416 | Agreements | the frame, §3 | §3 The act | holds |
| 1418 | Agreements | Money, rule 13 | rule 13 "A payment names what it answers" | holds |
| 1420 | Agreements | the frame, §3, Held, or not held | §3 The act, "Held, or not held" | holds |
| 1422 | Agreements | Envelopes | Envelopes, by name | "the act of that bake's chain they relied on (Envelopes)": Envelopes defines no chain of a bake (§3, "this part defines no chain named in `objects`"; rule 24; §6 "this part defines no act for it"). **Does not hold; needs a choice (S1).** |
| 1422 | Agreements | Envelopes, §6 | §6 Open technical parameters | holds |
| 1428 | Agreements | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1428 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1428 | Agreements | the frame, §4 | §4 The common fields | holds |
| 1432 | Agreements | Development | the part by name | holds |
| 1432 | Agreements | the frame, §6 | §6 Sockets | holds |
| 1432 | Agreements | the frame, §6 | §6 Sockets | holds |
| 1436 | Agreements | the frame, §6 | §6 Sockets | holds |
| 1437 | Agreements | Money, rule 11 | rule 11 "Who brings a receipt in"; §2 Payer; rule 12 "What a receipt carries of the payer" | rule 11 says whose receipt is the payer's; the payer as the invoice's `to` is §2's and rule 12's. **Holds in part: repointed to §2 and rule 12 (fix 17, after the review).** |
| 1437 | Agreements | Money, rule 13 | rule 13 "A payment names what it answers" | holds |
| 1448 | Agreements | the frame, §9 | §9 Open technical parameters | holds |
| 1450 | Agreements | the frame, §9 | §9 Open technical parameters | holds |
| 1451 | Agreements | Development | the part by name | holds |
| 1459 | Development | Envelopes, rule 30 | rule 30 "Nothing under a specification the client lacks" | holds |
| 1459 | Development | Identity, rules 33 and 34 | rule 33 "Kept acts stay valid"; rule 34 "Acts left out or disowned are not valid" | holds |
| 1459 | Development | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1459 | Development | Money, §2 | §2 Definitions | holds |
| 1459 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1459 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1459 | Development | the frame, §4 | §4 The common fields | holds |
| 1459 | Development | the frame, §4 | §4 The common fields | holds |
| 1467 | Development | Money, rule 9 | rule 9 "Checked by the rail Module's rule" | holds |
| 1468 | Development | the frame, §6 | §6 Sockets | holds |
| 1476 | Development | Identity, §2 | §2 Definitions | holds |
| 1476 | Development | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 1477 | Development | Envelopes, §2 | §2 Definitions | holds |
| 1479 | Development | Identity, §3 and §4 | §3 The data each act carries; §4 The validity rules (the sequence) | holds |
| 1479 | Development | the frame, §3, Absent fields | §3 The act, "Absent fields" | holds |
| 1479 | Development | the frame, §3 | §3 The act | holds |
| 1480 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1481 | Development | the frame, §4 | §4 The common fields | holds |
| 1481 | Development | the frame, §3, Order | §3 The act, "Order" | holds |
| 1481 | Development | the frame, §3, Public and private | §3 The act, "Public and private" | holds |
| 1482 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1482 | Development | the frame, §3, Written for people | §3 The act, "Written for people" | the frame's `chain` line is written with the `mact`; field 5 may name a chapter, whose human form is `mspec`. Holds in part; for his read. |
| 1484 | Development | Identity, §3 | §3 The data each act carries | holds |
| 1484 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1490 | Development | the frame, §3 | §3 The act | holds |
| 1497 | Development | the frame, §6 | §6 Sockets | holds |
| 1497 | Development | the frame: §6, the table of tasks | §6, the table of tasks | every number field 2 may carry is in the frame's table; the names D3 writes (`Agreements, Ending condition`; `Money, Routing`) are the table's. Holds. |
| 1503 | Development | the frame, §4 | §4 The common fields | holds |
| 1504 | Development | Money, §2 | §2 Definitions | holds |
| 1508 | Development | Agreements, 5.8.4 | 5.8.4 "What a cMIP needs" | holds |
| 1509 | Development | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1511 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1523 | Development | the frame, §6 | §6 Sockets | holds |
| 1526 | Development | Money, rule 6 | rule 6 "The payment cMIP is the rail Module's" | holds |
| 1528 | Development | the frame, §4 | §4 The common fields | holds |
| 1529 | Development | Money, §2 | §2 Definitions | holds |
| 1529 | Development | Money, §2 | §2 Definitions | holds |
| 1530 | Development | Money, §2 | §2 Definitions | holds |
| 1530 | Development | Money, rule 11 | rule 11 "Who brings a receipt in" | holds |
| 1530 | Development | Money, §2 | §2 Definitions | holds |
| 1530 | Development | Money, §2 | §2 Definitions | holds |
| 1529 | Development | Money, rule 9 (read by) | rule 9 "Checked by the rail Module's rule" | rule 9 runs the Module's rule and reads its answer; the rail's kind is read in §2 and nowhere else in Money. **Holds in part: repointed to §2 (fix 18, after the review).** |
| 1530 | Development | Money, rule 9 (read by) | rule 9 "Checked by the rail Module's rule" | rule 9 runs the Module's rule and reads its answer; what the proof binds is §2's and rule 11's. **Holds in part: repointed to §2 and rule 11 (fix 18, after the review).** |
| 1531 | Development | Agreements, 5.8.4 | 5.8.4 "What a cMIP needs" | holds |
| 1531 | Development | Agreements, 5.8.4 | 5.8.4 "What a cMIP needs" | holds |
| 1531 | Development | Agreements, 5.8.4 | 5.8.4 "What a cMIP needs" | holds |
| 1532 | Development | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1533 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1535 | Development | the frame, §3, Absent fields | §3 The act, "Absent fields" | holds |
| 1535 | Development | the frame, §3, Closed formats | §3 The act, "Closed formats" | holds |
| 1542 | Development | Money, §2 | §2 Definitions | holds |
| 1544 | Development | Envelopes, §2 | §2 Definitions | holds |
| 1553 | Development | Money, §2 | §2 Definitions | holds |
| 1553 | Development | the frame, §5 | §5 The answers | holds |
| 1555 | Development | Money, §2 | §2 Definitions | holds |
| 1557 | Development | Envelopes, §3 | §3 The data each act carries | holds |
| 1557 | Development | Identity, §3 | §3 The data each act carries | holds |
| 1557 | Development | the frame, §3, A signature inside a payload | §3 The act, "A signature inside a payload" | holds |
| 1559 | Development | Envelopes, §3 | §3 The data each act carries | holds |
| 1559 | Development | Envelopes, §5 | §5 The task | holds |
| 1563 | Development | Agreements, §2 | §2 Definitions | holds |
| 1563 | Development | Envelopes, rules 29 and 31 | rule 29 "Storage and delivery policy"; rule 31 "Adopted by opt-in" | holds |
| 1563 | Development | Identity, §2 | §2 Definitions | holds |
| 1563 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1563 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1563 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1569 | Development | the frame, §5 | §5 The answers | holds |
| 1571 | Development | Agreements | the part by name | holds |
| 1571 | Development | Envelopes, rules 26 and 29 | rule 26 "Operated by identities"; rule 29 "Storage and delivery policy" | holds |
| 1571 | Development | Identity, §2 | §2 Definitions | holds |
| 1571 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1571 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1573 | Development | the frame, §4, `refs` | §4 The common fields, "`refs`" | holds |
| 1578 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1582 | Development | Agreements, §3 | §3 The data each act carries | holds |
| 1582 | Development | the frame, §6 | §6 Sockets | holds |
| 1586 | Development | Agreements, A4 | A4 `anchoring` | holds |
| 1586 | Development | Envelopes, V1 | V1 `media` | holds |
| 1592 | Development | Agreements, §3 | §3 The data each act carries | holds |
| 1592 | Development | Envelopes, rule 30 | rule 30 "Nothing under a specification the client lacks" | holds |
| 1592 | Development | the frame, §3, Held, or not held | §3 The act, "Held, or not held" | holds |
| 1594 | Development | Envelopes, rule 30 | rule 30 "Nothing under a specification the client lacks" | holds |
| 1594 | Development | the frame, §5, not an act of that layer | §5 The answers, "not an act of that layer" | holds |
| 1596 | Development | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1600 | Development | Envelopes, rule 30 | rule 30 "Nothing under a specification the client lacks" | holds |
| 1600 | Development | the frame, §1 | §1 Purpose | holds |
| 1602 | Development | Agreements, §3 | §3 The data each act carries | holds |
| 1602 | Development | Money, §2 | §2 Definitions | holds |
| 1602 | Development | the frame, §3 | §3 The act | holds |
| 1602 | Development | the frame, §1 | §1 Purpose | holds |
| 1606 | Development | the frame, §6, The one numbering | §6 Sockets, "The one numbering" | holds |
| 1608 | Development | the frame, §6 | §6 Sockets | holds |
| 1608 | Development | the frame, §6 | §6 Sockets | holds |
| 1610 | Development | the frame, §6 | §6 Sockets | holds |
| 1610 | Development | the frame, §5 | §5 The answers | holds |
| 1610 | Development | the frame, §6 | §6 Sockets | holds |
| 1614 | Development | Identity, rule 32 | rule 32 "Keep the two keys apart, and back both up" | holds |
| 1614 | Development | Money, §2 | §2 Definitions | holds |
| 1614 | Development | Money, rule 6 | rule 6 "The payment cMIP is the rail Module's" | holds |
| 1614 | Development | the frame, §6 | §6 Sockets | holds |
| 1614 | Development | the frame, §5 | §5 The answers | holds |
| 1614 | Development | the frame, §6 | §6 Sockets | holds |
| 1618 | Development | Envelopes, rule 30 | rule 30 "Nothing under a specification the client lacks" | holds |
| 1618 | Development | Text, rule 1 | rule 1 "Every text field is canonical" | holds |
| 1618 | Development | the frame, §5 | §5 The answers | holds |
| 1618 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1620 | Development | Envelopes, rule 31 | rule 31 "Adopted by opt-in" | holds |
| 1622 | Development | Agreements, 5.5 | 5.5 (subsection) | holds |
| 1622 | Development | the frame, §1 | §1 Purpose | holds |
| 1626 | Development | Text, rule 6 | rule 6 "What you sign is what you saw" | Text's rule 6: what the person is shown before signing |
| 1626 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1632 | Development | Agreements | the part by name | holds |
| 1632 | Development | Money | the part by name | holds |
| 1632 | Development | the frame, §6 | §6 Sockets | holds |
| 1637 | Development | Money | the part by name | holds |
| 1639 | Development | the frame, §3 | §3 The act | holds |
| 1639 | Development | the frame, §5 | §5 The answers | holds |
| 1643 | Development | Agreements, §3 | §3 The data each act carries | rule 19's "Terms have no field for a specification outside them" against Agreements' 5.2.3, where `relies_on` names "a specification published as an act", and this part's own rule 15, which reads `relies_on` as evidence. **Does not hold: reworded (fix 4).** The first half, "in its sockets and nowhere else": Agreements' §3 has a power's sort be a kind's cMIP, by its act id, which is no socket (`power = [ sort: 0 / 1 / 2 / 3 / hash / layer-type, rule: socket ]`). **Does not hold: reworded (fix 19, after the review).** |
| 1643 | Development | the frame, §2, Client conformance | §2 The six layers, and the direction, "Client conformance" | holds |
| 1645 | Development | the frame, §6 | §6 Sockets | holds |
| 1649 | Development | Envelopes, rule 21 | rule 21 "Check the media against the work hash" | holds |
| 1649 | Development | the frame, §5 | §5 The answers | holds |
| 1651 | Development | the frame, §3, Order | §3 The act, "Order" | holds |
| 1659 | Development | Text, rules 7 to 13 | rule 7 "UTF-8"; rule 8 "One line break"; rule 9 "No control characters"; rule 10 "No trailing spaces or line break"; rule 11 "No noncharacters"; rule 12 "NFC"; rule 13 "Exactly, with the pinned tables" | holds |
| 1659 | Development | the frame, §3, Encoding and conventions | §3 The act, "Encoding and conventions" | holds |
| 1659 | Development | the frame, §3 and §9 | §3 (the act names its specification); §9 The fingerprints of this document | holds |
| 1662 | Development | Agreements, 5.5 | 5.5 (subsection) | holds |
| 1662 | Development | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1662 | Development | Money | the part by name | holds |
| 1662 | Development | the frame, §3 | §3 The act | holds |
| 1664 | Development | Envelopes, rule 30 | rule 30 "Nothing under a specification the client lacks" | holds |
| 1664 | Development | Identity, rule 34 | rule 34 "Acts left out or disowned are not valid" | holds |
| 1664 | Development | Money, rule 9 | rule 9 "Checked by the rail Module's rule" | holds |
| 1664 | Development | Text, rule 1 | rule 1 "Every text field is canonical" | holds |
| 1664 | Development | the frame, §2 | §2 The six layers, and the direction | holds |
| 1664 | Development | the frame, §3 and §5 | §3 Opening, Sequences, Text in an act; §5 invalid | holds |
| 1664 | Development | the frame, §4 | §4 The common fields | holds |
| 1664 | Development | the frame, §3 | §3 The act | holds |
| 1664 | Development | the frame, §5 | §5 The answers | holds |
| 1664 | Development | the frame, §6 | §6 Sockets | holds |
| 1668 | Development | the frame, §6 | §6 Sockets | holds |
| 1669 | Development | Agreements, 5.8.4 | 5.8.4 "What a cMIP needs" | holds |
| 1669 | Development | Money, §2 | §2 Definitions | holds |
| 1670 | Development | Identity, §3, `declaration` | §3, Identity's conventions, the form `declaration` | holds |
| 1670 | Development | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1670 | Development | Identity, rule 31 | rule 31 "Declarations ride on the chain key" | holds |
| 1670 | Development | Money, §3 | §3 The data each act carries | holds |
| 1677 | Development | Agreements, task 18 | task 18 "Body" | holds |
| 1678 | Development | Agreements, 5.8.4 | 5.8.4 "What a cMIP needs" | holds |
| 1680 | Development | the frame, §7 | §7 The header, and the three verbs | holds |
| 1682 | Development | Envelopes, §3 | §3 The data each act carries | holds |
| 1686 | Development | the frame, §3, No length bound | §3 The act, "No length bound" | holds |

Of 412 rows (411 before the review; the row for Money's "(rules 7 and 13)" at line 906 was added after it, having stood only in this paragraph), 399 hold whole, 6 hold in part (lines 871 and 1482; after the review, 165, 1370, 1437, and the two rule 9 citations at 1529 and 1530) and 7 do not: the frame's two leftover pointers (lines 41 and 42), Money's "(rules 7 and 13)" (line 906), Agreements' A3 clause (line 1270), Development's rule 19 (line 1643, both halves), and Agreements' "the bake's chain" (lines 1215 and 1422, one seam). All but the bake's chain are fixed; it needs a choice (S1). Every number cited exists in the chapter cited, save the frame's two old pointers. The clauses the running list asks for (Money's rules 5, 9 and 16; Envelopes' rule 29; Agreements' A3; the frame's §4 `for` and §5) are not seams of this table but placings; they are fixes 5 to 11 of `report-seams.md`, and the review's refinements of three of them fixes 12 to 14.

## The terms

Every term set in bold in one chapter and used in another. "Matches" means the use reads as the definition; where it does not, the note says how.

| term | defined (bold) | used in | matches? |
| --- | --- | --- | --- |
| act, outside, inside, signature | the frame, §3 | every part | matches |
| signer, identity | the frame, §3; Identity, §2 (genesis) | every part | matches; Identity's rule 1 gives the genesis's signer, as the frame's §4 `refs` leaves it to Identity |
| fingerprint, act id | the frame, §3 | every part | matches |
| format, closed formats, specification, type | the frame, §3 | Text (rule 14), Envelopes (§3), Money (§3), Agreements (§3), Development (rules 1, 2) | matches: each part answers "not an X act" for bytes outside its formats, as Closed formats says |
| public act, private act, content key | the frame, §3 | Envelopes (§2, §3, rules 8, 11), Money (§3), Agreements (§3), Development (§3) | matches |
| knot, anchoring, fork, hint, held | the frame, §3 | every part | matches, but fork: the frame defines it as two acts naming the same predecessor (§3; §5); Agreements' 5.12.2 (two acts that would each dissolve the agreement with no order shown; two acts of one signer each carrying `[]`, "a fork with no shared act") and Money's rule 14 ("Two invoice ends closing one invoice are a fork") use the word wider: S5, after the review. Agreements' 5.13.1 and 5.13.3 read "shown after" as the frame's; Envelopes' rule 6 and the frame's hint agree |
| anchored | the frame, §6: "An act that names an anchoring is **anchored**" | Agreements, 5.8.5: "Anchored to a record, in this part, means that the anchoring task answers that the act is in that record, at a point of it; an act that names an anchoring (the frame, §3) is not anchored to the record until the task so answers of it" | **does not match**: the frame's bold word is the pointing; Agreements' is the task's answer that the act is in the record, and says so. Correcting the use to the frame's definition would change what 5.8.5 decides. **Needs a choice (S2).** |
| sequence, running summary, empty summary, chain, root, predecessor, shown after | the frame, §3 | Identity (§2, rules 33 to 35), Text (§3), Envelopes (§3, rule 15), Agreements (5.13) | matches |
| common field, reference, root of an agreement, Text act | the frame, §4 | Money (§3), Agreements (§2), Development (§3) | matches |
| the answers (valid … disputed), as shown, as anchored, per anchoring, relied on, set aside | the frame, §5 | every part's "The answers of the frame, as this part gives them" | matches; see the third table |
| task, socket, Module, cMIP, what no cMIP may break, anchored | the frame, §6 | every part | matches, "anchored" apart (above) |
| header, template, statement, pointer, the common lines, the least form | the frame, §7 | the header tables of Envelopes, Money, Agreements, Development | matches; Development's `chain` entry may be an `mspec` where the frame writes the `mact` (line 1482, noted) |
| relay program, relay, lodges, relays, fetches | the frame, §7 | Identity (§2 Home), Envelopes (rules 26 to 29), Agreements (§2 Keeper, 5.8.1), Development (§3) | matches |
| signing key, chain key, owner, identity chain, genesis, rotation, everyday act, kept tip, disowned | Identity, §2 | Text, Envelopes, Money, Agreements, Development (each part's conventions: "an everyday act of its signer (Identity, §2)") | matches |
| home, operator, address hint, self-hosted, home receipt, home rule | Identity, §2 | the frame (§7), Envelopes (§2, rule 26), Development (§3) | matches |
| route, outbox route, inbox route | Identity, §2 | Envelopes (rules 11, 26, 29, commentary), Money (rule 17) | matches |
| declaration, declarations slot, end, transfer | Identity, §2, §3 | Money (§2 Vault, §3), Agreements (5.5.5 commentary), Development (§5, rule 27) | matches |
| text field, canonical text, text, text format, plain text, bidirectional controls | Text, §2 | the frame (§3), Envelopes (rule 5), Development (rule 26) | matches |
| envelope, media, media type, work, work hash, bake, baker, bare bake, locked media, public media, key delivery, encryption key, counting encryption key, bare key, sealed container, container key, capsule, recipient | Envelopes, §2 | the frame (§3, §4, §7), Identity (rules 13, 17), Money (§1, rule 2), Agreements (§2, 5.13.4), Development (§3, rule 22) | matches; "bare bake" as Money's rule 2 reads it (the lead's withdrawn finding, confirmed: both say a bake has no pointer of its own) |
| "the bake's chain" | nowhere: not bold in any chapter | Agreements, `bake_at` (§3) and 5.13.4: "the act of that bake's chain they relied on (Envelopes)" | **no definition**: Envelopes defines no chain of a bake and says it defines no act for holding from the baker (§6). **Needs a choice (S1).** |
| payee, payer, rail, rail Module, purpose, request rail, push rail, proof, payment cMIP, the rail's four words, payment, unit, amount, entry, payee pointer, flow, vault, two pots, routing declaration, custody declaration, invoice, receipt, invoice end, closes, closed, refund route, trusted party | Money, §2 | the frame (§5, §6), Identity (rule 13), Agreements (§2, §3, 5.9, 5.12.10, task 18), Development (§2, §3, Kinds, rules 5, 9, 15) | matches; Development's "a request rail Module whose field 13 lacks the payee or the purpose" is outside the format, and so "no specification" as Money's §2 says |
| agreement, Terms, Statement, party, role, spot, known party, unknown party, filling, holder, author, assent, counter signature, completion, power, delegate, mandate, ending condition, obligation, closing pointer, keeper, keepers' socket, at the keepers, record, unanchored, line, tip, branch, set aside, attempt, resolve, contest, reliance, rests on, settlement | Agreements, §2 | the frame (§3 Fork, §4 `for`, §5, §6, §7), Envelopes (rule 26), Money (M3, rules 4, 8, 13), Development (§3, rules 12, 15, 19) | matches; the frame's §4 stated cost and Agreements' 5.6.3 say the mandate alike |
| specification act, kind of a specification, creator, adoption, adopts, verification rule, machine, relay question, successor | Development, §2 | the frame (§6, §9), Envelopes (rules 30, 31: "adopted"), Money (§2 unit) | matches; Envelopes' rule 31 uses "adopted" and "implements" as Development's §2 defines adoption, by implementing; the frame's §5 ties "not held", "not implemented" and "not adopted" only now (fix 9) |

## The answer words

Where one chapter hands an answer to another, or gives an answer of another's thing.

| the handing line | what it says | what the other chapter says | the same? |
| --- | --- | --- | --- |
| Envelopes, rule 15, rule 24, the answers; Money, rule 1, the answers; Development, rule 3, the answers: "not valid as Identity says (Identity, rule 34)" | an act a rotation left out or disowned is not valid | Identity, rule 34: "A verifier MUST answer not valid for an act left out or disowned, naming the rotation … what rests on such an act is the business of the layer the resting act belongs to" | the same |
| Money, rule 5: a receipt whose `paid` names a pointer a rotation left out or disowned: "this part states both and no more: it neither counts the receipt toward anything nor answers not valid for the disowning … what rests on it under an agreement is Agreements'" | two facts, no answer of Money's | Agreements, 5.12.10: such a pointer, where a receipt a Statement names was paid to it and another party's act rests on it, is disputed; "Identity's answer, not valid, stands beside it"; the frame, §5: disputed is Agreements' only | the same: each layer's own answer, as the ledger of 11 December has it ("MOR stops at what it can compute"); the lean of one clause in Identity's rule 34 is his to read (the running list) |
| Money, rule 15; the frame, §5: settled and not settled are Money's, of an invoice, as shown | computed from invoice, receipt and invoice end | Agreements, 5.9.1 and task 18: "whether that receipt settles an invoice is Money's answer (Money, rule 15)" | the same |
| Money, rule 11, rule 12; Agreements, task 18: "the payer is the identity the invoice names in `to` (Money, rule 11)" | the payer is the invoice's `to`; no `to`, no payer | Money, §2 and rule 12 say it; rule 11 says whose receipt is the payer's by it | the same |
| Money, rule 13; Agreements, 5.13.2: the tie is knots alone, receipt `answers` invoice, invoice `serves` the act, the act names its Terms | | both say it in the same words | the same |
| Money, rule 4; Agreements, 5.1.2, closing paragraph: an agreement as payee | "the core specifies no single way"; who writes an agreement's first pointer and what resolves a fork of them are Agreements' | Agreements: "Where money owed to an agreement lands is what its Terms and their cMIPs say, through the acts made for it; the core specifies no single way, and Money reads an agreement as payee through those acts (Money, rule 4)" | the same |
| Money, rule 9: the rail Module's valid, invalid, pending, unknown | the Module's words, kept apart; pending and unknown read as unchecked; invalid: "the receipt counts for nothing, the answer word for it this part's least (open: the lead)" | the frame, §5: "What a Module computes in its own words (a rail's valid, invalid, pending and unknown among them) is the Module's … the core's answer on it is given in the words of this list" | the same, but Money gave no word of the list for the Module's invalid: the running list's clause is placed (fix 7) |
| the frame, §4 `text`: an act of the four layers whose fields reach no Text act is not valid; through an act not held, unchecked | | Envelopes' conventions, Money's route, Agreements' route and 5.2.4, Development's route: each says not valid for a held act of the wrong kind on the route, unchecked for one not held | the same |
| the frame, §3 Text in an act; §5 invalid: a text string of the inside that is not canonical makes the act invalid | | Text, rules 1 and 13: "the answer … is the frame's"; Envelopes, rule 5: "invalid, as the frame says"; Development, rule 10 and the answers: "invalid" | the same |
| the frame, §5 not an act of that layer, "said as the frame says" | with the layer's name, or the cMIP's | Development, rule 2; Text, rule 14; Envelopes, §3; Money, §3; Agreements, §3 | the same |
| the frame, §4 `for`: "Whether it counts there is Agreements' answer, valid or not valid (§5), by the power that agreement's own Terms give and by no other act. The layer the act belongs to answers only shown" | | Agreements, 5.1.2 and 5.6.1(b): valid naming the power's cMIP, or not valid; and beside the power, the Terms complete and not dissolved (5.4.1, 5.5), the signer a known party, the act anchored where the Terms name a record (5.8.5); Money, rule 4, Envelopes' and Development's answers: shown, naming the agreement | the same on the two words and on shown; "by no other act" reads wider than Agreements' rules, which have the completion, the dissolution and the record decide too: the running list's clause is placed (fix 8) |
| the frame, §2: "Development is read by every layer, and gives no verdict on another layer's act"; §6: "MUST ignore any answer or act it gives for a task it did not declare" | Development gives no verdict on another layer's act; an undeclared task's answer is ignored | Development, rule 8 and its answers: "A cMIP named in a socket of a task it does not declare fills that socket with nothing … where the verifier holds the cMIP, the act that so names it is invalid, naming the cMIP and the task"; Development's "Invalid: … an act naming in a socket a held cMIP that does not declare the socket's task (rule 8)" | **not the same**: the frame ignores the answer and gives Development no verdict on another layer's act; Development's rule 8 answers invalid of the act of any layer that so names a cMIP. **Needs a choice (S3).** |
| the frame, §5 unchecked: "A verifier that lacks a cMIP an act names MUST answer unchecked for every question that cMIP answers" | | Text, rule 4 and task 4: "A text format a verifier does not hold is lacking for no rule of this part, and makes nothing unchecked"; Envelopes, rule 32: "Not written here: Text states it (Text, rules 3 and 4; the frame, §5, unchecked)" | **not quite the same**: Text has task 4's question answered by no verifier, so a lacked format leaves nothing unchecked; the frame's sentence is written for every cMIP. Envelopes reads them as one. **Needs a choice (S4), the smallest of the four.** |
| the frame, §5 disputed: "so is a dissolution where an obligation it would end is disputed" | | Agreements, 5.5.3: "whether the agreement is dissolved is disputed, as shown" | the same |
| the frame, §7: acts of Envelopes, Money, Agreements and Development carry header lines, the encryption key excepted; Identity and Text carry none | | Envelopes, type 4 and the header table; Identity, §3; Text, §3 | the same |
| the frame, §6: task 6 through the rail Module a receipt names, whose field 5 names the payment cMIP | | Money, rule 6; Development, field 5 and Kinds | the same |
| Development, field 14; Agreements, 5.8.4 | a need from field 14 the Terms do not supply makes the Terms invalid; a need that depends on the parameters is read where the socket is | Agreements, 5.8.4: the Terms invalid, naming the need and the cMIP; the kind's answer not shown where a Statement's cMIP needs what the Terms do not supply | the same; the running list's "not Agreements' invalid" is gone from Development |
| Identity, rule 12: "delivery is the signer's interest (Envelopes)"; Envelopes, rule 29: "delivery is the signer's interest, as Identity says of every act" | | each names the other as the source | the same thing said twice; the attribution runs in a circle, for his read, not a seam that fails |
| Identity, §3: two Identity acts naming one act in `objects` "are a fork of that chain as Envelopes reads it, which Identity reads as normal and on which nothing of Identity turns" | | Envelopes, rule 15: "this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to" | the same |
| Envelopes, rule 8: which acts of Identity are public is Identity's (rule 17) | | Identity, rule 17: links may be private; every other act of Identity is public | the same |
| Development, rule 10: "unchecked for every question that specification answers, and for no other" | | the frame, §5: "for every question that cMIP answers"; Envelopes, rule 30: "and for no other" | the same: rule 10 follows the frame's words; nothing differs (the running list's item, checked) |

## Seams that need a choice

Two chapters decide differently, and no ledger entry settles which. Both texts, and the entry that bears, if any. Nothing changed.

- **S1. The bake's chain.** Agreements, `bake_at` (§3, Terms): "the act of that bake's chain these Terms relied on (rule 5.13.4). Terms that name the bake itself name it in both fields. What follows from the act it names is Envelopes'." and 5.13.4: "Terms that name a bake name in `bake_at` the act of that bake's chain they relied on (Envelopes): a knot to the bake's chain … where `bake_at` names an act of the bake's chain that earlier Terms, holding from the baker, name in turn, followed back act by act to the bake". Envelopes, §3: "this part defines no chain named in `objects`"; rule 24: "a later bake of the same work by the same signer or another is another bake"; §6, Holding from the baker: "Whether an agreement about a work holds from its baker is read by Agreements; this part defines no act for it." No chapter defines a chain that begins at a bake. Bears: the Envelopes report's question 13, set apart for him, no lean ("Whether the chain is written into Envelopes as an act, kept as a sentence Agreements reads, or moved"); the ledger's "The same work, baked again" (his: "a client can chose to rank based on knots even if anchoring is absent").
- **S2. "Anchored".** The frame, §6: "An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)." Agreements, 5.8.5: "Anchored to a record, in this part, means that the anchoring task answers that the act is in that record, at a point of it; an act that names an anchoring (the frame, §3) is not anchored to the record until the task so answers of it." The frame's bold word is the act's pointing; Agreements' is the task's answer on the record, and Agreements says it defines it so "in this part". Bears: the ledger of 17 December ("Anchoring is pointing an act via its anchoring socket to an external record."; "any act can be anchored (common frame) but only agreements reads it"); his reading of 14 December, items 16 and 17 (an act under Terms that name an anchoring counts "only once that act is anchored to it"); the frame's own §9 and Agreements' §6, both open on how an act is anchored and how the proof is held. The frame's own §5, not shown, reads "an act not yet anchored" in Agreements' sense (noted by the review).
- **S3. Development's rule 8 against the frame's direction.** The frame, §2: "Development is read by every layer, and gives no verdict on another layer's act"; §6: "A verifier MUST count a cMIP only for the tasks it declares, and MUST ignore any answer or act it gives for a task it did not declare." Development, rule 8: "A cMIP named in a socket of a task it does not declare fills that socket with nothing, and a verifier MUST ignore any answer it gives for it (the frame, §6): where the verifier holds the cMIP, the act that so names it is invalid, naming the cMIP and the task, since no act the verifier does not hold could make the cMIP declare it (the frame, §5); where it does not hold the cMIP, unchecked." and its answers: "Invalid: … an act naming in a socket a held cMIP that does not declare the socket's task (rule 8)". The act so named is an act of another layer; the frame has Development give it no verdict and has the verifier ignore the answer. Development's own §1 says the same direction ("Development gives no verdict on another layer's act, and every layer reads it (the frame, §2)"), so the part is at odds with its own rule 8 (noted by the review). Bears: no entry found; the frame's report says task declaration is Development's and the frame carries its half.
- **S4. A lacked text format.** The frame, §5, unchecked: "A verifier that lacks a cMIP an act names MUST answer unchecked for every question that cMIP answers; it has no other way to the result." Text, rule 4: "A text format a verifier does not hold is lacking for no rule of this part, and makes nothing unchecked", and task 4: "a format a verifier lacks makes nothing unchecked (rule 4)". Text's ground: task 4's question, how the text is shown, is answered by no verifier, and the Text act's answer does not rest on it. Envelopes' rule 32 cites the two as one. Bears: the Text report's question 2, the lead's lean ("read together, task 4 asks nothing a verifier answers, so a lacked format leaves nothing unchecked; one clause saying so belongs in whichever text the lead chooses"), not placed by any pass.
- **S5. "Fork" (after the review).** The frame, §3: "**Fork**: two acts naming the same predecessor, neither replacing the other"; §5: "fork: two held acts of one chain name the same predecessor (§3, Fork)". Agreements, 5.12.2: "two acts of one signer within one agreement that each carry `[]` are a fork with no shared act" and, of the dissolution, "two acts that would each dissolve the agreement, between which no order is shown, or each of which is shown after the other"; Money, rule 14: "Two invoice ends closing one invoice are a fork". Neither shares a predecessor. Correcting the use to the frame's definition would change what 5.12.2 and rule 14 decide; the frame says "What a fork means for the acts of a layer, and what resolves it, is that layer's part", which leaves the meaning to the layer but not the word. Bears: no entry found.

## Counts

| | |
| --- | --- |
| citations checked | 412 (411 before the review) |
| landing, subject held | 405 (6 in part, after the review) |
| not landing or not holding | 7 rows, 6 seams (lines 1215 and 1422 are one) |
| repointed | 7 (the frame's lines 41, 42 and 165; Agreements' 1370 and 1437; Development's 1529 and 1530) |
| reworded | 4 places (Money, §1; Envelopes, rule 29; Agreements, A3; Development, rule 19, both halves) |
| terms checked | 26 groups, about 120 terms |
| terms corrected | 0 (two need a choice, S2 and S5; one has no definition, S1) |
| answer words checked | 23 |
| the same | 20; 3 need a choice (S2 counted under terms, S3, S4) |
| clauses placed, as the running list asks | 6: Money's rules 5, 9 and 16; the frame's §4 `for`; the frame's §5; Agreements' A3 (the drop); and Envelopes' rule 29 (the reword): 7 with it |
| checked and unchanged | Development's rule 10 (already the frame's words) |
