//! Money's formats, beside their vectors (`tests/vectors.rs`): what the
//! library refuses to produce, and that no act of the older draft reads as
//! an act of the text.

use mor_core::agreements::old_money as old;
use mor_core::cbor::Value;
use mor_core::money::{
    kinds, types, Amount, At, Declared, Invoice, Paid, PayeePointer, Payload, Rail, Receipt,
    VaultEntry,
};

const H: [u8; 32] = [7; 32];
const AMOUNT: Amount = Amount { unit: H, value: 5 };

fn rail() -> Rail {
    Rail {
        module: H,
        address: vec![1],
    }
}

fn at(p: Payload) -> At {
    p.to_map().unwrap_err().at
}

/// What a format refuses to read, the library refuses to write, and what it
/// admits the library writes, though a rule refuses it (`mor_core::money::rules`).
#[test]
fn what_is_outside_a_format_is_never_produced() {
    let pointer = |version, previous, rails| {
        Payload::PayeePointer(PayeePointer {
            payee: H,
            version,
            previous,
            rails,
            text: H,
        })
    };
    for (version, previous) in [
        (1, None),
        (u64::MAX, Some(H)),
        (0, None),
        (0, Some(H)),
        (1, Some(H)),
        (2, None),
    ] {
        let p = pointer(version, previous, vec![rail()]);
        assert!(p.to_map().is_ok(), "{p:?}");
    }
    assert_eq!(at(pointer(1, None, vec![])), At::Field(3));
    assert_eq!(at(pointer(1, None, vec![rail(), rail()])), At::Field(3));
    let invoice = Invoice {
        payee: H,
        amount: AMOUNT,
        payer: None,
        serves: None,
        text: None,
    };
    assert!(Payload::Invoice(invoice).to_map().is_ok());
    let receipt = Receipt {
        rail_module: H,
        proof: vec![],
        amount: AMOUNT,
        paid: Paid::Refund { receipt: H },
        answers: None,
        text: None,
        refund_route: None,
    };
    assert!(Payload::Receipt(receipt).to_map().is_ok());

    let entry = VaultEntry {
        unit: H,
        module: H,
        source: vec![1],
    };
    let vault = |entries| Declared::Vault(entries).to_declaration(&H);
    assert!(vault(vec![entry.clone()]).is_ok());
    for bad in [vec![], vec![entry.clone(), entry]] {
        assert_eq!(vault(bad).unwrap_err().kind, kinds::VAULT);
    }
}

/// A key twice never survives the encoding; a payload built by hand with one
/// is refused all the same.
#[test]
fn a_key_twice_is_refused() {
    let h = || Value::Bytes(H.to_vec());
    let m = [(Value::Uint(0), h()), (Value::Uint(0), h())];
    let e = Payload::decode(types::INVOICE_END, &m).unwrap_err();
    assert_eq!(e.at, At::Field(0));
}

/// The numbers kept or left out make every act of the older draft fall
/// outside the formats of the text, and both its declarations read as none.
#[test]
fn nothing_of_the_older_draft_reads_as_the_text() {
    let amount = old::Amount { unit: H, value: 5 };
    let old_rail = old::Rail {
        module: H,
        address: vec![1],
    };
    let acts = [
        old::Payload::PayeePointer(old::PayeePointer {
            payee: H,
            version: 1,
            previous: None,
            rails: vec![old_rail],
        }),
        old::Payload::Obligation(old::Obligation {
            debtor: H,
            creditor: H,
            amount,
            pointer: H,
            agreement: None,
        }),
        old::Payload::Receipt(old::Receipt {
            rail: H,
            proof: vec![1],
            payer: None,
            payee: H,
            amount,
            fulfils: H,
            previous: None,
            forward: None,
            batch: None,
            purchase: None,
        }),
        old::Payload::Claim(old::Claim {
            rail: H,
            proof: vec![1],
            payee: H,
            amount,
            fulfils: H,
            disagrees: None,
            referral: None,
            refund: None,
            purchase: None,
            previous: None,
        }),
        old::Payload::Release(old::Release {
            obligation: H,
            against: vec![],
        }),
        old::Payload::PriceTag(old::PriceTag {
            priced: old::Priced::Bake(H),
            version: 1,
            previous: None,
            price: Some(amount),
            payee: H,
        }),
    ];
    for a in acts {
        let read = Payload::decode(a.type_(), &a.to_map());
        assert!(read.is_err(), "{a:?} reads as {read:?}");
    }
    let vault = old::vault_declaration(
        &H,
        &[old::VaultEntry {
            unit: H,
            rail_module: H,
            source: vec![1],
            limit: 0,
        }],
    );
    assert!(Declared::decode(vault.kind, &vault.value.unwrap()).is_err());
    assert_eq!((old::VAULT_KIND, old::CLOCK_KIND), (kinds::VAULT, 1));
    let clock = Declared::decode(old::CLOCK_KIND, &Value::Null);
    assert_eq!(clock.unwrap_err().kind, 1);
}
