# mor-wasm

The core library for the TypeScript clients, through WebAssembly (roadmap step 5). Every act a client makes or judges goes through the core library's own code: CBOR, hashes, signatures, the identity checks, X-Wing and sealed containers. The clients only fetch, store and show.

**The core alone.** Since 14 December 2026 this crate depends on `mor-core` and nothing else of MOR: no cMIP and no Module. The bindings that needed one (the default control cMIP, the payment cMIP, the Lightning and on-chain rail Modules, the anchoring, conversion and split cMIPs, the air-gapped Module's split chain keys, and `onchainKey`, the on-chain rail Module's key), and every binding that judged Agreements through the control cMIP the binding held, are in the Dubsar repository's copy of this crate, which holds it whole. This crate's last version with them is on MOR's main at commit `bbec00f`, with the history of every change an app saw, under "For the Dubsar Suite" in this file.

Hashes cross the boundary as lowercase hex strings, larger data as `Uint8Array`. Unlike the core library, the bindings draw fresh randomness from the platform (`crypto.getRandomValues`), except where the caller passes it (sealing, so that the tests can re-make every key exchange with a second implementation).

## Agreements: not to be used bare

> **Warning.** The Agreements bindings left here (the payload makers, `readPublication`, `publicationPayload`) are the core's formats and nothing more. Nobody, allegedly, on this version of Agreements: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". An app that makes or reads Agreements acts does so under a cMIP, with the cMIP's own code, never with these bindings alone.

This crate makes and reads Agreements' acts and computes nothing about them: dividing a stake, a split's running count and reading a control model's answer left with the judgments for the Dubsar repository, as did `readGrant`, the grant being gone from the core's texts.

## What it exports

- **CBOR, hashes, text:** `cborDecode`, `cborEncode`, `actId`, `describeAct`, `checkText`, `nfc`, `decodeSpec`, `mirHash`, `mirFileHash`, `runningSummary`, `formEncode`, `formRead`, `formWithHints`.
- **Keys and identity chains:** `randomBytes`, `newSigningSecret`, `signingPublic`, `newTestChainKey`, `chainKeyFromSeeds`, `makeGenesis`, `makeRotation`, `makeChainSignature`, `makeEveryday`, `routesPayload`.
- **Envelopes, X-Wing, sealing, media:** `newEncryptionSecret`, `xwingPublic`, `xwingEncapsulate`, `xwingDecapsulate`, `pickupTag`, `encryptionKeyPayload`, `keyDeliveryPayload`, `readKeyDelivery`, `openWithKey`, `seal`, `sealedParts`, `openSealed`, `workHash`, `lockMedia`, `openMedia`.
- **Money's formats:** `moneyPayload`, `moneyRead`, `vaultOf`, `vaultDeclaration`, `moneyDestination`.
- **Agreements' formats** (see the warning above): `signaturePayload`, `resignationPayload`, `settlementRequestPayload`, `forkSettlementPayload`, `noticePayload`, `contestPayload`, `vowContestPayload`, `purchaseContestPayload`, `declarationPayload`, `recordPayload`, `publicationPayload`, `readPublication`.
- **The class `Verifier`:** its constructor, `add`, `addWithKey`, `status`, `bindingStatus`, `resolve`, `quorum`, `succession`, `latest`, `held`, `places`, `link`, `foundAtHome`, `failedToReach`, `bakeUploader`, `priceTag`, and `moneyVault`.

## Build

`scripts/build-wasm.sh`, from anywhere, runs both steps below and writes the JavaScript glue into `target/wasm-bindgen`:

```
cargo build -p mor-wasm --release --target wasm32-unknown-unknown --locked
wasm-bindgen --target web --remove-producers-section --out-dir <folder> target/wasm32-unknown-unknown/release/mor_wasm.wasm
```

with `wasm-bindgen-cli` of the version pinned in `Cargo.toml` (0.2.129). For a reproducible build, the build machine's folders are replaced in the compiled file (`--remap-path-prefix`: this repository becomes `/mor`, Cargo's home `/cargo`), so that the same Rust and wasm-bindgen versions give the same bytes on any machine, in any folder (roadmap step 10a).
