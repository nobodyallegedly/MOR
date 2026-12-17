//! The WebAssembly crate's surface: every name it exports to JavaScript,
//! compared with the list kept below, so that a change to the surface cannot
//! pass unseen. A name added, removed or renamed in `src/` fails this test
//! until the list is changed with it, in the same pull request.
//!
//! The names are read from the crate's source, the way `wasm-bindgen` gives
//! them: a function marked `#[wasm_bindgen]` at the top of a file exports its
//! `js_name` (or its Rust name); a struct so marked exports a class; every
//! `pub fn` of an `impl` so marked exports a method of that class, a method
//! marked `constructor` being listed as `Class.constructor`. The source is
//! read as rustfmt writes it (items at the start of a line, an `impl`'s
//! methods four spaces in), with no new dependency and no browser, so the test
//! runs under `cargo test --workspace --locked`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The surface as it stands. Free functions by their JavaScript name; the
/// class and its methods as `Class` and `Class.method`.
const SURFACE: &[&str] = &[
    "Verifier",
    "Verifier.add",
    "Verifier.addWithKey",
    "Verifier.bakeUploader",
    "Verifier.bindingStatus",
    "Verifier.constructor",
    "Verifier.failedToReach",
    "Verifier.foundAtHome",
    "Verifier.held",
    "Verifier.latest",
    "Verifier.link",
    "Verifier.moneyVault",
    "Verifier.places",
    "Verifier.priceTag",
    "Verifier.quorum",
    "Verifier.resolve",
    "Verifier.status",
    "Verifier.succession",
    "actId",
    "cborDecode",
    "cborEncode",
    "chainKeyFromSeeds",
    "checkText",
    "contestPayload",
    "declarationPayload",
    "decodeSpec",
    "describeAct",
    "encryptionKeyPayload",
    "forkSettlementPayload",
    "formEncode",
    "formRead",
    "formWithHints",
    "keyDeliveryPayload",
    "lockMedia",
    "makeChainSignature",
    "makeEveryday",
    "makeGenesis",
    "makeRotation",
    "mirFileHash",
    "mirHash",
    "moneyDestination",
    "moneyPayload",
    "moneyRead",
    "newEncryptionSecret",
    "newSigningSecret",
    "newTestChainKey",
    "nfc",
    "noticePayload",
    "openMedia",
    "openSealed",
    "openWithKey",
    "pickupTag",
    "publicationPayload",
    "purchaseContestPayload",
    "randomBytes",
    "readKeyDelivery",
    "readPublication",
    "recordPayload",
    "resignationPayload",
    "routesPayload",
    "runningSummary",
    "seal",
    "sealedParts",
    "settlementRequestPayload",
    "signaturePayload",
    "signingPublic",
    "vaultDeclaration",
    "vaultOf",
    "vowContestPayload",
    "workHash",
    "xwingDecapsulate",
    "xwingEncapsulate",
    "xwingPublic",
];

/// The value of `js_name = …` in an attribute, if it has one.
fn js_name(attr: &str) -> Option<String> {
    let rest = &attr[attr.find("js_name")? + "js_name".len()..];
    let rest = rest.trim_start().strip_prefix('=')?.trim_start();
    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    (!name.is_empty()).then_some(name)
}

/// The identifier after `keyword` in `line` (`fn`, `struct`, `impl`).
fn ident_after(line: &str, keyword: &str) -> Option<String> {
    let rest = line.split_once(&format!("{keyword} "))?.1;
    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    (!name.is_empty()).then_some(name)
}

/// Every name one source file exports.
fn exports_of(source: &str, out: &mut BTreeSet<String>) {
    // At the top of the file: the last `#[wasm_bindgen…]` seen, still waiting
    // for its item. Inside a marked impl: its class, and the attributes
    // waiting for the next method.
    let mut pending: Option<String> = None;
    let mut class: Option<String> = None;
    let mut method_attrs: Vec<String> = Vec::new();
    for line in source.lines() {
        if let Some(c) = &class {
            if line == "}" {
                class = None;
                continue;
            }
            let Some(inner) = line.strip_prefix("    ") else { continue };
            if inner.starts_with(' ') {
                continue;
            }
            if inner.starts_with("#[") {
                method_attrs.push(inner.to_string());
            } else if inner.starts_with("pub fn ") {
                let attr = method_attrs.iter().find(|a| a.starts_with("#[wasm_bindgen"));
                let skipped = attr.is_some_and(|a| a.contains("skip"));
                if !skipped {
                    let name = if attr.is_some_and(|a| a.contains("constructor")) {
                        "constructor".to_string()
                    } else {
                        attr.and_then(|a| js_name(a))
                            .or_else(|| ident_after(inner, "fn"))
                            .expect("a method's name")
                    };
                    out.insert(format!("{c}.{name}"));
                }
                method_attrs.clear();
            } else if !inner.starts_with("///") && !inner.starts_with("//") && !inner.is_empty() {
                method_attrs.clear();
            }
            continue;
        }
        if line.starts_with("#[wasm_bindgen") {
            pending = Some(line.to_string());
            continue;
        }
        let Some(attr) = &pending else { continue };
        if line.starts_with("#[") || line.starts_with("///") || line.starts_with("//") {
            continue;
        }
        if line.starts_with("impl ") {
            class = Some(ident_after(line, "impl").expect("an impl's type"));
        } else if line.contains("struct ") {
            let name = ident_after(line, "struct").expect("a struct's name");
            out.insert(js_name(attr).unwrap_or(name));
        } else if line.contains("fn ") {
            let name = ident_after(line, "fn").expect("a function's name");
            out.insert(js_name(attr).unwrap_or(name));
        } else {
            panic!("an item marked #[wasm_bindgen] this test does not read: {line}");
        }
        pending = None;
    }
}

#[test]
fn the_exported_names_are_the_kept_list() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<_> = fs::read_dir(&src)
        .expect("wasm/src")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut found = BTreeSet::new();
    for f in &files {
        exports_of(&fs::read_to_string(f).expect("a source file"), &mut found);
    }
    let kept: BTreeSet<String> = SURFACE.iter().map(|s| s.to_string()).collect();
    assert_eq!(kept.len(), SURFACE.len(), "the kept list names something twice");
    let added: Vec<_> = found.difference(&kept).collect();
    let gone: Vec<_> = kept.difference(&found).collect();
    assert!(
        added.is_empty() && gone.is_empty(),
        "the WebAssembly surface changed.\n exported, not in the list: {added:?}\n in the list, not exported: {gone:?}"
    );
}
