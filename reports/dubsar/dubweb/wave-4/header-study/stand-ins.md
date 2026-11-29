# The header study's stand-ins (DubWeb W4-E)

*DubWeb, 29 November 2026. Author: Nobody, allegedly. Every place where `map.md`, `study.mjs` or `study-web.md` rests on a layer that is not ready: Text, Envelopes, Money and Development. Each is a stand-in, not a rule and not a cMIP; each is built on a draft, not a frozen core; and each is **not to be used bare**, as draft 26's warning has it (his words, 28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." This study writes no cMIP, so no stand-in here plugs into a task; each names the header line it fills in for and the rewrite it waits for.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

## S1. The words a Terms act finds (Text; lines C4 and every "words state")

- **What stands in.** In the round, `body.words` is a fingerprint of the words' bytes (encoding 2, E5 and E8: the work hash, marked [lead]; the kit gave SHA-256 too). The script finds the words by trying both hashes over every public text act, and over canonical CBOR words posted in hex inside a text act (DubPay W4-H's finding, the shower work's words).
- **What header draft 1 has instead.** "Agreements, Terms: directly, by `body`", where draft 26's `body` names a Text act by its act id.
- **Waits for.** Text's rewrite and draft 26's encoding (encoding 3) in use: then the route is one act id, and nothing is tried.
- **What rests on it.** Every "words state" count, and the scope itself: 200 of 260 Terms are in scope because one of three fingerprints found their words (`study.json`, `scope.wordsReachedBy`).

## S2. Envelopes' lines V1 to V5 (Envelopes)

- **What stands in.** The mapping of V1 to V5 to Envelopes draft 12's bake (type 0, media fields 0, 1, 3, 5) and key delivery (type 1, fields 0 and 2), as header draft 1 gives them.
- **Waits for.** Envelopes' rewrite, which gives the bake its route to a text ("none today: a field naming its text, by act id", header draft 1, the routes).
- **What rests on it.** Only the statement "no field in the round": the round held no bake and no public key delivery. The "words only" counts of V1 to V5 read the Terms' words by pattern and rest on no Envelopes field.

## S3. Money's lines M1, M2, A6 and the payments column (Money; DubPay's lines)

- **What stands in.** M1 read from Terms key 10 `receiver` (encoding 2, E12), which header draft 1 calls the field "today" until "the field the Money rewrite gives"; M2 and A6 read only in words, since the round had no Money act (Money draft 14's payment claim field 7 and amounts) and Terms have no amount key (encoding 3, open item 21). A payment is a bank invoice of the hosts' simulation (`_research/postman/bank-state.json`), tied to Terms when its memo names them by 8 hex or more: the bank is the hosts' stand-in for Money, not a Money act. Prices and receivers are read with DubPay W4-H's patterns, ported.
- **Waits for.** Money's redraft (the handover: "the two pots and their keys stay, routing to a cMIP; the referral field and the purchase version go") and draft 26's `amount` key.
- **What rests on it.** Every M1, M2 and A6 count and every payment row in `study.json`. DubPay reads them; DubWeb gives the counts only.

## S4. The D group (Development; lines D1, D3, D4)

- **What stands in.** A cMIP in the round is a text act; its fingerprint is the spec hash the hosts' kit computes over `{0: kind 0, 1: creator, 9: text}` (`read.mjs`, `specContent`), or a text act's act id; one fingerprint (61bcdb5b…, 69 entries) is neither and is counted "not reachable by bytes". Header draft 1 wants a Development act whose route reaches the specification's Text act (the lead's answer 2), and reads D3 from Development field 2 (tasks) and D4 from field 7 (fee).
- **Waits for.** Development's rewrite: "a Development act type naming its specification's Text act, by act id" (header draft 1, the routes); the handover's Development items ("the header's cMIP lines, … a specification as a Text act").
- **What rests on it.** D1's "reach" and its agree counts by bytes; the statement that D3 and D4 have no field in the round; the counts beside them of cMIP texts that state a task or name a fee, which a tool could not read as fields.
