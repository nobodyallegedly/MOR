//! # mor-core
//!
//! The MOR core library: the building blocks every act is made of, and the
//! identity-chain checks, exactly as the MIR drafts define them.
//!
//! Part 1 (roadmap step 2):
//!
//! - [`cbor`]: deterministic CBOR, strict both ways (Identity, "Encoding").
//! - [`hash`]: SHA-256 and BIP-340 style tagged hashes (Identity, "Hashes").
//! - [`act`]: the act, its outside and locked inside, act ids, the inside
//!   commitment, sealing and opening, and sequence checks (Envelopes).
//! - [`lock`]: XChaCha20-Poly1305 locking (Envelopes).
//! - [`text`]: canonical text, with Unicode 17.0 normalization (Text).
//! - [`mmr`]: running summaries, a Merkle mountain range (Envelopes, "Sequences").
//!
//! Part 2 (roadmap step 3):
//!
//! - [`sig`]: signature schemes 1 to 3 (Schnorr, SLH-DSA 128s and 128f),
//!   chain key commitments (Identity, "Signature schemes").
//! - [`merkle`]: a home's receipt log, RFC 9162 trees and proofs (Identity,
//!   "Log summary").
//! - [`identity`]: the Identity MIR's act formats, home rules and the
//!   checks that need no other act.
//! - [`chain`]: which identity-chain act counts, and the standing of every
//!   other act (Identity, "Verification procedures", "Validity rules").
//!
//! Every part's answers on one act (the MIR, `docs/mir/next/MIR.md`; the
//! frame, §2, §3 and §5):
//!
//! - [`answers`]: the answers contract: the words of the frame's list, each
//!   with its ground; the record of one act, every part's answers apart and
//!   none folded into another; and what a verifier holds. Money's rules answer
//!   in its types, and [`chain::Verifier::record`] gives it for an act held.
//!
//! Money (the MIR's Money part, `docs/mir/next/MIR.md`):
//!
//! - [`money`]: the formats of the four types (payee pointer, invoice,
//!   receipt, invoice end) and of the three declarations (vault, routing,
//!   custody), and the answer "not a Money act".
//! - [`money::rules`]: the rules of Money's §4 that an act's own bytes, its
//!   outside and the Text act its route names decide. No rule that reads
//!   another act, or a rail Module's answer, is there yet. An older draft's
//!   Money, which the older Agreements module alone rests on, is
//!   [`agreements::old_money`].
//!
//! Agreements (roadmap step 5a, reworked to Agreements draft 7):
//!
//! - [`agreements`]: the Agreements MIR's exact formats (terms with marks, areas and the
//!   constitutional change rule; signatures; resignations; records; grants
//!   within areas), the powers a clone needs (tiers), and the checks a
//!   collective needs, judged on its own sequence (F109): which agreement
//!   is in force for an act, and whether its areas' holders consented.
//!
//! Agreements from scratch (draft 24; `docs/agreements-from-scratch/encoding-1.md`):
//!
//! - [`agreements_new`]: the bytes of the new acts (Terms, Statement, and the
//!   report as a proposal), strict both ways, and the checks the bytes alone
//!   allow. Beside the earlier module, which it neither reads nor changes.
//!
//! Development (F268):
//!
//! - [`development`]: what a specification declares that the library
//!   reads: a cMIP that checks proofs of delivery (field 12).
//!
//! Written against core v18, Identity draft 10, Envelopes draft 6, Text
//! draft 6, Agreements draft 7 and Development draft 5.

pub mod act;
pub mod answers;
pub mod cbor;
pub mod chain;
pub mod development;
pub mod envelopes;
pub mod money;
pub mod hash;
pub mod identity;
pub mod agreements;
pub mod agreements_new;
pub mod lock;
pub mod merkle;
pub mod mmr;
pub mod sig;
pub mod text;
pub mod textual;
pub mod xwing;

pub use act::{Act, ActError, Inside, Outside};
pub use hash::{tagged_hash, Hash};
