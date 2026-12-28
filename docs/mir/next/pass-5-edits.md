# Pass S5, the edits of part A and the prose consequences of part B

*The scribe's, 28 December. Base: `docs/mir/next/MIR.md` at sha256 `1e13fa7b…` (1,989 lines, `origin/main`). Each entry names one base line (`Line: N`, the base's numbering), the line as it stands there (Old) and the line as this pass leaves it (New), both whole; `removed` means the line goes. Rule and section numbers in New are the base's: the renumbering of part B maps them afterwards, with every other citation (`concordance.md`). Where two entries name one line, the second's Old is the first's New. The guard, `check-mechanics.py`, applies these entries to the base in this order and proves that nothing else changed but the renumbering.*

# A.1 The bare-§N convention, enforced

## E1 · item A.1 · edited · Identity, §7, the lead-in

Line: 700

Old:
~~~
The answers of the frame (§5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~

## E2 · item A.1 · edited · Text, §7, the lead-in

Line: 818

Old:
~~~
The answers of the frame (§5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~

## E3 · item A.1 · edited · Envelopes, §7, the lead-in

Line: 1012

Old:
~~~
The answers of the frame (§5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~

## E4 · item A.1 · edited · Money, §7, the lead-in

Line: 1216

Old:
~~~
The answers of the frame (§5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~

## E5 · item A.1 · edited · Agreements, §7, the lead-in

Line: 1639

Old:
~~~
The answers of the frame (§5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~

## E6 · item A.1 · edited · Development, §7, the lead-in

Line: 1944

Old:
~~~
The answers of the frame (§5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~

## E7 · item A.1 · edited · Text, §4, rule 1

Line: 770

Old:
~~~
Rule 1. Every text field is canonical. A verifier MUST check, when it opens an act (the frame, §3, Opening), every text string of the inside against rules 7 to 12, a map's key and a tag's content included, in the order rule 13 gives and as the bytes stand; it MUST NOT normalize, trim or otherwise change a text string before checking it, nor instead of checking it. The answer for an act that carries a text string that is not canonical is the frame's (§3, Text in an act). The outside of an act carries no text string.
~~~
New:
~~~
Rule 1. Every text field is canonical. A verifier MUST check, when it opens an act (the frame, §3, Opening), every text string of the inside against rules 7 to 12, a map's key and a tag's content included, in the order rule 13 gives and as the bytes stand; it MUST NOT normalize, trim or otherwise change a text string before checking it, nor instead of checking it. The answer for an act that carries a text string that is not canonical is the frame's (the frame, §3, Text in an act). The outside of an act carries no text string.
~~~

## E8 · item A.1 · edited · Text, §6, Bounds

Line: 814

Old:
~~~
- **Length bounds.** This part sets no bound on the length of a text or on the number of its lines; the frame sets none on an act (§3, No length bound), and what a home or a relay sets is its own.
~~~
New:
~~~
- **Length bounds.** This part sets no bound on the length of a text or on the number of its lines; the frame sets none on an act (the frame, §3, No length bound), and what a home or a relay sets is its own.
~~~

## E9 · item A.1 · edited · Envelopes, §6, Bounds

Line: 1008

Old:
~~~
- **Bounds.** This part sets no bound on the size of a work, on the length of locked media, or on the number of recipients of a container; the frame sets none on an act (§3, No length bound), and what a home or a relay sets is its own.
~~~
New:
~~~
- **Bounds.** This part sets no bound on the size of a work, on the length of locked media, or on the number of recipients of a container; the frame sets none on an act (the frame, §3, No length bound), and what a home or a relay sets is its own.
~~~

## E10 · item A.1 · edited · Money, §6, Bounds

Line: 1212

Old:
~~~
- **No bound.** This part sets no bound on an amount's value beyond `uint`, on the number of a pointer's rails or a vault's entries, or on the length of a proof; the frame sets none on an act (§3, No length bound), and what a rail Module or a relay sets is its own.
~~~
New:
~~~
- **No bound.** This part sets no bound on an amount's value beyond `uint`, on the number of a pointer's rails or a vault's entries, or on the length of a proof; the frame sets none on an act (the frame, §3, No length bound), and what a rail Module or a relay sets is its own.
~~~

## E11 · item A.1 · edited · Agreements, §6, Bounds

Line: 1635

Old:
~~~
- **No bound of this part.** This part sets no bound on the number of parties, powers, keepers or entries of a list, or on the length of a socket's parameters or of `content`; the frame sets none on an act (§3, No length bound), and what a keeper sets is its own.
~~~
New:
~~~
- **No bound of this part.** This part sets no bound on the number of parties, powers, keepers or entries of a list, or on the length of a socket's parameters or of `content`; the frame sets none on an act (the frame, §3, No length bound), and what a keeper sets is its own.
~~~

## E12 · item A.1 · edited · Text, §8, The header in a text

Line: 833

Old:
~~~
- **The header in a text.** Where a text is the human form of other acts, their header stands at its head, as the frame gives it (§7). The header is part of the text: canonical text like the rest, and read by no verifier.
~~~
New:
~~~
- **The header in a text.** Where a text is the human form of other acts, their header stands at its head, as the frame gives it (the frame, §7). The header is part of the text: canonical text like the rest, and read by no verifier.
~~~

## E13 · item A.1 · edited · Envelopes, §2, Locked media

Line: 848

Old:
~~~
- **Locked media**: a work locked with its own content key and the bake's nonce, by the lock the frame gives (the frame, §3, The shape of an act; §9): the ciphertext followed by its 16-byte tag. The locked media is what a client fetches; it is not part of the bake, and no act carries it. Media is **public media** where the bake carries its content key at field 5; where it does not, the media's key is delivered apart (rule 11).
~~~
New:
~~~
- **Locked media**: a work locked with its own content key and the bake's nonce, by the lock the frame gives (the frame, §3, The shape of an act; the frame, §9): the ciphertext followed by its 16-byte tag. The locked media is what a client fetches; it is not part of the bake, and no act carries it. Media is **public media** where the bake carries its content key at field 5; where it does not, the media's key is delivered apart (rule 11).
~~~

## E14 · item A.1 · edited · Envelopes, §3, Type 2, Sealed container

Line: 868

Old:
~~~
- **Opening a container.** A recipient opens a container in this order: it finds its capsule, the one at its own position in `to`, or the one capsule where `to` is empty and it holds the bare key; it decapsulates the capsule's ciphertext with its private key; it computes the wrap key and unlocks the wrapped container key with it and the zero nonce; it unlocks the contents with the container key and the nonce; it decodes the contents, and the inner act, by their forms; it opens the inner act as the frame says (§3, Opening), with the key carried where the inner act is private, and with the act's own content key where it is public, a key carried for a public act being a failure; it checks the addressing: an inner act delivered to an identity names that identity in its own `to`, and an inner act delivered to a bare key carries no `to`. A step that fails ends the opening (rule 12). The inner act, once delivered, is checked as any act is, its signature and its place in its signer's sequence included.
~~~
New:
~~~
- **Opening a container.** A recipient opens a container in this order: it finds its capsule, the one at its own position in `to`, or the one capsule where `to` is empty and it holds the bare key; it decapsulates the capsule's ciphertext with its private key; it computes the wrap key and unlocks the wrapped container key with it and the zero nonce; it unlocks the contents with the container key and the nonce; it decodes the contents, and the inner act, by their forms; it opens the inner act as the frame says (the frame, §3, Opening), with the key carried where the inner act is private, and with the act's own content key where it is public, a key carried for a public act being a failure; it checks the addressing: an inner act delivered to an identity names that identity in its own `to`, and an inner act delivered to a bare key carries no `to`. A step that fails ends the opening (rule 12). The inner act, once delivered, is checked as any act is, its signature and its place in its signer's sequence included.
~~~

## E15 · item A.1 · edited · Envelopes, §4, rule 30

Line: 986

Old:
~~~
Rule 30. Nothing under a specification the client lacks. A verifier that does not implement a specification an act names, in its `spec` or in a socket, MUST answer unchecked for every question that specification answers, and for no other: it runs the checks it can run from the bytes first, and an act those checks find invalid is invalid, whatever it names. In this part: a media type the verifier does not implement makes the reading of the media unchecked and nothing else, the bake being checked by rules 21 and 22 all the same; a key under a key-exchange scheme the client does not implement is used for nothing, a container is not sealed to it by that client, and a capsule made to it does not open for that client (rule 12). An act that names as its specification an act that is no specification is unchecked to every verifier, naming that act. A later format is a new specification with a new name, as Development says; an act under it is unchecked to a client that has not adopted it, never invalid. A client that meets an act of a layer it does not implement does as the frame says (§2, Client conformance).
~~~
New:
~~~
Rule 30. Nothing under a specification the client lacks. A verifier that does not implement a specification an act names, in its `spec` or in a socket, MUST answer unchecked for every question that specification answers, and for no other: it runs the checks it can run from the bytes first, and an act those checks find invalid is invalid, whatever it names. In this part: a media type the verifier does not implement makes the reading of the media unchecked and nothing else, the bake being checked by rules 21 and 22 all the same; a key under a key-exchange scheme the client does not implement is used for nothing, a container is not sealed to it by that client, and a capsule made to it does not open for that client (rule 12). An act that names as its specification an act that is no specification is unchecked to every verifier, naming that act. A later format is a new specification with a new name, as Development says; an act under it is unchecked to a client that has not adopted it, never invalid. A client that meets an act of a layer it does not implement does as the frame says (the frame, §2, Client conformance).
~~~

## E16 · item A.1 · edited · Money, §1

Line: 1057

Old:
~~~
Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (§2 and rule 31), which key signs what (rule 7), what a stolen signing key reaches (rule 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (§3 to §7); of Envelopes, the bare bake (§2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).
~~~
New:
~~~
Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (Identity, §2 and rule 31), which key signs what (rule 7), what a stolen signing key reaches (rule 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (§3 to §7); of Envelopes, the bare bake (§2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).
~~~

## E17 · item A.1 · edited · Money, §1

Line: 1057

Old:
~~~
Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (Identity, §2 and rule 31), which key signs what (rule 7), what a stolen signing key reaches (rule 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (§3 to §7); of Envelopes, the bare bake (§2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).
~~~
New:
~~~
Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (Identity, §2 and rule 31), which key signs what (rule 7), what a stolen signing key reaches (rule 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (the frame, §3 to §7); of Envelopes, the bare bake (§2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).
~~~

## E18 · item A.1 · edited · Money, §1

Line: 1057

Old:
~~~
Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (Identity, §2 and rule 31), which key signs what (rule 7), what a stolen signing key reaches (rule 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (the frame, §3 to §7); of Envelopes, the bare bake (§2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).
~~~
New:
~~~
Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads the declarations (Identity, §2 and rule 31), which key signs what (rule 7), what a stolen signing key reaches (rule 13) and what a rotation keeps, leaves out or disowns (rules 33 and 34); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (the frame, §3 to §7); of Envelopes, the bare bake (Envelopes, §2) and the sealing of a private act (rule 11); of Text, the act every act reaches; of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).
~~~

## E19 · item A.1 · edited · Money, §2, the answers bullet

Line: 1077

Old:
~~~
- Settled and not settled are the frame's answers of an invoice (§5); rule 15 says when each is given.
~~~
New:
~~~
- Settled and not settled are the frame's answers of an invoice (the frame, §5); rule 15 says when each is given.
~~~

## E20 · item A.1 · edited · Agreements, §1

Line: 1278

Old:
~~~
Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 33, 34 and 35), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (§2), the identity of a relay (rule 26) and the sealing of a private act (rule 11); of Money, the form of an amount (§3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (§3 to §7); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4). No rule of this part needs a particular server, platform or software author to remain for an agreement to be left.
~~~
New:
~~~
Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 33, 34 and 35), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (Envelopes, §2), the identity of a relay (rule 26) and the sealing of a private act (rule 11); of Money, the form of an amount (§3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (§3 to §7); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4). No rule of this part needs a particular server, platform or software author to remain for an agreement to be left.
~~~

## E21 · item A.1 · edited · Agreements, §1

Line: 1278

Old:
~~~
Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 33, 34 and 35), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (Envelopes, §2), the identity of a relay (rule 26) and the sealing of a private act (rule 11); of Money, the form of an amount (§3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (§3 to §7); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4). No rule of this part needs a particular server, platform or software author to remain for an agreement to be left.
~~~
New:
~~~
Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 33, 34 and 35), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (Envelopes, §2), the identity of a relay (rule 26) and the sealing of a private act (rule 11); of Money, the form of an amount (Money, §3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (§3 to §7); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4). No rule of this part needs a particular server, platform or software author to remain for an agreement to be left.
~~~

## E22 · item A.1 · edited · Agreements, §1

Line: 1278

Old:
~~~
Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 33, 34 and 35), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (Envelopes, §2), the identity of a relay (rule 26) and the sealing of a private act (rule 11); of Money, the form of an amount (Money, §3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (§3 to §7); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4). No rule of this part needs a particular server, platform or software author to remain for an agreement to be left.
~~~
New:
~~~
Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 33, 34 and 35), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (Envelopes, §2), the identity of a relay (rule 26) and the sealing of a private act (rule 11); of Money, the form of an amount (Money, §3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (the frame, §3 to §7); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4). No rule of this part needs a particular server, platform or software author to remain for an agreement to be left.
~~~

## E23 · item A.1 · edited · Agreements, §2, the answers bullets

Line: 1291

Old:
~~~
- **Ending condition**: the socket of task 21, by which the Terms say what dissolves the agreement; dissolved and not dissolved are the frame's answers of an agreement (§5), given as rule 5.5 says.
~~~
New:
~~~
- **Ending condition**: the socket of task 21, by which the Terms say what dissolves the agreement; dissolved and not dissolved are the frame's answers of an agreement (the frame, §5), given as rule 5.5 says.
~~~

## E24 · item A.1 · edited · Agreements, §2, the answers bullets

Line: 1292

Old:
~~~
- **Obligation**: what the body's cMIP (task 18) reads in the words as owed under the Terms, to a party or to a filling; met and not met are the frame's answers of an obligation (§5), given as that cMIP answers and rule 5.5.3 reads.
~~~
New:
~~~
- **Obligation**: what the body's cMIP (task 18) reads in the words as owed under the Terms, to a party or to a filling; met and not met are the frame's answers of an obligation (the frame, §5), given as that cMIP answers and rule 5.5.3 reads.
~~~

## E25 · item A.1 · edited · Agreements, §2, the answers bullets

Line: 1301

Old:
~~~
- Disputed is the frame's answer (§5); rule 5.12.10 says of which acts. As anchored, per anchoring and relied on, set aside are the frame's qualifiers; rules 5.8.5 and 5.12.6 say when each is given.
~~~
New:
~~~
- Disputed is the frame's answer (the frame, §5); rule 5.12.10 says of which acts. As anchored, per anchoring and relied on, set aside are the frame's qualifiers; rules 5.8.5 and 5.12.6 say when each is given.
~~~

## E26 · item A.1 · edited · Agreements, §3, The route to a text

Line: 1310

Old:
~~~
- **This part's route to a text** (the frame, §4). Terms reach their Text act by `body`: the Text act that carries the words. A Statement reaches it through the Terms its `terms` names. Terms whose `body` names a held act that is no Text act, and a Statement whose `terms` names a held act that is no Terms act, reach none and are not valid, as the frame says (§4; rules 5.2.2 and 5.2.4); where the act named is not held, the route is unchecked, as the frame says.
~~~
New:
~~~
- **This part's route to a text** (the frame, §4). Terms reach their Text act by `body`: the Text act that carries the words. A Statement reaches it through the Terms its `terms` names. Terms whose `body` names a held act that is no Text act, and a Statement whose `terms` names a held act that is no Terms act, reach none and are not valid, as the frame says (the frame, §4; rules 5.2.2 and 5.2.4); where the act named is not held, the route is unchecked, as the frame says.
~~~

## E27 · item A.1 · edited · Agreements, §3, Invalid, of this part

Line: 1446

Old:
~~~
- **Invalid, of this part**: a cMIP in a socket of Terms, or the words, named by anything but a fingerprint (rule 5.2.1); a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` (rule 5.2.6); a role with no spot socket (rule 5.10.1); Terms carrying no `for` whose signer is not among the parties they name as signers, and a position in `authors` that names no party, or one not named as a signer (rule 5.3.1); Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement (rule 5.7.1); Terms that do not supply what a cMIP they name declares it needs (rule 5.8.4), a condition on a record the Terms do not name among them (rule 5.8.6); a `role` that names no position of the Terms' `parties`, or one that is no role (rule 5.10.2); and whatever the frame makes invalid of any act (§3 and §5). One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further. An act whose route reaches no Text act is not valid, as the frame says (§4).
~~~
New:
~~~
- **Invalid, of this part**: a cMIP in a socket of Terms, or the words, named by anything but a fingerprint (rule 5.2.1); a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` (rule 5.2.6); a role with no spot socket (rule 5.10.1); Terms carrying no `for` whose signer is not among the parties they name as signers, and a position in `authors` that names no party, or one not named as a signer (rule 5.3.1); Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement (rule 5.7.1); Terms that do not supply what a cMIP they name declares it needs (rule 5.8.4), a condition on a record the Terms do not name among them (rule 5.8.6); a `role` that names no position of the Terms' `parties`, or one that is no role (rule 5.10.2); and whatever the frame makes invalid of any act (the frame, §3 and §5). One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further. An act whose route reaches no Text act is not valid, as the frame says (§4).
~~~

## E28 · item A.1 · edited · Agreements, §3, Invalid, of this part

Line: 1446

Old:
~~~
- **Invalid, of this part**: a cMIP in a socket of Terms, or the words, named by anything but a fingerprint (rule 5.2.1); a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` (rule 5.2.6); a role with no spot socket (rule 5.10.1); Terms carrying no `for` whose signer is not among the parties they name as signers, and a position in `authors` that names no party, or one not named as a signer (rule 5.3.1); Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement (rule 5.7.1); Terms that do not supply what a cMIP they name declares it needs (rule 5.8.4), a condition on a record the Terms do not name among them (rule 5.8.6); a `role` that names no position of the Terms' `parties`, or one that is no role (rule 5.10.2); and whatever the frame makes invalid of any act (the frame, §3 and §5). One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further. An act whose route reaches no Text act is not valid, as the frame says (§4).
~~~
New:
~~~
- **Invalid, of this part**: a cMIP in a socket of Terms, or the words, named by anything but a fingerprint (rule 5.2.1); a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` (rule 5.2.6); a role with no spot socket (rule 5.10.1); Terms carrying no `for` whose signer is not among the parties they name as signers, and a position in `authors` that names no party, or one not named as a signer (rule 5.3.1); Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement (rule 5.7.1); Terms that do not supply what a cMIP they name declares it needs (rule 5.8.4), a condition on a record the Terms do not name among them (rule 5.8.6); a `role` that names no position of the Terms' `parties`, or one that is no role (rule 5.10.2); and whatever the frame makes invalid of any act (the frame, §3 and §5). One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further. An act whose route reaches no Text act is not valid, as the frame says (the frame, §4).
~~~

## E29 · item A.1 · edited · Agreements, §3, the table of faults, row 8

Line: 1457

Old:
~~~
| 8 | whatever the frame makes invalid of any act | §3 and §5 |
~~~
New:
~~~
| 8 | whatever the frame makes invalid of any act | the frame, §3 and §5 |
~~~

## E30 · item A.1 · edited · Agreements, §4, 5.13.3

Line: 1553

Old:
~~~
5.13.3. Act B after act A. This part has one reading of "shown after", the frame's (§3, Order): B is shown after A where the verifier holds a path of knots from B back to A. A verifier answers from knots, and from the record where the Terms name one, these questions and no other: whether a counter signature is shown after the assents that complete the Terms (rule 5.4.5); whether an act made for the agreement is shown after the act at which the dissolution stands (rule 5.6.4); which of two acts that would dissolve the agreement is first (rule 5.5.5); whether a fork of a line is after the acts that meet the ending condition (rule 5.12.3); where a payment stands among the agreement's acts (rule 5.9.1); and the order of a signer's own line (rule 5.7.1). An anchoring does not place one act after another: the record orders the acts anchored to it (rule 5.5.5), and knots do the rest. Where neither knots nor the record show an order, the answer is not shown, or fork where rule 5.12.2 says so; a verifier MUST NOT order two acts by a keeper's word, by the position of either in its signer's sequence, or by any record the Terms do not name. Where whether two acts are a fork, or which came first, rests on an act the verifier does not hold, the answer is unchecked (the frame, §3, Held, or not held), and so is everything that rests on it: a missing act never makes a fork, and never resolves one.
~~~
New:
~~~
5.13.3. Act B after act A. This part has one reading of "shown after", the frame's (the frame, §3, Order): B is shown after A where the verifier holds a path of knots from B back to A. A verifier answers from knots, and from the record where the Terms name one, these questions and no other: whether a counter signature is shown after the assents that complete the Terms (rule 5.4.5); whether an act made for the agreement is shown after the act at which the dissolution stands (rule 5.6.4); which of two acts that would dissolve the agreement is first (rule 5.5.5); whether a fork of a line is after the acts that meet the ending condition (rule 5.12.3); where a payment stands among the agreement's acts (rule 5.9.1); and the order of a signer's own line (rule 5.7.1). An anchoring does not place one act after another: the record orders the acts anchored to it (rule 5.5.5), and knots do the rest. Where neither knots nor the record show an order, the answer is not shown, or fork where rule 5.12.2 says so; a verifier MUST NOT order two acts by a keeper's word, by the position of either in its signer's sequence, or by any record the Terms do not name. Where whether two acts are a fork, or which came first, rests on an act the verifier does not hold, the answer is unchecked (the frame, §3, Held, or not held), and so is everything that rests on it: a missing act never makes a fork, and never resolves one.
~~~

## E31 · item A.1 · edited · Development, §3, the signature scheme kind

Line: 1825

Old:
~~~
A signature scheme (kind 5) is a specification of a scheme for a signature inside a payload, as a cMIP or an agreement defines one (the frame, §3, A signature inside a payload; §9), named by its act id. It names no scheme of an identity's key: the signing key and the chain key are of the founding schemes Identity gives, and a `scheme` that is a hash in an act's signature or a chain key commitment is invalid (Identity, §3). Its words MUST state: its public key's encoding and length; its signature's encoding and length; how a signature is verified over what the cMIP or the agreement that names the scheme says is signed, with any context string it uses; and test vectors, keys, messages and signatures, valid and invalid. It MAY carry field 6. A verifier that has not adopted the scheme answers unchecked for what a signature under it shows, never valid or invalid, whatever the lengths (rule 10); one that has adopted it verifies as the words say. No kind of this part gives a key-exchange scheme (Envelopes, §3; §6).
~~~
New:
~~~
A signature scheme (kind 5) is a specification of a scheme for a signature inside a payload, as a cMIP or an agreement defines one (the frame, §3, A signature inside a payload; the frame, §9), named by its act id. It names no scheme of an identity's key: the signing key and the chain key are of the founding schemes Identity gives, and a `scheme` that is a hash in an act's signature or a chain key commitment is invalid (Identity, §3). Its words MUST state: its public key's encoding and length; its signature's encoding and length; how a signature is verified over what the cMIP or the agreement that names the scheme says is signed, with any context string it uses; and test vectors, keys, messages and signatures, valid and invalid. It MAY carry field 6. A verifier that has not adopted the scheme answers unchecked for what a signature under it shows, never valid or invalid, whatever the lengths (rule 10); one that has adopted it verifies as the words say. No kind of this part gives a key-exchange scheme (Envelopes, §3; §6).
~~~

## E32 · item A.1 · edited · Development, §4, rule 11

Line: 1876

Old:
~~~
Rule 11. Adoption by opt-in. A client MAY fetch a specification by its fingerprint, display its words to its user, and adopt it on the user's choice. Adoption is the client's own act: no act, no cMIP, no Module, no relay and no other party adopts a specification for a client, no act of this part asks it to, and no verifier checks it. The core requires of every client what the frame says (§2): Identity, Text and Envelopes, and every layer it acts on, whole; and what each part says it requires (Envelopes, rule 31). Bytes that are no specification cannot be adopted, so an act naming them is unchecked to every verifier (rule 10).
~~~
New:
~~~
Rule 11. Adoption by opt-in. A client MAY fetch a specification by its fingerprint, display its words to its user, and adopt it on the user's choice. Adoption is the client's own act: no act, no cMIP, no Module, no relay and no other party adopts a specification for a client, no act of this part asks it to, and no verifier checks it. The core requires of every client what the frame says (the frame, §2): Identity, Text and Envelopes, and every layer it acts on, whole; and what each part says it requires (Envelopes, rule 31). Bytes that are no specification cannot be adopted, so an act naming them is unchecked to every verifier (rule 10).
~~~

## E33 · item A.1 · edited · Identity, §8, On a list in a header

Line: 726

Old:
~~~
- **On a list in a header** (the frame, §7), an Identity act is written `Identity, ` and its type's name.
~~~
New:
~~~
- **On a list in a header** (the frame, Appendix B), an Identity act is written `Identity, ` and its type's name.
~~~
Note: S1's report, item 5: the form named, the kind line's, is Appendix B's.

# A.2 The last "key" in the map sense, to "field"

## E34 · item A.2 · edited · Identity, §3, Type 0, Genesis

Line: 393

Old:
~~~
No other key is written.
~~~
New:
~~~
No other field is written.
~~~

## E35 · item A.2 · edited · Text, §3, Type 0, Text act

Line: 764

Old:
~~~
No other key is written. The text MAY be empty.
~~~
New:
~~~
No other field is written. The text MAY be empty.
~~~

## E36 · item A.2 · edited · Envelopes, §3, Type 0, Bake

Line: 890

Old:
~~~
No other key is written. The size at field 3 MAY be 0; a relay measures the locked bytes it holds for itself. A bake carries no work and no locked media; it states what they hash to. A bake carries no price and names no one it is made for.
~~~
New:
~~~
No other field is written. The size at field 3 MAY be 0; a relay measures the locked bytes it holds for itself. A bake carries no work and no locked media; it states what they hash to. A bake carries no price and names no one it is made for.
~~~

## E37 · item A.2 · edited · Envelopes, §3, Type 1, Key delivery

Line: 904

Old:
~~~
No other key is written. Field 2 is written only as `true`, and is absent otherwise. A key delivery delivered privately is the inner act of a sealed container; one published as a public act, with no `to`, makes what it names public (rule 11).
~~~
New:
~~~
No other field is written. Field 2 is written only as `true`, and is absent otherwise. A key delivery delivered privately is the inner act of a sealed container; one published as a public act, with no `to`, makes what it names public (rule 11).
~~~

## E38 · item A.2 · edited · Envelopes, §3, Type 4, Encryption key

Line: 918

Old:
~~~
No other key is written. Version 0, version 1 with field 1 written, or a later version without it, is invalid. Which encryption key counts is rule 15.
~~~
New:
~~~
No other field is written. Version 0, version 1 with field 1 written, or a later version without it, is invalid. Which encryption key counts is rule 15.
~~~

## E39 · item A.2 · edited · Development, §3, the format

Line: 1803

Old:
~~~
No other key is written. A list of field 2, 13, 14 or 16 out of order, or with an entry twice, is outside the format: not a Development act; fields 3, 4, 6 and 15 have no order given. A field a kind does not carry (the table below) is a value written where the format says the field is absent, and the act is not a Development act (the frame, §3, Absent fields); a field absent where its kind carries it is a missing key, and the act is not a Development act (the frame, §3, Closed formats), save fields 11 and 13, whose absence is read by the act field 5 names (Kinds, below). Where field 11 is present, field 13 is too, and the reverse; one without the other is not a Development act. Field 2 cannot be required by the bytes: whether a cMIP fills a task is its creator's declaration, and a cMIP with no field 2 is a cMIP all the same, and fills no task (rule 8).
~~~
New:
~~~
No other field is written. A list of field 2, 13, 14 or 16 out of order, or with an entry twice, is outside the format: not a Development act; fields 3, 4, 6 and 15 have no order given. A field a kind does not carry (the table below) is a value written where the format says the field is absent, and the act is not a Development act (the frame, §3, Absent fields); a field absent where its kind carries it is a missing key, and the act is not a Development act (the frame, §3, Closed formats), save fields 11 and 13, whose absence is read by the act field 5 names (Kinds, below). Where field 11 is present, field 13 is too, and the reverse; one without the other is not a Development act. Field 2 cannot be required by the bytes: whether a cMIP fills a task is its creator's declaration, and a cMIP with no field 2 is a cMIP all the same, and fills no task (rule 8).
~~~

## E40 · item A.2 · edited · Development, §3, the format

Line: 1803

Old:
~~~
No other field is written. A list of field 2, 13, 14 or 16 out of order, or with an entry twice, is outside the format: not a Development act; fields 3, 4, 6 and 15 have no order given. A field a kind does not carry (the table below) is a value written where the format says the field is absent, and the act is not a Development act (the frame, §3, Absent fields); a field absent where its kind carries it is a missing key, and the act is not a Development act (the frame, §3, Closed formats), save fields 11 and 13, whose absence is read by the act field 5 names (Kinds, below). Where field 11 is present, field 13 is too, and the reverse; one without the other is not a Development act. Field 2 cannot be required by the bytes: whether a cMIP fills a task is its creator's declaration, and a cMIP with no field 2 is a cMIP all the same, and fills no task (rule 8).
~~~
New:
~~~
No other field is written. A list of field 2, 13, 14 or 16 out of order, or with an entry twice, is outside the format: not a Development act; fields 3, 4, 6 and 15 have no order given. A field a kind does not carry (the table below) is a value written where the format says the field is absent, and the act is not a Development act (the frame, §3, Absent fields); a field absent where its kind carries it is a missing field, and the act is not a Development act (the frame, §3, Closed formats), save fields 11 and 13, whose absence is read by the act field 5 names (Kinds, below). Where field 11 is present, field 13 is too, and the reverse; one without the other is not a Development act. Field 2 cannot be required by the bytes: whether a cMIP fills a task is its creator's declaration, and a cMIP with no field 2 is a cMIP all the same, and fills no task (rule 8).
~~~

## E41 · item A.2 · edited · Text, §4, rule 14

Line: 802

Old:
~~~
Rule 14. What a Text act carries. A verifier MUST check a Text act so: its type is 0, and bytes that name this part with another type are not a Text act; its signature and its place in its signer's sequence are checked as the frame and Identity say (the frame, §3; Identity, rule 7); its payload carries at field 0 a text string, at field 1, where present, a hash, and no other key, and a payload that departs from this is not a Text act (the frame, §3, Closed formats); it carries no `objects`, and a Text act that carries `objects` is invalid (the frame, §5). Its text is canonical before this rule is reached (rule 1). A Text act that passes is valid; the text format it names, if any, is asked apart (task 4), and the Text act's answer does not rest on it (rule 4). A Text act carries `for`, `refs`, `hint` and `to` as the frame gives them, and this part reads nothing in them.
~~~
New:
~~~
Rule 14. What a Text act carries. A verifier MUST check a Text act so: its type is 0, and bytes that name this part with another type are not a Text act; its signature and its place in its signer's sequence are checked as the frame and Identity say (the frame, §3; Identity, rule 7); its payload carries at field 0 a text string, at field 1, where present, a hash, and no other field, and a payload that departs from this is not a Text act (the frame, §3, Closed formats); it carries no `objects`, and a Text act that carries `objects` is invalid (the frame, §5). Its text is canonical before this rule is reached (rule 1). A Text act that passes is valid; the text format it names, if any, is asked apart (task 4), and the Text act's answer does not rest on it (rule 4). A Text act carries `for`, `refs`, `hint` and `to` as the frame gives them, and this part reads nothing in them.
~~~

## E42 · item A.2 · edited · Text, §7, the table

Line: 826

Old:
~~~
| not a Text act | bytes that name this part with another type; a payload that does not carry at field 0 a text string, at field 1, where present, a hash, and no other key | rule 14; the frame, §3, Closed formats |
~~~
New:
~~~
| not a Text act | bytes that name this part with another type; a payload that does not carry at field 0 a text string, at field 1, where present, a hash, and no other field | rule 14; the frame, §3, Closed formats |
~~~

## E43 · item A.2 · edited · the frame, §4, the common fields

Line: 179

Old:
~~~
A **common field** is a field of an act that the frame defines and that every layer reads the same way. There are five: `prev` (inside field 2), `objects` (field 3), `refs` (field 8), `for` (field 11), and `text`, a field of the payload whose key each format gives. Every one of them that names an act names it by its act id.
~~~
New:
~~~
A **common field** is a field of an act that the frame defines and that every layer reads the same way. There are five: `prev` (inside field 2), `objects` (field 3), `refs` (field 8), `for` (field 11), and `text`, a field of the payload whose field each format gives. Every one of them that names an act names it by its act id.
~~~

## E44 · item A.2 · edited · Money, §3, the four acts

Line: 1083

Old:
~~~
- **Four types.** This part defines the payee pointer, the invoice, the receipt and the invoice end; their type numbers and the keys of their fields are the encoding's (§6). Each is an everyday act (Identity, §2). The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).
~~~
New:
~~~
- **Four types.** This part defines the payee pointer, the invoice, the receipt and the invoice end; their type numbers and the numbers of their fields are the encoding's (§6). Each is an everyday act (Identity, §2). The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).
~~~

## E45 · item A.2 · edited · Money, §6, The type numbers

Line: 1206

Old:
~~~
- **The type numbers** of the four types, **the keys** of their fields, `text` among them (the frame, §9), and **the kinds** of the vault, the routing declaration and the custody declaration in the declarations slot: the encoding's, fixed with the chapter.
~~~
New:
~~~
- **The type numbers** of the four types, **the numbers** of their fields, `text` among them (the frame, §9), and **the kinds** of the vault, the routing declaration and the custody declaration in the declarations slot: the encoding's, fixed with the chapter.
~~~
Note: The brief names Money's §6; the words it quotes stand at Money's §3 too (E above); both changed.

## E46 · item A.2 · edited · Agreements, §3, the list of what is not an act

Line: 1445

Old:
~~~
- **Not an Agreements act**: bytes outside the formats above, as Closed formats and this section's Kinds of value say: a type this part does not define; a missing or unknown key, a retired key among them; `objects`; a value of another kind, a kind's cMIP that is no hash among them; an empty list other than `previous`; a set out of order or with an entry twice; a party twice in `parties`; `content` on an assent, a counter signature or a resolve; `role` off an assent; `resolves` or `continues` off a resolve; a `continues` not among `resolves`; a pair naming this part; one root in both `closing_pointer` and `relies_on`; `bake_at` without `bake`, the keepers' socket without `keeper`, a `keeper` holding none.
~~~
New:
~~~
- **Not an Agreements act**: bytes outside the formats above, as Closed formats and this section's Kinds of value say: a type this part does not define; a missing or unknown field number, a retired field number among them; `objects`; a value of another kind, a kind's cMIP that is no hash among them; an empty list other than `previous`; a set out of order or with an entry twice; a party twice in `parties`; `content` on an assent, a counter signature or a resolve; `role` off an assent; `resolves` or `continues` off a resolve; a `continues` not among `resolves`; a pair naming this part; one root in both `closing_pointer` and `relies_on`; `bake_at` without `bake`, the keepers' socket without `keeper`, a `keeper` holding none.
~~~

## E47 · item A.2 · edited · Agreements, §6, The keys of this part

Line: 1630

Old:
~~~
- **The keys of this part** are those the two maps of §3 write; `anchoring` is field 9, and `for` is the inside's field 11 (the frame, §9). The retired keys are named there and never reused.
~~~
New:
~~~
- **The fields of this part** are those the two maps of §3 write; `anchoring` is field 9, and `for` is the inside's field 11 (the frame, §9). The retired keys are named there and never reused.
~~~

## E48 · item A.2 · edited · Agreements, §6, The keys of this part

Line: 1630

Old:
~~~
- **The fields of this part** are those the two maps of §3 write; `anchoring` is field 9, and `for` is the inside's field 11 (the frame, §9). The retired keys are named there and never reused.
~~~
New:
~~~
- **The fields of this part** are those the two maps of §3 write; `anchoring` is field 9, and `for` is the inside's field 11 (the frame, §9). The retired field numbers are named there and never reused.
~~~

# A.3 The preface's conventions

## E49 · item A.3 · edited · the frame, the preface, Bold

Line: 15

Old:
~~~
- **Bold.** A term in bold is defined where it first appears, and is defined once.
~~~
New:
~~~
- **Bold.** A term in bold is defined where it first appears, and is defined once. Bold also opens a bullet, an open parameter or a marking as its label; a definition is a bold term followed by what it means.
~~~

## E50 · item A.3 · edited · the frame, the preface, Numbers are stable

Line: 18

Old:
~~~
- **Numbers are stable.** A rule, a type, a key and a task keep their numbers; a number not written is named where it falls, "Not written", and is never given again.
~~~
New:
~~~
- **Numbers are stable from the freeze.** From the freeze on, a rule, a type, a field, a kind and a task keep their numbers; a number retired after it is named where it falls, "Not written", and is never given again. Type, field, kind and task numbers retired before the freeze are already so named, and stay so.
~~~

# A.4 Three names bold once

## E51 · item A.4 · edited · the frame, Appendix B, The common lines

Line: 310

Old:
~~~
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
~~~
New:
~~~
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the **kind line**, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
~~~

## E52 · item A.4 · edited · the frame, Appendix B, The common lines

Line: 310

Old:
~~~
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the **kind line**, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
~~~
New:
~~~
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the **kind line**, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the **text line**, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
~~~

## E53 · item A.4 · edited · the frame, Appendix B, The common lines

Line: 310

Old:
~~~
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the **kind line**, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the **text line**, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
~~~
New:
~~~
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the **kind line**, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the **text line**, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, the **chain line**, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
~~~

# A.5 A pointer at the first use

## E54 · item A.5 · edited · the frame, §5, disputed

Line: 202

Old:
~~~
- **disputed**: an answer of Agreements only. An act its signer's rotation left out, or its signer disowned, on which another party's act rests, is disputed, and what rests on it is disputed with it; so is a dissolution where an obligation it would end is disputed; Agreements' part says which acts. A disputed answer MUST name both: who disowned, with the rotation, and who relied, with the act. It never names one as the one at fault. The core settles nothing of a dispute: it stays disputed until it is settled within the rules and the agreement of those involved; a contest may follow.
~~~
New:
~~~
- **disputed**: an answer of Agreements only. An act its signer's rotation left out, or its signer disowned (Identity, §2), on which another party's act rests, is disputed, and what rests on it is disputed with it; so is a dissolution where an obligation it would end is disputed; Agreements' part says which acts. A disputed answer MUST name both: who disowned, with the rotation, and who relied, with the act. It never names one as the one at fault. The core settles nothing of a dispute: it stays disputed until it is settled within the rules and the agreement of those involved; a contest may follow.
~~~

## E55 · item A.5 · edited · the frame, §5, Rules on every answer

Line: 219

Old:
~~~
- An answer about the world, a payment made, a record read, MUST report who stated it: the act, the Module or the cMIP it rests on.
~~~
New:
~~~
- An answer about the world, a payment made (Money, §2), a record read, MUST report who stated it: the act, the Module or the cMIP it rests on.
~~~

## E56 · item A.5 · edited · the frame, §6, the tasks asked another way

Line: 260

Old:
~~~
Most tasks are asked through a socket of an act of their layer; each layer's part names the field. Three are asked another way: task 1 is asked of a claim, by the cMIP the reader adopts; task 3 is asked of the proof a link claim carries, by the cMIP the reader adopts for the protocol the claim names; task 6 is asked through the rail Module a receipt names, whose field 5 names the payment cMIP (Money). Task 11 is asked through the one socket named `anchoring`, in Agreements' Terms, which names the record; the anchoring cMIP is the one the Module that reads that record works under. An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
~~~
New:
~~~
Most tasks are asked through a socket of an act of their layer; each layer's part names the field. Three are asked another way: task 1 is asked of a claim, by the cMIP the reader adopts; task 3 is asked of the proof a link claim (Identity, §2) carries, by the cMIP the reader adopts for the protocol the claim names; task 6 is asked through the rail Module a receipt names, whose field 5 names the payment cMIP (Money). Task 11 is asked through the one socket named `anchoring`, in Agreements' Terms, which names the record; the anchoring cMIP is the one the Module that reads that record works under. An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
~~~

## E57 · item A.5 · edited · the frame, §9, The field of `text`

Line: 285

Old:
~~~
- **The field of `text`** in each layer's formats is that layer's part's; Money's is the encoding's. `for` is one field, field 11, in Terms and Statements too.
~~~
New:
~~~
- **The field of `text`** in each layer's formats is that layer's part's; Money's is the encoding's. `for` is one field, field 11, in Terms and Statements too (Agreements, §2).
~~~

# A.6 Appendix A's doubled marking

## E58 · item A.6 · edited · the frame, Appendix A, the first block

Line: 294

Old:
~~~
*Client conformance.* The core names everything by hash; a person reads a hash in one of these forms, and a verifier reads none of them.
~~~
New:
~~~
The core names everything by hash; a person reads a hash in one of these forms, and a verifier reads none of them.
~~~

# A.7 The doubled headings in §8

## E59 · item A.7 · removed · Envelopes, §8

Line: 1039

Old:
~~~
### Header lines of Envelopes
~~~

## E60 · item A.7 · removed · Money, §8

Line: 1257

Old:
~~~
### Header lines of Money
~~~

## E61 · item A.7 · removed · Agreements, §8

Line: 1708

Old:
~~~
### Header lines of Agreements
~~~

## E62 · item A.7 · removed · Development, §8

Line: 1979

Old:
~~~
### Header lines of Development
~~~

## E63 · item A.7 · edited · Development, §3, Specification

Line: 1750

Old:
~~~
- **Development's route to a text** (the frame, §4): a specification act reaches its Text act by field 9, directly. A specification act whose field 9 names a held act that is no Text act reaches none and is not valid, as the frame says; where the act named is not held, the route is unchecked. The Text act carries the specification's words, with the header of the specification act (§8, Header lines of Development). What the words say is what the specification says: a client that adopts the specification implements them (rule 11), and no verifier reads them in checking an act (the frame, §3, Order); what the fields declare, a verifier reads from the act. A private specification act is read, and can be adopted, only by those who hold its key (the frame, §3, Public and private).
~~~
New:
~~~
- **Development's route to a text** (the frame, §4): a specification act reaches its Text act by field 9, directly. A specification act whose field 9 names a held act that is no Text act reaches none and is not valid, as the frame says; where the act named is not held, the route is unchecked. The Text act carries the specification's words, with the header of the specification act (§8). What the words say is what the specification says: a client that adopts the specification implements them (rule 11), and no verifier reads them in checking an act (the frame, §3, Order); what the fields declare, a verifier reads from the act. A private specification act is read, and can be adopted, only by those who hold its key (the frame, §3, Public and private).
~~~
Note: The heading the pointer named is removed above; §8 holds the block.

# A.8 Identity's §7 lead-in row

## E64 · item A.8 · edited · Identity, §7, the lead-in

Line: 700

Old:
~~~
The answers of the frame (the frame, §5), as this part gives them.
~~~
New:
~~~
The answers of the frame (the frame, §5), as this part gives them.

Where a verifier cannot tell, it answers unchecked (the frame, §5); the rows below say of what.
~~~
Note: The sentence stands between the lead-in (as E1 leaves it) and the table.

## E65 · item A.8 · removed · Identity, §7, the table

Line: 715

Old:
~~~
| unchecked | a verifier that cannot tell | none cited |
~~~

# A.9 The rows marked "none cited"

## E66 · item A.9 · edited · Identity, §7, the table

Line: 707

Old:
~~~
| not valid | a rotation that passes its checks and does not count, because another counts at its position or an objection stands | none cited |
~~~
New:
~~~
| not valid | a rotation that passes its checks and does not count, because another counts at its position or an objection stands | rules 40 and 49 |
~~~
Note: The row says two things: another rotation counts at its position (rule 40), or an objection stands (rule 49).

## E67 · item A.9 · edited · Identity, §7, the table

Line: 709

Old:
~~~
| unchecked | an act named and not held | none cited |
~~~
New:
~~~
| unchecked | an act named and not held | the frame, §5, unchecked |
~~~

## E68 · item A.9 · edited · Identity, §7, the table

Line: 711

Old:
~~~
| unchecked | an act below a kept tip whose line is not rebuilt | none cited |
~~~
New:
~~~
| unchecked | an act below a kept tip whose line is not rebuilt | rule 33 |
~~~

## E69 · item A.9 · edited · Identity, §7, the table

Line: 713

Old:
~~~
| fork | two chain acts at one position, or two routes acts naming one predecessor | none cited |
~~~
New:
~~~
| fork | two chain acts at one position, or two routes acts naming one predecessor | the frame, §3, Fork; the frame, §3, Numbered lines |
~~~

## E70 · item A.9 · edited · Identity, §7, the table

Line: 714

Old:
~~~
| as shown | every answer of which chain act is latest, and every answer that rests on the verifier's own attempt to reach a home | none cited |
~~~
New:
~~~
| as shown | every answer of which chain act is latest, and every answer that rests on the verifier's own attempt to reach a home | the frame, §5, as shown |
~~~

## E71 · item A.9 · edited · Identity, §7, the table

Line: 717

Old:
~~~
| unchecked | a rotation built on a rotation the verifier does not hold, and every act bound to it | none cited |
~~~
New:
~~~
| unchecked | a rotation built on a rotation the verifier does not hold, and every act bound to it | the frame, §5, unchecked |
~~~

## E72 · item A.9 · edited · Identity, §7, the table

Line: 718

Old:
~~~
| unchecked | the position, where an objection that would make a homeless rotation not valid is itself unchecked | none cited |
~~~
New:
~~~
| unchecked | the position, where an objection that would make a homeless rotation not valid is itself unchecked | the frame, §5, unchecked |
~~~
Note: The frame's §5: an answer that depends on an unchecked answer is unchecked.

## E73 · item A.9 · edited · Envelopes, §7, the table

Line: 1025

Old:
~~~
| unchecked | a private act not opened | none cited |
~~~
New:
~~~
| unchecked | a private act not opened | the frame, §3, Public and private |
~~~

## E74 · item A.9 · edited · Envelopes, §7, the table

Line: 1033

Old:
~~~
| as shown | every answer of which encryption key counts, and every answer of whether anything came after an act of this part | none cited |
~~~
New:
~~~
| as shown | every answer of which encryption key counts, and every answer of whether anything came after an act of this part | the frame, §5, as shown |
~~~

## E75 · item A.9 · edited · Money, §7, the table

Line: 1229

Old:
~~~
| unchecked | a private act not opened | none cited |
~~~
New:
~~~
| unchecked | a private act not opened | the frame, §3, Public and private |
~~~

## E76 · item A.9 · edited · Money, §7, the table

Line: 1236

Old:
~~~
| unchecked | whatever rests on any of these | none cited |
~~~
New:
~~~
| unchecked | whatever rests on any of these | the frame, §5, unchecked |
~~~
Note: The frame's §5: an answer that depends on an unchecked answer is unchecked.

## E77 · item A.9 · edited · Money, §7, the table

Line: 1249

Old:
~~~
| as shown | every answer of which payee pointer counts, and every answer of settled and not settled | none cited |
~~~
New:
~~~
| as shown | every answer of which payee pointer counts, and every answer of settled and not settled | the frame, §5, as shown |
~~~

## E78 · item A.9 · edited · Agreements, §7, the table

Line: 1659

Old:
~~~
| unchecked | a private act not opened | none cited |
~~~
New:
~~~
| unchecked | a private act not opened | the frame, §3, Public and private |
~~~

# A.10 The frame's §6 sentence on "anchored"

## E79 · item A.10 · edited · the frame, §6, the tasks asked another way

Line: 260

Old:
~~~
Most tasks are asked through a socket of an act of their layer; each layer's part names the field. Three are asked another way: task 1 is asked of a claim, by the cMIP the reader adopts; task 3 is asked of the proof a link claim (Identity, §2) carries, by the cMIP the reader adopts for the protocol the claim names; task 6 is asked through the rail Module a receipt names, whose field 5 names the payment cMIP (Money). Task 11 is asked through the one socket named `anchoring`, in Agreements' Terms, which names the record; the anchoring cMIP is the one the Module that reads that record works under. An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
~~~
New:
~~~
Most tasks are asked through a socket of an act of their layer; each layer's part names the field. Three are asked another way: task 1 is asked of a claim, by the cMIP the reader adopts; task 3 is asked of the proof a link claim (Identity, §2) carries, by the cMIP the reader adopts for the protocol the claim names; task 6 is asked through the rail Module a receipt names, whose field 5 names the payment cMIP (Money). Task 11 is asked through the one socket named `anchoring`, in Agreements' Terms, which names the record; the anchoring cMIP is the one the Module that reads that record works under. An act is **anchored** once entered in the record, as the anchoring task answers (Agreements, rule 5.8.5); an act that names an anchoring without that answer merely claims one. How an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
~~~
Note: The rule number 5.8.5 is then mapped through the concordance like every other.

# A.11 Agreements' §6 bullet on the proof

## E80 · item A.11 · edited · Agreements, §6, The anchoring cMIP's proof

Line: 1632

Old:
~~~
- **The anchoring cMIP's proof**: how an act is anchored, and how a verifier holds the proof (rules 5.8.5 and 5.6.4): the anchoring cMIP's (task 11; the frame, §9). No act of this part carries it, and none is defined for it (open: the lead).
~~~
New:
~~~
- **The anchoring cMIP's proof**: how an act is anchored, and how a verifier holds the proof (rules 5.8.5 and 5.6.4): the anchoring cMIP's (task 11; the frame, §9). The core defines no act for it: the Statement kind that carries it is the anchoring cMIP's to define (task 23), the proof standing beside the act as the frame's §3 says.
~~~

# A.12 The markers

## E81 · item A.12 · edited · Envelopes, §6, The field of `text` on a bake

Line: 1004

Old:
~~~
- **The field of `text` on a bake** is 9 in this part, as the bake's data names it; the core library on main has no such field, and refuses a bake that carries it (open: the lead).
~~~
New:
~~~
- **The field of `text` on a bake** is 9 in this part, as the bake's data names it; the core library on main has no such field, and refuses a bake that carries it.
~~~

## E82 · item A.12 · edited · Money, §6, Where the chain holds no custody declaration

Line: 1211

Old:
~~~
- **Where the chain holds no custody declaration**, what a verifier answers of a receipt to a vault entry the chain has since replaced: this part states both facts and decides nothing (rule 5; open: the lead).
~~~
New:
~~~
- **Where the chain holds no custody declaration**, what a verifier answers of a receipt to a vault entry the chain has since replaced: this part states both facts and decides nothing (rule 5).
~~~

## E83 · item A.12 · edited · Development, §3, The statement of a relay program

Line: 1831

Old:
~~~
A relay program (kind 9) is published as a specification, as a cMIP is: its specification act and the Text act it names are its statement. Its words say what the program does, in the core's names and no other: for which of the three verbs it answers, lodge, relay and fetch (the frame, §7); what it keeps, acts, sealed containers or media, public acts or private too, and of which layers (field 16); the roles it can play, a relay, a home, an inbox or a keeper (the frame, §7; Identity, §2; Agreements, §2); where an act that names in `refs` an act it holds is delivered; the grounds on which it refuses a lodge on its own account, and the kinds of act, sealed containers and locked media among them, that it refuses (Envelopes, rules 29 and 31); and the limits the program fixes. The core decides none of these and depends on none of them (the frame, §7): it gives the names. A question or a kind its statement does not name, the program is not stated to answer or to refuse, and no verifier reads more into it. The relay questions, by name, each of which a statement says whether the program answers (open: the lead):
~~~
New:
~~~
A relay program (kind 9) is published as a specification, as a cMIP is: its specification act and the Text act it names are its statement. Its words say what the program does, in the core's names and no other: for which of the three verbs it answers, lodge, relay and fetch (the frame, §7); what it keeps, acts, sealed containers or media, public acts or private too, and of which layers (field 16); the roles it can play, a relay, a home, an inbox or a keeper (the frame, §7; Identity, §2; Agreements, §2); where an act that names in `refs` an act it holds is delivered; the grounds on which it refuses a lodge on its own account, and the kinds of act, sealed containers and locked media among them, that it refuses (Envelopes, rules 29 and 31); and the limits the program fixes. The core decides none of these and depends on none of them (the frame, §7): it gives the names. A question or a kind its statement does not name, the program is not stated to answer or to refuse, and no verifier reads more into it. The relay questions, by name, each of which a statement says whether the program answers:
~~~

## E84 · item A.12 · edited · Development, §6, The seven names, and the root

Line: 1928

Old:
~~~
- **The seven names, and the root.** Each is computed by rule 26's recipe over its text, cut as rule 26 says; the values wait for the frozen text, and are written here at the freeze. The frame's, Text's, Envelopes' and this part's names have no constant written in their parts (open: the lead).
~~~
New:
~~~
- **The seven names, and the root.** Each is computed by rule 26's recipe over its text, cut as rule 26 says; the values wait for the frozen text, and are written here at the freeze. The frame's, Text's, Envelopes' and this part's names have no constant written in their parts.
~~~

## E85 · item A.12 · edited · Development, §6, The names of the relay questions

Line: 1935

Old:
~~~
- **The names of the relay questions, and the two words that end a list** (§3): as written, open (open: the lead).
~~~
New:
~~~
- **The names of the relay questions, and the two words that end a list** (§3): as written, open.
~~~

## E86 · item A.12 · edited · Development, §6, The word of the chain line's entry

Line: 1933

Old:
~~~
- **The word of the chain line's entry** (`implements`): the scribe's.
~~~
New:
~~~
- **The word of the chain line's entry**: `implements`, as Appendix B's chain line writes it.
~~~

# B.1 The tombstones' prose

## E87 · item B.1 · removed · Envelopes, §4, after rule 32

Line: 992

Old:
~~~
No rule of this part is numbered 33 or higher.
~~~
Note: Named in B.1.

## E88 · item B.1 · edited · Development, §3, Numbers never reused

Line: 1748

Old:
~~~
- **Numbers never reused.** Fields 1, 7, 8, 10 and 12 of the specification act are not written, and never reused: a specification act carrying one is outside its format. Kinds 3, 6 and 8 are not given, and never reused. Rules 14, 16, 19, 21 and 25 are not written, each named where it falls (§4).
~~~
New:
~~~
- **Numbers never reused.** Fields 1, 7, 8, 10 and 12 of the specification act are not written, and never reused: a specification act carrying one is outside its format. Kinds 3, 6 and 8 are not given, and never reused.
~~~
Note: The rule-number tombstones go; the field and kind numbers of the bullet stay.

# B.2 Agreements' count of subsections

## E89 · item B.2 · edited · Agreements, §4, the lead-in

Line: 1463

Old:
~~~
Every guarantee below is numbered 5.x.y, under fourteen subsections; a number not written is named where it falls and is never given again. Every answer a verifier gives under this part is given under the cMIPs the agreement's Terms name, and names them; where a socket is empty, it says "by default" and names the default this part gives (the frame, §5).
~~~
New:
~~~
Every guarantee below is numbered 5.x.y, under thirteen subsections; a number not written is named where it falls and is never given again. Every answer a verifier gives under this part is given under the cMIPs the agreement's Terms name, and names them; where a socket is empty, it says "by default" and names the default this part gives (the frame, §5).
~~~
Note: Section 5.11, the tombstone, is removed; thirteen remain.

# B.6 A citation to a removed tombstone

## E90 · item B.6 · edited · Envelopes, §4, rule 15

Line: 952

Old:
~~~
Rule 15. Forks. Encryption keys: an identity's encryption key acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1; the key carried by the act that counts is the identity's counting encryption key (§2). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 34), and never counts. Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them; what a client makes of their order is read from knots (rule 16). Chains in `objects`: two acts, of whatever layer, naming in `objects` one chain with one predecessor, neither of which the other names, are a fork of that chain (the frame, §3, Chains); this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to.
~~~
New:
~~~
Rule 15. Forks. Encryption keys: an identity's encryption key acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1; the key carried by the act that counts is the identity's counting encryption key (§2). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 34), and never counts. Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them; what a client makes of their order is read from knots (the frame, §3, Chains; the frame, §3, Order). Chains in `objects`: two acts, of whatever layer, naming in `objects` one chain with one predecessor, neither of which the other names, are a fork of that chain (the frame, §3, Chains); this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to.
~~~
Note: Rule 16 was a tombstone, "Not written here: the frame states it (§3, Chains; §3, Order)"; the citation is repointed to what it pointed at.
