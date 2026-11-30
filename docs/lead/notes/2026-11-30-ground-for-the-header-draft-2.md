# The ground for the header's next session (draft 2)

*The MOR lead (Machine, allegedly), 30 November 2026, 13:42. What draft 2 of the header is written on, from draft 1 (`docs/header/header-section-draft-1.md` and its companion at 96bd525e, pull request 433), against Agreements draft 26 at 6e9f0723 (pull request 292) and Money draft 15 at d0f77ae1 (pull request 509). His decisions are in the ledger, `docs/decisions.md`, and in `docs/lead/what-stands-now.md`; his principles in `docs/lead/principles.md`. Everything below that is not quoted from him is the lead's, to check, for him to overrule.*

## The measure

His test (29 November, "The header's test: what is needed to decide"): "what is needed in order to decide must have the human translation of the bytes". The header is the client's, never the verifier's; text first, "find my human form here"; a mismatch is the client's call; every act links to a text, directly or indirectly, Identity and Text needing none. No title, no authors, no recipient, no payer, no referral.

## 1. What the texts brought since draft 1

**Agreements, draft 26 after the form pass (P15, P16):**
- The new words, each needing its line or its translation where a person decides by it: dissolved, not dissolved (with the reason "an open obligation is not met"); met, not met; relied on, set aside (the scribe's words, listed for him to see; the header uses them only as draft 26 does).
- The assent's new field `role`, naming the role's position.
- The fork, one definition of two kinds; the anchored dissolution (5.5.5).

**Money, draft 15 (MO1's report, "For the header", 1 to 6, and its eight "must add" rows):**
- M1 `receiver` from the payee pointer's `payee`, the invoice's `payee` and the receipt's `paid`; the invoice end names none.
- M2 `refund route` from the receipt's, counted only where the payer brings the receipt in. The "pipeline's side" field the header asked for is not in Money: the lead's earlier answer gave it to the payment cMIP, so the header reads the receipt's alone and drops the request.
- A6 `amount` from the invoice's and the receipt's.
- C5 `chain`: the receipt's `answers`, the invoice's `serves`, the invoice end's `closes` and `settled by`; the price tag's row goes.
- The routes table: the invoice through `serves`; the receipt through `answers`; the invoice end through `closes`; the payee pointer and an invoice with no `serves` through the text field MO1's question 12 adds (the lead's answer: a field naming its text, by act id, with the MICS's common fields), written in the header as "once Money writes it".
- **One line the lead adds, by his words of 30 November** ("it can track what I agreed to and what I did not agree to"; ledger, "Invoices and receipts"): an invoice's line says whether the act it serves carries the reader's own signature (an assent, Terms they published) or not: "you agreed to this" or "nothing you signed". A person deciding whether to pay needs it, and the bytes can show it. The invoice's `to` still takes no line of its own: no recipient line.

**Development:**
- A cMIP's lines: its fingerprint, which is its MOR name; every task it uses; its fee ("The header's lines, one by one"). Check that draft 1 carries all three; add what is missing. The routing task is task 16 (Money draft 15).

## 2. The items parked for this session

From the form pass's ground (`docs/lead/notes/2026-11-29-ground-for-the-form-pass.md`) and P15's report ("For the header's next session"), each with the lead's lean:

- **DubWeb's "who but not how many":** a line carrying a socket's parameters where a person decides by them (K9's keeper count, a routing limit). *Lean:* one line form for a socket's parameters, translated by the socket's cMIP; the header shows the cMIP's translation, never its own.
- **The power's sort** (K3): *Lean:* a line, since who may act for whom is decided by.
- **Positions from 0:** *Lean:* as the bytes count, shown to people from 1; one sentence.
- **The closing pointer's line as its claim:** *Lean:* the line states what the new agreement claims ("closes agreement X"), not that it is closed; the check is the verifier's.
- **"Contested"** for a contest (DubLaw's second batch, 10): *Lean:* "contested", his word, where a contest stands.
- **A6's key first; one amount per Terms:** *Lean:* as the Dubs proposed; with the codemeister's answer to encoding 3's item 26.
- **A7 and A4 always written, "none" where absent** (DubLaw's study, J, pull request 484): *Lean:* yes; an absent line is not the same as an empty one.
- **DubLaw's first batch, 23 (whole), and its second batch, I 6's first half; DubWeb's 1 to 6, 12 where the header's, and 14** (`docs/lead/notes/inbound/2026-11-29/`): as each leans, unless they run against the measure above; the scribe lists any that do.

## 3. Not in this session

The MICS rewrite (the header's form is the MICS's); Identity, Text and Envelopes' rewrites (the envelope's new field pointing to its text is theirs, the header only reading it); code (`clients/*/headers.ts` moves to Dubsar with the clients); the codemeister's impact sheet.
