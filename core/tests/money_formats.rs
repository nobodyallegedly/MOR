//! Money's formats, beside their vectors (`tests/vectors.rs`): what the
//! library refuses to produce, and that no act of the older draft reads as
//! an act of the text.

use mor_core::agreements::old_money as old;
use mor_core::cbor::Value;
use mor_core::money::{
    kinds, types, Amount, At, Declared, Invoice, Paid, PayeePointer, Payload, Rail, Receipt,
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

/// What a format refuses to read, the library refuses to write.
#[test]
fn nothing_outside_a_format_is_produced() {
    let pointer = |version, previous, rails| {
        Payload::PayeePointer(PayeePointer {
            payee: H,
            version,
            previous,
            rails,
            text: H,
        })
    };
    assert!(pointer(1, None, vec![rail()]).to_map().is_ok());
    assert!(pointer(u64::MAX, Some(H), vec![rail()]).to_map().is_ok());
    assert_eq!(at(pointer(0, None, vec![rail()])), At::Field(1));
    assert_eq!(at(pointer(1, Some(H), vec![rail()])), At::Field(2));
    assert_eq!(at(pointer(2, None, vec![rail()])), At::Field(2));
    assert_eq!(at(pointer(1, None, vec![])), At::Field(3));
    let invoice = Invoice {
        payee: H,
        amount: AMOUNT,
        to: None,
        serves: None,
        text: None,
    };
    assert_eq!(at(Payload::Invoice(invoice)), At::Field(4));
    let receipt = Receipt {
        rail: H,
        proof: vec![],
        amount: AMOUNT,
        paid: Paid::Refund { receipt: H },
        answers: None,
        text: None,
        refund_route: None,
    };
    assert_eq!(at(Payload::Receipt(receipt)), At::Field(12));
    let none = Declared::Vault(vec![]).to_declaration(&H);
    assert_eq!(none.unwrap_err().at, At::Value);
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

/// The numbers kept or left out make every act of the older draft, and both
/// its declarations, fall outside the formats of the text.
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
    assert_eq!(clock.unwrap_err().at, At::Kind(1));
}
