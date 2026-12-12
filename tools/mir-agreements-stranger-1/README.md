# Agreements, stranger's bytes 1

*Written by a stranger to MOR's code, from one text only: `docs/mir/MIR.md` at commit e330f50efb3bd0059ff7b20437950ef66e8c4ce5 (SHA-256 of the file: `657a564762e55be2cf2db22d10857fbc3ebbdba725d07899f93312fb6e4b7bf9`): the frame, Envelopes' part, Identity's encoding section, and Agreements' part. No code, vector, builder, companion, report or other branch was opened. Nothing here is decided; it is a record of work, for the codemeister to compare with other bytes.*

> **Agreements is not to be used bare.** In the words of Nobody, allegedly: "This version of agreements is not to be used bare. Big warning needs to be placed on it." And: "If agreements it’s always a cMIP". These examples are test bytes for comparing encoders, not a way of agreeing.

## In plain words

Four examples were asked for. For each I wrote two things: the **payload** (the part that Agreements defines) and the **inside** around it (the envelope's inner map, before it is locked). Then I said what Agreements' part makes of an act that carries it.

- **Z5**, ben's assent made for agreement root-a: in a correct form. Nothing in its own bytes makes it invalid. Everything else depends on acts I don't hold (the Terms it names, and root-a's Terms), so those answers are "unchecked". One point to note: because it carries `for`, the text says it never counts in ben's own name. If it counts at all, it counts in root-a's name.
- **Z6** puts the old `for` back in the payload, at key 4. The text retired that key, so the bytes are **not an Agreements act**. The example gives the old value as `[0, H(ben)]`, but the text gives the old form as `[2, root]`, so I wrote it both ways. The answer is the same for both.
- **Z7** adds payload key 5, which is also retired. So again **not an Agreements act**.
- **Z8**, ana's first Terms made for root-a: in a correct form, and nothing in its own bytes makes it invalid. Whether its words and its cMIP pass is "unchecked", because I don't hold them. The text does not say how to write "no parameters", so I wrote three versions: null, an empty array and an empty map. Separately, I found a gap. These Terms carry `for` and name no `completion`. The text says the default completion rule does not apply to Terms that carry `for`, and here there is no cMIP to answer instead. So no rule says whether these Terms are complete.

`encode.py` (standard library only) writes `payloads.json`. I ran it twice, and both runs gave the same bytes (SHA-256 of `payloads.json`: `65e12b9ef3a97af012ba8b0fbd0ebdfe71639ef08382ec1a439140e3fcae9d92`).

## What was given, and what was read

Given by the codemeister (not readings of the text): the specification `7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a` as a stand-in for `AGREEMENTS`; `prev` present and empty; position 1; running summary 32 zero bytes; salt the first 16 bytes of H(test:salt-1); no objects, refs or hint. H(x) is the plain SHA-256 of the ASCII label x (test data, labelled so; not a tagged hash).

Read from the text:

- Encoding: deterministic CBOR, RFC 8949 §4.2.1 (Identity, §3, "Encoding"): shortest heads, definite lengths, map keys sorted bytewise by their encodings.
- The inside (Envelopes, §3): `0` spec, `1` type, `2` prev, `4` payload, `5` position, `6` running summary, `10` salt, `11` `for`.
- Types: "Terms are type 0, a Statement type 1" (Agreements, §3).
- Statement payload: `1` terms, `2` kind (`0` assent), `6` previous, `12` role. Terms payload: `2` parties, `3` authors, `4` body, `19` previous.
- `for` sits at the inside's key 11, not in the payload: "A Statement's own `for`, encoding 3's payload key 4 in the form `[2, root]` (E11), is retired, never given again."

## The examples

### Z5

assent by ben within H(test:terms-1), role 1, previous none, `for` = H(test:root-a) at inside key 11

Payload:

```
{1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 6: [], 12: 1}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 1, 2: [], 4: {1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 6: [], 12: 1}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /, 11: h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /}
```

Payload hex: `a4015820c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5020006800c01`

Inside hex: see `payloads.json`.

**Answer.** An Agreements act (its form is in Statement's format). No invalid case is fixed by its own bytes: case 6 needs an act named in `previous`, and it names none; case 9 (5.2.4) and every other answer need the Terms H(test:terms-1), which is not held: unchecked (5.2.4, route to a text through an act not held). Whether it counts, and for whom, needs the Terms of root H(test:root-a), not held: unchecked (5.1.2, 5.6.1(b)). Because it carries `for`, it is never counted in ben's own name (5.6.3); the filling of the role at position 1 would be the agreement root-a's, signed by each of its signers (5.1.2, 5.10.2), not ben's.

### Z6

Z5 with payload key 4 = [0, H(test:ben)] as the codemeister wrote it, no `for` in the inside

Payload:

```
{1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 4: [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /], 6: [], 12: 1}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 1, 2: [], 4: {1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 4: [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /], 6: [], 12: 1}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /}
```

Payload hex: `a5015820c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d502000482005820fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a306800c01`

Inside hex: see `payloads.json`.

**Answer.** Not an Agreements act (case 1): payload key 4 is retired in a Statement ("retired, never given again ...: 0, 4, 5, 7"; E4, E20). It never reaches section 4.

### Z6b

second reading of Z6: payload key 4 in the form the text gives for the retired field, [2, root], here [2, H(test:root-a)]; no `for` in the inside

Payload:

```
{1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 4: [2, h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /], 6: [], 12: 1}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 1, 2: [], 4: {1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 4: [2, h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /], 6: [], 12: 1}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /}
```

Payload hex: `a5015820c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d502000482025820ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e106800c01`

Inside hex: see `payloads.json`.

**Answer.** Not an Agreements act (case 1): payload key 4 is retired in a Statement ("retired, never given again ...: 0, 4, 5, 7"; E4, E20). It never reaches section 4.

### Z7

Z5 with payload key 5 = H(test:terms-1)

Payload:

```
{1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 5: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 6: [], 12: 1}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 1, 2: [], 4: {1: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 2: 0, 5: h'c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5'  / H(test:terms-1) /, 6: [], 12: 1}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /, 11: h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /}
```

Payload hex: `a5015820c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d50200055820c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d506800c01`

Inside hex: see `payloads.json`.

**Answer.** Not an Agreements act (case 1): payload key 5 is retired in a Statement (E4, E20). It never reaches section 4.

### Z8a

first Terms by ana, `for` = H(test:root-a); body socket params written as null

Payload:

```
{2: [[0, h'3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132'  / H(test:ana) /], [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /]], 3: [0], 4: [h'a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355'  / H(test:words-1) /, [h'b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d'  / H(test:cmip-k1) /, null]], 19: []}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 0, 2: [], 4: {2: [[0, h'3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132'  / H(test:ana) /], [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /]], 3: [0], 4: [h'a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355'  / H(test:words-1) /, [h'b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d'  / H(test:cmip-k1) /, null]], 19: []}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /, 11: h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /}
```

Payload hex: `a40282820058203d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e13282005820fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a303810004825820a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355825820b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47df61380`

Inside hex: see `payloads.json`.

**Answer.** An Agreements act (its form is in Terms' format). No invalid case is fixed by its own bytes: the body's words and its cMIP are named by fingerprint (32 bytes; 5.2.1, case 2), authors [0] names ana, a signer, who is also the signer (5.3.1, case 5). Whether it is invalid under 5.2.2 is unchecked: the act `body` names is not held (5.2.5). Whether it is invalid under 5.8.4 (case 7) is unchecked: the cMIP H(test:cmip-k1) is not held. It carries `for` and no `completion`: 5.4.1's default does not reach Terms carrying `for`, and no cMIP is named to answer, so whether they are complete, and whether they are root-a's (5.1.1), has no rule that answers it (a gap, README).

### Z8b

as Z8a, params written as the empty array

Payload:

```
{2: [[0, h'3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132'  / H(test:ana) /], [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /]], 3: [0], 4: [h'a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355'  / H(test:words-1) /, [h'b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d'  / H(test:cmip-k1) /, []]], 19: []}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 0, 2: [], 4: {2: [[0, h'3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132'  / H(test:ana) /], [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /]], 3: [0], 4: [h'a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355'  / H(test:words-1) /, [h'b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d'  / H(test:cmip-k1) /, []]], 19: []}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /, 11: h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /}
```

Payload hex: `a40282820058203d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e13282005820fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a303810004825820a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355825820b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d801380`

Inside hex: see `payloads.json`.

**Answer.** An Agreements act (its form is in Terms' format). No invalid case is fixed by its own bytes: the body's words and its cMIP are named by fingerprint (32 bytes; 5.2.1, case 2), authors [0] names ana, a signer, who is also the signer (5.3.1, case 5). Whether it is invalid under 5.2.2 is unchecked: the act `body` names is not held (5.2.5). Whether it is invalid under 5.8.4 (case 7) is unchecked: the cMIP H(test:cmip-k1) is not held. It carries `for` and no `completion`: 5.4.1's default does not reach Terms carrying `for`, and no cMIP is named to answer, so whether they are complete, and whether they are root-a's (5.1.1), has no rule that answers it (a gap, README).

### Z8c

as Z8a, params written as the empty map

Payload:

```
{2: [[0, h'3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132'  / H(test:ana) /], [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /]], 3: [0], 4: [h'a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355'  / H(test:words-1) /, [h'b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d'  / H(test:cmip-k1) /, {}]], 19: []}
```

Inside:

```
{0: h'7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a'  / AGREEMENTS stand-in /, 1: 0, 2: [], 4: {2: [[0, h'3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132'  / H(test:ana) /], [0, h'fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3'  / H(test:ben) /]], 3: [0], 4: [h'a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355'  / H(test:words-1) /, [h'b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d'  / H(test:cmip-k1) /, {}]], 19: []}, 5: 1, 6: h'0000000000000000000000000000000000000000000000000000000000000000'  / 32 zero bytes /, 10: h'9acaf8bdb471244a91c3e485949f2958'  / first 16 bytes of H(test:salt-1) /, 11: h'ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1'  / H(test:root-a) /}
```

Payload hex: `a40282820058203d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e13282005820fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a303810004825820a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355825820b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47da01380`

Inside hex: see `payloads.json`.

**Answer.** An Agreements act (its form is in Terms' format). No invalid case is fixed by its own bytes: the body's words and its cMIP are named by fingerprint (32 bytes; 5.2.1, case 2), authors [0] names ana, a signer, who is also the signer (5.3.1, case 5). Whether it is invalid under 5.2.2 is unchecked: the act `body` names is not held (5.2.5). Whether it is invalid under 5.8.4 (case 7) is unchecked: the cMIP H(test:cmip-k1) is not held. It carries `for` and no `completion`: 5.4.1's default does not reach Terms carrying `for`, and no cMIP is named to answer, so whether they are complete, and whether they are root-a's (5.1.1), has no rule that answers it (a gap, README).

## Gaps, and places where the text seems to say two things

1. **Z5: "an assent by ben … filling the role", and `for`.** The example says ben fills the role. But the assent carries `for` = H(test:root-a), and 5.6.3 says: "An act with `for` is made for the agreement its `for` names … never in its signer's own name, and never in the name of a person." §3 says: "an assent MAY carry `for`, which is how an agreement that is a party signs by each of its signers (5.1.2)". 5.10.2 says: "an agreement's own act is one it signs as 5.1.2 has an agreement sign". Read that way, the one filling role 1 is agreement root-a (if the spot's cMIP admits an agreement), with ben as one of its signers. It is not ben. Only one byte form follows from the example, so I wrote only one. If the codemeister meant ben in his own name, the inside would carry no key 11. That is a different example.
2. **Z6: the old form of `for`.** The example gives payload key 4 as `[0, H(test:ben)]`. The text gives the retired field's form as "`[2, root]` (E11)". In the party grammar, `[0, …]` names a signer, and 5.6.3 says "`for` names an agreement, never a person". I wrote both: Z6 as given, and Z6b as `[2, H(test:root-a)]`. Both are not an Agreements act, because key 4 is retired ("retired, never given again under SPEC_DRAFT_26 (section 2): 0, 5, 7; and 4, `for`, moved to the inside's key 11").
3. **Z8: "no parameters".** The text says: "`socket = [ cmip: any, params: any ]   ; exactly two items`". The parameters cannot be left out, and the text never says how "none" is written. I wrote three readings: `null` (Z8a), `[]` (Z8b) and `{}` (Z8c). Each is `any`, and each is an Agreements act in form. (An empty byte or text string would be a fourth reading.)
4. **Terms carrying `for` with no `completion`.** 5.4.1: "Terms carrying `for` are complete only as their completion's cMIP answers (5.1.1): this default does not reach them." The §3 row for `completion` says "empty means the default of 5.4.1", and so does task 19 ("Empty: the default of 5.4.1"). For Z8, which carries `for` and has no `completion`, no rule answers whether the Terms are complete or whether they are root-a's. The same holds for 5.3.1 ("For Terms carrying `for`, whether their signer must be one of their parties … are their completion's cMIP's answer"). Is such a Terms act invalid, never complete, or unchecked? The text does not say.
5. **"Rejected" against the text's words.** The task asks for "passing, rejected (which rule) or invalid (which rule and case)". The text's own word for a form at fault is "not an Agreements act (case 1): it never reaches the rules of §4". I give that answer for Z6, Z6b and Z7, and I read it as the task's "rejected".
6. **The specification stand-in.** The value given, `7ddb3b11…`, matches the prefix the text gives for `SPEC_DRAFT_26` ("gives draft 26's own, `SPEC_DRAFT_26` (`7ddb3b11…`)"). §6 says `AGREEMENTS` is a new name "which this part does not reuse" (SPEC_DRAFT_26). So any real act will carry a different first field. The bytes here are good only as test data.
7. **The key of `for`** is 11 "to check" (Envelopes, §3; Agreements, §6). If it moves, every inside here except Z6 and Z6b changes.
8. **Two different "11"s in one paragraph.** E24 ("One signing of an agreement") compares "payload … keys 1, 2, 3, 9, 10, 11 and 12" (where payload key 11 is `continues`) "and … the same `for`, at the inside's key 11". This is not a contradiction, but a reader can easily confuse the two.
9. **Section numbers.** "### 4. The validity rules" holds rules numbered 5.1 to 5.14. §3 cites "the two exceptions §4.1's table below names" and "(§4.1 of draft 26)". The table it means is in §3 ("Not an Agreements act, invalid, or not read"). Its two exceptions are clear from that table: a body or cMIP not named by fingerprint is invalid, and a `relies_on` entry that is not a fingerprint is not read. Only the section number is off.
10. **`relies_on` in Z8.** It is required "if anything else is used": "fingerprints of every other piece the Terms use". I read the words and the body's cMIP as already named in `body`, so not "other", and I left `relies_on` out. If they belong there too, Z8 needs key 5.
11. **Z8's position 1 and the words.** 5.2.2 says "The Text act comes first". Envelopes rule 13 (as Agreements, §3 reports it) counts a Text act in the signer's sequence. So if ana wrote the words herself, her Terms could not be at position 1. The bytes are fine if the words are someone else's act. I record this only as a reading.
