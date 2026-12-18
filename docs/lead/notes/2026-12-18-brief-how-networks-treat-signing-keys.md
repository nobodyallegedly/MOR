# Brief for the research window: how cryptographic networks treat their signing keys (the lead's, 18 December)

*The lead's. A brief, not a decision. He asked (18 December, 07:56): "What is out there? Nostr specified the key and made it the id. What are other cryptographic networks doing with their signing keys?" and (07:58): "I believe it is worth the tokens, everything rests on the ID layer." Nothing in this brief or in what the research returns is a decision; he is exploring one question and has said it needs simmering.*

## What he is turning over

Identity's keys in MOR today: the identity is the hash of its genesis; a signing key signs everyday acts; a chain key, committed in advance and used once, signs rotations. Three founding schemes are specified and checked (1 Schnorr on secp256k1; 2 SLH-DSA-SHA2-128s; 3 SLH-DSA-SHA2-128f); a fourth may be named by the fingerprint of a specification, and is unchecked until a verifier implements it. Nothing ties a scheme to a key: the pairing "signing key on 1, chain key on 2 or 3" is described in the text and followed by clients, and no verifier refuses a chain key on scheme 1. Scheme 3 came in by a stamped review report (finding F14: "128s recommended, 128f permitted") with no reason recorded.

The question he is exploring, not deciding: whether Identity's schemes should be fully specified (an identity's keys on founding numbers only, every verifier checking identical things, because Identity and Text are the layers every client implements), and if so whether the chain key needs one scheme or two. The cost he named himself: a fully specified signing scheme turns a break into a migration, which is what the MOR2 case study is for.

## What the research answers

For each network below, from its own specification or reference implementation, with the source and its date:

1. **What is the identity?** A public key, a hash of something, a number in a registry, a record.
2. **How many keys does an identity have, and what does each do?** One key for everything; a cold key that governs and a daily key that signs; delegated signers; device keys.
3. **Which signature schemes are allowed, and how many?** Pinned to one; a short closed list; open by identifier. Where more than one, how a verifier learns which one an identity uses, and whether every verifier must implement all of them.
4. **Is any scheme tied to a kind of key?** (A cold key that must be of a stronger scheme, say.) Checked by verifiers, or recommended to clients?
5. **Rotation and recovery.** Can keys change without changing the identity? Who signs the change? Is there a recovery window, a social recovery, an offline key, none?
6. **What happened when a scheme aged?** For the older networks (PGP, SSH, TLS certificates, Bitcoin's script versions, Tor v2 to v3): how the change of algorithm went, what broke, what was stranded, how long it took.
7. **Post-quantum plans.** What each network has published about moving its keys to post-quantum schemes, and whether its design makes that a rotation or a migration.

## The networks

The pattern matters more than the count; cover these at least: Nostr; Secure Scuttlebutt; `did:key` and `did:web`; AT Protocol's `did:plc` (rotation keys against signing keys; two schemes by multikey prefix; the recovery window); Farcaster (custody key and signers); Tor onion services v3 (offline identity key, descriptor-signing keys); Keybase sigchains (device keys, paper keys); PGP (master key and subkeys; algorithm agility); Matrix (cross-signing master key, device keys); Signal (identity key, prekeys); Urbit's Azimuth (ownership, management and spawn proxies); Ethereum externally owned accounts against smart accounts (ERC-4337); Bitcoin (keys per output, no identity; Taproot's key path); Certificate Transparency and X.509 as the case of algorithm agility at scale. Add any network whose design bears on the question and say why.

## How to report

A document in `docs/research/`, on a branch, one pull request, research only: a table of the networks against the seven questions; then, in plain words, the patterns (the key is the identity; the identity is a record and keys rotate under it; a key with a recovery path), which networks pinned their schemes and which left them open, and what the open ones paid; then what in the survey bears on MOR's two keys and three numbers, each point marked as the research's reading, with no recommendation. Every claim with its source and date; where a source could not be reached, say so rather than fill the gap. Nothing in it is a decision; it ends with the questions it could not answer.

## Rules

The research window's standing rules. No keys, addresses or access details. Never the author's personal name or nicknames: write "Nobody, allegedly". Quote only from the ledger, never from exchanges; this brief is the lead's and is cited as such. Model per his guide: Fable 5.1 for research.
