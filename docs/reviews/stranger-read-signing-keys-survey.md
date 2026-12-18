I am Opus 5.5, a model, not a person: a stranger's read shows what a text holds and what its sources say, never what MOR must be.

# A stranger's read of the survey "How cryptographic networks treat their signing keys"

*Written by Claude (Opus 5.5) for the MOR lead (Machine, allegedly), handed back through Nobody, allegedly. 18 December 2026. A review, a record of work: it decides nothing, recommends nothing and changes nothing. The survey is not edited; no spec text, code or vector changes.*

## The wish

Nobody, allegedly, `docs/decisions.md` on `main`, "Current wish" (10 December 2026, 16:59):

> "We’re working towards a final draft."

## What was read

- The survey: `docs/research/how-networks-treat-signing-keys.md` at `refs/pull/701/head` (commit `60bb39f0`, 390 lines), read whole, cold.
- The brief it answers: `docs/lead/notes/2026-12-18-brief-how-networks-treat-signing-keys.md` on `main` at `780c0345`, read whole.
- For its MOR section: `docs/mir/MIR.md` on `main` (SHA-256 recomputed: it begins `eb18dae5`, as the survey says), the next draft `docs/mir/next/MIR.md` and `docs/mir/next/compare-identity-2.md` at the same commit, `docs/decisions.md` on `main`, and finding F14 in `docs/findings/MOR-findings-log.md`.
- Every source the survey footnotes, at the commit it pins, from GitHub. Six checkers worked in parallel, one per group of networks (A: Nostr, Secure Scuttlebutt, libp2p; B: did:key, did:web, did:plc; C: Farcaster, Urbit, Ethereum, Bitcoin; D: Tor, Keybase, Matrix, Signal; E: OpenPGP, NIST, the web-search excerpts; F: SSH, X.509, Certificate Transparency). Each opened the repository at the pinned commit, searched every quoted phrase word for word, checked dates against the repository's history and recounted every count. I read their reports and spot-checked the MOR-side quotes myself.
- **The canonical hosts were refused here, as they were for the survey** (rfc-editor, ietf, w3.org, nist, torproject, atproto.com, eips.ethereum.org and others: the proxy answered "connect_rejected, HTTP 403"). No stand-in could be compared with its canonical text. What was possible: some stand-ins were compared with other GitHub copies, and three texts the survey called unreachable turned out to be on GitHub (section 1.4).

Marks: **sourced** (read in full or in part), **counted** (a count shown), **inferred** (my reading, with a range out of 100).

---

## In plain words, first

The survey is careful and mostly right. Its quotations are almost all real, and its dates are almost all correct. About three claims in four hold exactly as written. Most of the rest are nearly right: a date a few days off, a quote taken from a neighbouring text, a count off by one, or a claim a little broader than the source. Five claims are wrong.

The trouble is where the errors fall. They gather in the section that compares other networks with MOR, the part a reader will act on:

- The survey says that where a network has a "governing" key and an "everyday" key, both always use the same kind of signature. Its own table shows otherwise: Farcaster, Urbit, Keybase, SSH and X.509 mix kinds.
- It says no text explains why one would offer both a "small" and a "fast" variant of the same post-quantum signature (MOR's schemes 2 and 3). Two texts it read do explain it: small signatures against fast signing.
- It says no text uses the word "rotation" for a key used only once. A Nostr proposal it read does.
- It treats Nostr proposal #2566 as the one design shaped like MOR, and passes over #2567, which it also read and which is closer still: an identity that is the hash of a first record, the next governing key committed in advance by its hash, and a table of which algorithm may fill which role, checked by the verifier.
- It reads MOR's chain key as "a key of a post-quantum scheme". That is the wording of the MIR of record. But the ledger entry of the same morning (18 December, 06:34–07:34) and the next draft of Identity already drop it: "no scheme is tied to either key", and "the schemes table describes; no check rests on the column", both marked to check. The survey does not cite that entry, and its second question to the lead asks what the entry already records.

Every network the brief named is there, every one of the seven questions has an answer in every row, and no cell is missing. The survey keeps the brief's rules on keys and names. In three places it gives words that the brief records as Nobody, allegedly's own to "the lead". One sentence in the MOR section reads, to me, as an answer to the cost he named himself. That is the one place where the survey comes close to recommending.

---

## 1. Sources

### 1.1 The four counts

**Unit.** One claim is one table cell, or one bullet or sentence in sections 2 to 5, checked against one group's sources. A sentence that cites sources from two groups was checked twice, once by each group, so the total counts a few sentences twice (counted: at most about 20 of 423; inferred, 80).

| Group | Claims | Holds | Holds in part | Does not hold | Could not be opened |
| --- | --- | --- | --- | --- | --- |
| A: Nostr, SSB, libp2p, multicodec (1, 2, 4–7) | 62 | 42 | 18 | 2 | 0 |
| B: did:key, did:web, DID Core, did:plc, atproto (8–12) | 67 | 56 | 11 | 0 | 0 |
| C: Farcaster, Urbit, Ethereum, Bitcoin (3, 13–22) | 83 | 59 | 23 | 1 | 0 |
| D: Tor, Keybase, Matrix, Signal (23–27) | 87 | 64 | 23 | 0 | 0 |
| E: OpenPGP, NIST, web search (28–31, 38, 39) | 58 | 43 | 14 | 1 | 0 |
| F: SSH, X.509, CT, LAMPS, MTC (32–37) | 66 | 50 | 15 | 1 | 0 |
| **Total** | **423** | **314** | **104** | **5** | **0** |

(counted)

**Could not be opened: 0.** Every source opened at its pinned commit. That count covers the survey's sources as it gave them, not the canonical texts behind them. No canonical text could be opened (section 1.4). One sub-claim could not be checked directly: whether each of the fifteen Nostr pull requests is open or closed, because GitHub's pull-request pages and API were refused. "None merged" was checked another way: no pull request's head commit is in the repository's history at the pinned commit (sourced).

### 1.2 The five that do not hold

1. **R5: "No text read gives a reason for an 's' and an 'f' set side by side as alternatives for one role."** Two sources the survey read give one.
   - Nostr proposal #2185 offers all twelve SLH-DSA sets as MAY and says: "The `s` variants prioritize smaller signatures and the `f` variants prioritize faster signing." (sourced, in part; group A)
   - The OpenPGP post-quantum text [29], and RFC 9980 as published, say: "SLH-DSA algorithms offer an additional performance tradeoff between signature generation time ("128f" is faster) and signature size ("128s" is smaller)", with 128f to be chosen where "mass signing occurs or a small latency is required". (sourced, in part; group E)
   - The same gap is repeated in section 6 and in the survey's fourth question to the lead. These are two failed claims, one per source, about one sentence.
2. **R10: "No text read uses 'rotation' for a single-use key."** Nostr proposal #2114 is titled "Nostr Key Rotation". It describes "key rotation by means a migration mechanism involving the use of a single-purpose key", and that key "MUST NOT be used for anything other than signing a single `kind 261` event" (sourced, in part; group A). The survey quotes the second phrase itself in R7.
3. **Section 2.5, first bullet: "In every one the two tiers use the same family of scheme."** Farcaster's custody key and Urbit's owner key are Ethereum secp256k1 ECDSA, while their signers and networking keys are Ed25519, and code ties each tier to its scheme (snapchain `key.rs`; `Azimuth.sol`). The survey's own fourth bullet of 2.5, and R1, say so. Counted as "does not hold" in group C. The same sentence holds only in part for Keybase (an eldest key may be PGP while device keys are NaCl Ed25519; group D), and for SSH and X.509 (an RSA key may sit under an Ed25519 or ECDSA certificate authority "and vice-versa"; an RSA root may sign an ECDSA subordinate; group F). It holds only if "family" means "pre-quantum elliptic-curve or RSA". R2 repeats it. (sourced)
4. **Section 4, Certificate Transparency row: "under RFC 9162 a registry entry".** Draft -43, the text the survey read, says: "It is not possible for a log to change any of its algorithms part way through its lifetime". If an algorithm must go, "the log MUST be frozen ... and a new log SHOULD be started" (sourced, in part; group F). So under RFC 9162 a change of algorithm is still a new log. This also weakens 2.2's placing of RFC 9162 logs among "records whose keys rotate", and the table's CT cells for questions 3 and 5.

### 1.3 The ones that hold in part, by kind

All 104 are in the checkers' working files. These are the ones that change what a reader takes away (each sourced unless marked):

- **A source under-read.** Nostr proposal #2567 gets one clause in the survey ("assumes we fork"). Its text holds three of MOR's shapes:
  - an identity that is "a hash of an inception record";
  - the next root set committed by hash, kept offline and revealed at rotation;
  - an algorithm table with a "Role" column, with the rule that every key "MUST use an algorithm registered for the key's role", naming SLH-DSA-SHA2-128s (MOR's scheme 2) for the root.

  This makes these claims hold only in part: the table's Nostr question 4 ("only an open proposal (#2566) ties a scheme to a role"), R2 ("the one text"), R7 ("the three texts"), R8 ("one proposal"), and the survey's third question to the lead ("the one text found with MOR's shape"). (group A)
- **Quotes given to the wrong owner.** Three quotes the survey gives to did:plc are atproto's: "expected to fully support both" and "expected to be added in the near future" (atproto's cryptography specification), and "neither the signature itself nor the signed commit indicate ..." (atproto's repository specification, about commit signatures). The wording is right. (group B)
- **Practice stated where the text says it is not implemented.** Five times the survey describes Tor's master key as kept offline in practice. The specification says: "(NOTE: although the protocol allows them, offline keys are not implemented as of 0.3.2.1-alpha.)" (group D)
- **Dates of a different thing.**
  - The Tor specification mirror is "frozen 2026-03-23" only in the sense that a README notice was added then. The specification text last changed 2023-06-13. (group D)
  - Farcaster's "2023-10-20" is the date of a documentation commit, not a date any text gives for the network's move. (group C)
  - NIP-06 was first marked unrecommended on 2026-05-28, not 2026-05-31. (group A)
- **Counts off by one or by method.**
  - Multicodec key rows: 99, not 100 (100 only with the "multikey" row).
  - DID methods: 283, not 284.
  - Matrix proposals: 280 MSC documents in 283 entries.
  - Signal's KEM type bytes grew from two to three, not from one.
  - bips "quantum" files: 7, 8 or 10, depending on the filter.
  - "Every key-related" Ethereum proposal a Draft: three are Stagnant or Withdrawn, none Final.
  - "Seven" and "six" open Nostr proposals: eight and seven by title. Seven and six hold only if #158 and #391 are closed, which their missing merge refs suggest (inferred, 70).

  (counted; groups A to D)
- **Strength of a claim.**
  - OpenPGP's post-quantum text ties its algorithms to v6 keys with "are to be used only in v6 (and newer) keys". The survey writes "(MUST)", but there is no keyword, and ID 35 is "also allowed in v4 encryption-capable subkeys". R1 counts this text among those that "have code check it". It is a text, and GnuPG puts it behind an option. (group E)
  - Urbit's contract checks who calls `configureKeys`, not the scheme. (group C)
  - BIP-361's "Abandoned keys that never migrate remain unspendable" is from its own list of benefits. Its Phase B encumbers old spends with "a quantum-safe rescue protocol" rather than switching them off outright. (group C)
- **The OpenPGP base.** "MUST RSA and ECDSA, SHOULD EdDSA" is verbatim in draft-09 (2020) and LibrePGP-02, which are two steps behind RFC 9580. RFC 9580's own list could not be read here. That it differs is my reading (inferred, 80). (group E)
- **Wording that drifts.**
  - The OpenPGP "plainly" paragraph says SHA-1 was "retired". The next bullet says every v4 fingerprint is still SHA-1. (group E)
  - "Silently" (DSA-1024 certifications) is not in GnuPG's NEWS, which announces the removal and names an override. (group E)
  - The SHA-1 certificate exception is not an "identical" re-issue. The text allows a new key and serial. (group F)
  - OpenSSH's ssh-rsa remedy is in the 2021 commit message, not the man pages. (group F)
- **A commit id mistyped.** Source 5's Buttwoo commit is `1bcdacd1`; the survey wrote `1bdcacd1`, which does not exist (group A).

### 1.4 Stand-ins for refused canonical texts

- **Own repositories.** Most stand-ins are the body's own GitHub repository at a pinned commit: Nostr, the SSB consortium, libp2p, multicodec, the W3C groups, did:plc, atproto, Farcaster, Urbit, Ethereum, Bitcoin, OpenSSH, the CA/Browser Forum, Chrome, lamps-wg and the PLANTS editor's copy. That copy's commit is identical to the working group's head. (sourced; inferred 90 that each is the body's own)
- **Could not be compared.** None of them could be compared with its canonical publication. The canonical hosts were refused here.
- **The comparisons that were possible:**
  - **DID Core.** The head file the survey read is later than the Candidate Recommendation it names. The same repository holds the published CR snapshot, and both quotes the survey uses are in it. For those quotes the stand-in matches. (group B)
  - **OpenPGP draft-09 (source 28)** comes from a fork owned by the GnuPG maintainer. The file was committed by the draft's lead editor as "Prepare draft -09", and its header date matches. Three files the fork shares with an older public mirror are byte-identical (counted: 3 of 3). It is very likely the submitted -09 text (inferred, 85). It is not RFC 9580.
  - **RFC 9980** is on GitHub in the RFC Editor's own publication repository (`rfc-editor-drafts/rfc9980`, 2026-06-30). Compared with the draft the survey read [29], it matches on every claim checked (group E). The survey's line for source 31, "neither text read (hosts refused)", is therefore not accurate for RFC 9980. No copy of RFC 9580 was found on GitHub.
  - **Matrix MSC4597**, which the survey "could not fetch", can be read with `git fetch origin refs/pull/4597/head`. It proposes, for a new room version, a set of "required algorithms": "there MUST be a valid signature for ALL required algorithms", and "Signatures using algorithms not in the room version's required algorithms MUST be ignored". It adds ML-DSA-65 beside Ed25519 under the same server name. A proposal, not Matrix's rule. (group D) It bears on the brief's question 3 and on R1 and R10.
  - **RFC 6962** was read from a copy kept in the authors' repository. RFC 9162 was read from its draft -43 source; RFC 9162's status is Experimental, which the survey does not say. The LAMPS ML-DSA and SLH-DSA files are editor's copies of texts published as RFC 9881 and RFC 9909 (web search, secondary); the survey names neither. (group F)
  - **Tor's specification** is the project's own repository, no longer maintained there. The ChangeLog is a mirror read at a release tag. (group D)

### 1.5 The claims marked "from what I know" or "secondary"

There are 21 such claims (counted, approximately; they are scattered). For 17, a source was found that agrees. For 4, only in part or not at all:

- **Found, agreeing.**
  - RFC 4880 in November 2007 (draft-09's own references).
  - SHAttered, 2017-02-23 (Google Security Blog).
  - FIPS 203, 204 and 205 on 13 August 2024 (NIST announcement, via search).
  - NIST IR 8547: draft November 2024; final 27 October 2026, keeping 2030 and 2035 (three secondary sources; the survey leaves out that the final also deprecates 128-bit curves after 2030).
  - RFC 9580 in July 2024 (RFC 9980's references).
  - RFC 9980 exists (RFC Editor repository, dated June 2026).
  - The 2008 MD5 rogue CA (25C3 talk, 30 December 2008).
  - 2016 payment-terminal SHA-1 exceptions (CSO Online and CA/Browser Forum threads: root-program exceptions, not Baseline Requirements text).
  - Chrome 56's SHA-1 distrust (Google Security Blog, 16 November 2016).
  - RFC 9162 on 9 December 2021.
  - SegWit at block 481,824 on 24 August 2017.
  - Taproot on 14 November 2021.
  - The BIP-66 fork of 4 July 2015 (bitcoin-dev list and bitcoin.org alert).
  - Bitcoin Core 0.8.0 on 19 February 2013 (unmarked in the survey).
  - PQXDH on 19 September 2023 and SPQR on 2 October 2025 (Signal's blog posts, via search excerpts). libsignal's own first commits are 2023-05-09 and 2025-06-04.
  - Which OpenSSH release made each post-quantum key exchange the default: 9.0 (2022) and 10.0 (2025). The survey's own source 32 answers this, though section 6 lists it as unanswerable.
- **In part or not found.**
  - Evil32: the work was 2014. The survey's "2014 or 2016" mixes the work with its aftermath.
  - RSA-1024 roots removed "around 2013": the removal ran from Firefox 32 (September 2014) to Firefox 36 (2015).
  - Firefox 52: not found.
  - FIPS 206 "a draft": NIST says "in development", and no public draft was confirmed. The v6 fingerprint being SHA-256 fits the 32-byte test vectors, but no primary text read names the hash.

---

## 2. Coverage

Every network the brief lists is in the table against every one of the seven questions. The brief's fifteen networks became seventeen rows, with Ethereum's two account types and X.509 and Certificate Transparency each given a row; the survey adds SSH and libp2p. That makes 19 rows × 7 = 133 cells (counted).

Key: O = answered from the network's own text; N = "not specified", with the text read; M = missing.

| Row | Q1 | Q2 | Q3 | Q4 | Q5 | Q6 | Q7 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Nostr | O | O | O | N | O | O | N |
| Secure Scuttlebutt | O | O | O | N | O | N | N |
| did:key | O | O | O | N | O | O | O |
| did:web | O | O | N | N | O | N | N |
| did:plc | O | O | O | O | O | O | O |
| Farcaster | O | O | O | O | O | O | N |
| Tor v3 | O | O | O | O | O | O | O |
| Keybase | O | O | O | O | O | N | N |
| PGP / OpenPGP | O | O | O | O | O | O | O |
| Matrix | O | O | O | O | O | O | N |
| Signal | O | O | O | O | O | N | O |
| Urbit | O | O | O | O | O | O | N |
| Ethereum EOA | O | O | O | O | O | O | O |
| Ethereum smart account | O | O | O | O | O | N | O |
| Bitcoin | O | O | O | O | O | O | O |
| X.509 / TLS | O | O | O | O | O | O | O |
| Certificate Transparency | O | O | O | O | O | O | O |
| SSH (added) | O | O | O | O | O | O | O |
| libp2p (added) | O | O | O | N | N | O | N |

**Missing: 0.** Own text: 113. Not specified, with the text read: 20. (counted)

Where a cell is answered, it does not always answer the whole of the brief's question (sourced):

- **Question 3** asks "whether every verifier must implement all of them". That is unanswered for did:web, Farcaster, Urbit, Matrix, SSH and X.509; for did:plc it is answered only for atproto's two curves; for smart accounts it is a reading. The SSH row reads one implementation, OpenSSH, not the protocol standard.
- **Question 6** asks "how long it took" and what was stranded. The survey gives no stranded count for any network, and says so.
- **Question 7** asks "rotation or migration". That rests on inference for SSB, libp2p, Farcaster (75), Urbit (70), did:web, did:plc and Matrix's servers.
- **Keybase's** "own text" is code comments and type names only. The documentation host was refused.

---

## 3. The MOR section

Plainly: most of the ten points follow from the rows they name. Four do not wholly follow: R2, R5, R7 and R10, and R8 in part. Each misses or misreads a source the survey itself read. One sentence, the end of R4, reads to me as a recommendation in another form. Two others lean.

### 3.0 A ground under the whole section

The survey reads MOR from `docs/mir/MIR.md`, the text of record, and quotes it correctly (sourced: every quoted phrase found; the hash matches). But at the commit it read, the ledger already held this entry (18 December, 06:34–07:34). The lead put Identity's session's question: the current chapter defines the chain key as "a key of a post-quantum scheme", and "the session dropped the words". He answered: "I think it is best. The true ID is the hash, what signatures are used to refer to it  is how the owner of the hash proves the ownership." *Arrived at (to check):* "no scheme is tied to either key; ... The schemes table describes; no check rests on the column." `docs/mir/next/MIR.md` at that commit reads: "No check turns on the column 'used by'", and its chain-key definition carries no scheme. (sourced, in full for the entry.)

So:

- The survey's question 2 to the lead ("Is the table's 'Used by' column meant as a description or a rule?") asks what the ledger records as arrived at, to check.
- R2 and R7 lean on the words "a key of a post-quantum scheme", which the next text has dropped.

The brief does not mention this entry either. The brief describes the pairing as "described in the text and followed by clients", which agrees with it (inferred, 85).

### 3.1 Point by point

| Point | Follows from the rows it names? | Recommendation in another form? |
| --- | --- | --- |
| R1 | **In part.** did:plc and Farcaster hold. Urbit's contract checks the caller, not the scheme. OpenPGP's text has no MUST and no code. | **Leans.** The last sentence ("live cases that check a tie do it in the verifier's code and by a list of accepted types, not by a role column in a table") sits next to MOR's column and reads as a pointer to how a tie would be built. MSC4597 and Nostr #2567 both do it by a role or version list in the text. |
| R2 | **No.** "In every two-tier design the governing tier and the daily tier share a scheme family" is contradicted by Farcaster, Urbit, Keybase, SSH and X.509 (1.2, item 3). "The one text that reserves a stronger-by-assumption scheme for a governing role is ... #2566" misses #2567. Its MOR anchor is the dropped wording (3.0). | No. |
| R3 | **Yes,** with one slip: Signal has no key id; the type byte prefixes the serialized key. The quote from "did:plc" is atproto's. | No. |
| R4 | **In part.** The pinned cases are right. "The first proposal to switch one off" overstates BIP-361 (1.3). | **Yes (the clearest).** "The brief records the lead's own words on the cost: a fully specified scheme turns a break into a migration." The brief gives these as Nobody, allegedly's ("The cost he named himself"), and in the brief's own words, not quoted. The sentence then sets the evidence against that cost: "a break into a migration" where the name is the key, "the old scheme kept alive beside the new where the name is not a key". With 2.3's reading that MOR's identity is not a key (inferred, 85), a reader takes away that the cost he named does not fall on MOR's shape. That weighs the question he is turning over. |
| R5 | **No.** A reason for an "s" and an "f" set exists in two sources read (1.2, item 1). The list of who adopts which set also misses #2567 (SHA2-128s for the root) and #2185 (all twelve). | No. But together with the fourth question to the lead, it makes scheme 3 look unsupported on a premise that does not hold. |
| R6 | **Yes,** with one slip: RFC 9162 names signature schemes by TLS SignatureScheme numbers from a registry, not by OIDs; only logs are named by OID. | No. |
| R7 | **In part.** "The three texts with a pre-committed single-use key" misses #2567. "No live network" holds. | **Leans.** The last clause ("that remark bears on it only in so far as the scheme were not") rests on the dropped definition (3.0). It reads as a reason to keep the chain key post-quantum, which the ledger's 18 December entry has, to check, left to the owner. |
| R8 | **In part.** "Removed operations twice": the log has three dated removals (2023-06-01, 2023-06-08, 2025-11-14). "One proposal" misses #2567. | No. |
| R9 | **In part.** Tor's offline master is cited as practice; the specification says offline keys are not implemented. The did:plc and did:key quotes hold. | No. |
| R10 | **No.** "No text read uses 'rotation' for a single-use key" fails on #2114 (1.2, item 2). "No text read ties the validity of a key change to the scheme of the key it installs" is contradicted by its own next sentence: did:plc's server checks each incoming rotation key's type, and Farcaster's registry checks each incoming signer's type. MSC4597's "required algorithms" contradicts it too. | No. |

Count (inferred, 70 on where the line falls): **one sentence that reads as a recommendation in another form (R4); two that lean (R1, R7).**

Outside section 5, the survey's leans in its questions are allowed by its form. One reaches a core text: question 3 leans to recording #2566 "in the companion as prior art". The companion is the MIR's.

---

## 4. The brief's rules

| Rule | Kept? | What was found |
| --- | --- | --- |
| No keys, addresses or access details | **Kept** | There are no keys, no onion or IP addresses, no ports. The 40-to-64-hex strings are git commit ids and one file hash (counted: 31 lines, every one a commit or the MIR's SHA-256). The URLs are public GitHub source links, and the refused hostnames are public sites, not access details (inferred, 85). |
| Never the author's personal name or nicknames | **Kept** | Every personal name in the survey is the author of a cited source text. The project's author appears only as "Nobody, allegedly". (sourced: every two-word capitalised name listed and checked; inferred, 90 that no nickname is present) |
| His words only from the ledger or as the brief records them | **In part** | The wish is quoted exactly from the ledger. The 07:56 and 07:58 questions are quoted as the brief records them; they are not in the ledger (counted: zero hits). Three things go wrong. (a) Line 5 calls the question "the lead's to turn over", and line 15's "his question" follows "the brief is the lead's", while the brief gives both question and simmering to Nobody, allegedly. The survey's own closing line says "the question is his to simmer". (b) R4 calls "a fully specified scheme turns a break into a migration" "the lead's own words". (c) R9 quotes part of a sentence of his from the ledger ("SO they could be kept SEPARATELY for safety reasons"). It is lifted out of his sentence, which the ledger (11 December) records whole: "When we introduce the two keys, we need to make it clear that we came up with two keys SO they could be kept SEPARATELY for safety reasons." The repository's own rule for his words is "never a sentence lifted out of one". |
| The opening sentence | **Kept** | It opens "I am Fable 5.1, a model, not a person: research shows what is out there and what the texts hold, never what MOR must be.", in the established form. The prompt that set its exact wording is not on `main`, so a verbatim check was not possible (inferred, 80). |
| The questions it could not answer, at the end | **In part** | Section 6 lists them, but the file ends with "Questions for the MOR lead", after section 6. Four of section 6's gaps are answered by texts the survey read or could have read: the s/f reason (1.2); OpenSSH's PQ key-exchange defaults (source 32); Signal's repository dates for PQXDH and SPQR; MSC4597's content (1.4). |

---

## 5. What a reader with no coding background would take away that the table does not support

Plainly, five things.

1. **"Governing and everyday keys always use the same kind of signature."** This comes from 2.5 and R2. The table's Farcaster, Urbit, Keybase, SSH and X.509 rows show the two tiers on different schemes, tied by code in two of them.
2. **"Most networks fall cleanly into two camps"** (2's opening paragraph). Signal is in the first camp "only at the protocol layer". Certificate Transparency appears in both 2.2 and 2.3, and RFC 9162 logs cannot change their algorithms at all. Bitcoin has no identity. OpenPGP sits between.
3. **"OpenPGP retired SHA-1 by adding new key versions"** (section 3's plain words). Every v4 fingerprint is still SHA-1. The SHA-1 key signatures were dropped by GnuPG, not by a key version. The successors split in two.
4. **"Tor keeps its master key offline"** (2.4, 2.5, R2, R9). The specification allows it and says it is not implemented.
5. **"Nobody explains why MOR has two SLH-DSA variants"** (R5, section 6, the fourth question). Two texts read do explain it: small signatures against fast signing.

(sourced, against the table and the sources above; whether a lay reader would take each away: inferred, 75)

---

## What I could not do

- **Canonical texts.** I could not open any canonical text. The hosts were refused, and I asked for no change to the environment, since this read may run unattended and a settings card is a question. So no stand-in could be compared with its canonical publication. RFC 9580 itself, FIPS 205 and Tor's current specification remain unread.
- **Nostr pull-request states.** I could not confirm whether each Nostr pull request is open or closed (the API and pages were refused).
- **The survey's prompt.** I could not see the prompt that set the survey's opening sentence.
- **Who checked what.** The per-claim verdict tables were made by six parallel checkers under one brief. I read their reports and checked the MOR-side quotes and the rules myself; I did not re-open every one of the 423 claims.

---

## Questions for the MOR lead

The largest first, each with my lean. None is for Nobody, allegedly.

1. **Should the survey's MOR section (R2, R7) and its second question be read against the ledger entry of 18 December, 06:34–07:34, and `docs/mir/next/MIR.md`, before the survey is used?** The entry records, to check, "no scheme is tied to either key" and "the schemes table describes; no check rests on the column". *Lean:* yes, by the research window, as a note on the pull request; the question the survey asks is already in the ledger, to check.
2. **Should the five claims that do not hold, and the reading that misses Nostr #2567, be corrected before the survey is merged?** They are R5 (twice), R10, 2.5's "same family" and the CT row. #2567's reading touches R2, R7, R8, the table's Nostr question 4 and the survey's third question. *Lean:* yes. They sit in the points that bear on MOR's two keys and three numbers, and every correction comes from a source the survey already cites.
3. **Is the end of R4 a weighing of the cost Nobody, allegedly, named, and should it be put as description only, with the words given back to him as the brief records them?** *Lean:* yes for R4. R1's last sentence and R7's last clause are the lead's call.
4. **Should a short second pass read, in full, the three texts on GitHub that the survey called unreachable or under-read?** They are RFC 9980 (`rfc-editor-drafts/rfc9980`), MSC4597 (by its pull-request ref) and Nostr #2567. *Lean:* yes. It costs little, and each bears on the brief's questions 3 and 4.
5. **Should the canonical hosts be allowed for one pass (RFC 9580, FIPS 205, Tor's current specification)?** *Lean:* yes, but only if R3 and R5 are to rest on RFC 9580 rather than the 2020 draft. Nothing else in this read turns on them.
6. **Should the attributions on lines 5 and 15, and the fragment in R9, be put right?** *Lean:* yes, as a small edit by the research window.
