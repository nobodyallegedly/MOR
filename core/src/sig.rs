//! Signatures (the MIR: Identity, §3, The signature schemes; the frame, §3 and
//! §8).
//!
//! | scheme | name | public key | signature | used by |
//! | --- | --- | --- | --- | --- |
//! | 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes, x-only | 64 bytes | the signing key |
//! | 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | the chain key |
//!
//! These two are the founding schemes, and every verifier implements both.
//! **Scheme 3 is named and not given**: nothing here signs or verifies under
//! it. A scheme named by a specification's fingerprint is not an identity's.
//! So an act signed under 3 or a hash is invalid, and none is unchecked for its
//! scheme ([`check_act`]). Which of an identity's keys a scheme is tied to is
//! checked where the key is read ([`crate::identity::rules`]).
//!
//! An act's signature signs the 32-byte act id. Under scheme 2 it is made in
//! FIPS 205's pure mode, with no pre-hash, with the context string `MOR`.
//!
//! Schnorr is the `k256` crate (RustCrypto); SLH-DSA is the `fips205` crate
//! (IntegrityChain), adopted by Nobody, allegedly on condition that the tests check every
//! SLH-DSA signature against a second, independent implementation.
//!
//! Signing is here too, for tests and for the clients through WebAssembly.
//! Like the rest of the library it never draws randomness: the caller gives
//! the keys' seeds and any auxiliary randomness.

use crate::act::{Scheme, Signature};
use crate::answers::{Ground, Part};
use crate::hash::{tag, tagged_hash_parts, Hash};
use fips205::slh_dsa_sha2_128s as s128;
use fips205::traits::{KeyGen, SerDes, Signer, Verifier};

/// The FIPS 205 context string every MOR SLH-DSA signature uses.
pub const SLH_CONTEXT: &[u8] = b"MOR";

/// Schnorr over secp256k1 (BIP-340): the signing key's.
pub const SCHNORR: Scheme = Scheme::Founding(1);
/// SLH-DSA-SHA2-128s: the chain key's.
pub const SLH_128S: Scheme = Scheme::Founding(2);

/// Whether a signature is good over 32 bytes, under the key and the scheme it
/// names. Of an act's signature, ask [`check_act`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Valid,
    /// Wrong key or signature length, a key that is not a key, or a
    /// signature that does not verify.
    Invalid,
    /// Under no founding scheme: 3, which is not given, or a specification's
    /// fingerprint, which this library implements none of. That can be said only
    /// of a signature inside a payload.
    Unknown,
}

/// The public key and signature lengths of a founding scheme.
pub fn lengths(scheme: &Scheme) -> Option<(usize, usize)> {
    match scheme {
        Scheme::Founding(1) => Some((32, 64)),
        Scheme::Founding(2) => Some((s128::PK_LEN, s128::SIG_LEN)),
        _ => None,
    }
}

/// Why an act's signature makes the act invalid. The act's own bytes decide each
/// of these, so none is unchecked: "no act is unchecked for its scheme" (the
/// frame, §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Under no founding scheme: "a signature whose scheme is 3 or a hash is
    /// invalid" (the frame, §3).
    Scheme(Scheme),
    /// "A key or a signature of a founding scheme whose length is not the
    /// table's makes the act invalid" (Identity, §3): the key's.
    KeyLength,
    /// The same, of the signature.
    SignatureLength,
    /// It does not verify over the act id under the key it names (Identity,
    /// rule 5).
    DoesNotVerify,
}

impl From<Fault> for Ground {
    fn from(f: Fault) -> Self {
        let frame = |why| Ground::new(Part::Frame.at("§3"), why);
        let identity = |at, why| Ground::new(Part::Identity.at(at), why);
        match f {
            Fault::Scheme(Scheme::Founding(3)) => {
                frame("signed under scheme 3, which is named and not given")
            }
            Fault::Scheme(Scheme::Founding(_)) => {
                frame("signed under a number that names no founding scheme")
            }
            Fault::Scheme(Scheme::Spec(_)) => frame(
                "signed under a scheme named by a hash, which is no scheme of an identity's key",
            ),
            Fault::KeyLength => identity(
                "§3",
                "its signature's key is not of the length its scheme sets",
            ),
            Fault::SignatureLength => {
                identity("§3", "its signature is not of the length its scheme sets")
            }
            Fault::DoesNotVerify => {
                identity("rule 5", "its signature is not valid for the key it names")
            }
        }
    }
}

/// Check an act's signature: a founding scheme, the lengths it sets, and that it
/// verifies over the act id. That the key is one of the signer's is Identity's
/// rules 1, 7 and 8.
pub fn check_act(sig: &Signature, act_id: &Hash) -> Result<(), Fault> {
    let (key, signature) = lengths(&sig.scheme).ok_or(Fault::Scheme(sig.scheme))?;
    if sig.key.len() != key {
        return Err(Fault::KeyLength);
    }
    if sig.sig.len() != signature {
        return Err(Fault::SignatureLength);
    }
    let verifies = match sig.scheme {
        SCHNORR => verify_schnorr,
        _ => verify_slh,
    };
    if verifies(&sig.key, &sig.sig, act_id) {
        Ok(())
    } else {
        Err(Fault::DoesNotVerify)
    }
}

/// Verify a signature over 32 bytes, under the scheme it names.
pub fn verify(sig: &Signature, msg: &Hash) -> Verdict {
    match check_act(sig, msg) {
        Ok(()) => Verdict::Valid,
        Err(Fault::Scheme(_)) => Verdict::Unknown,
        Err(_) => Verdict::Invalid,
    }
}

/// The lengths are checked before ([`check_act`]): `k256` panics on another.
fn verify_schnorr(key: &[u8], sig: &[u8], msg: &Hash) -> bool {
    use k256::schnorr::{Signature as S, VerifyingKey};
    let (Ok(key), Ok(sig)) = (VerifyingKey::from_bytes(key), S::try_from(sig)) else {
        return false;
    };
    key.verify_raw(msg, &sig).is_ok()
}

fn verify_slh(key: &[u8], sig: &[u8], msg: &Hash) -> bool {
    let (Ok(key), Ok(sig)) = (key.try_into(), sig.try_into()) else {
        return false;
    };
    s128::PublicKey::try_from_bytes(key).is_ok_and(|key| key.verify(msg, sig, SLH_CONTEXT))
}

/// A scheme's bytes, as a hash over a key takes them in: its number without
/// leading zeros, one byte for every number given, or a fingerprint's 32 bytes.
pub fn scheme_bytes(scheme: &Scheme) -> Vec<u8> {
    match scheme {
        Scheme::Founding(n) => n
            .to_be_bytes()
            .into_iter()
            .skip_while(|b| *b == 0)
            .collect(),
        Scheme::Spec(h) => h.to_vec(),
    }
}

/// The chain key commitment: the tagged hash, tag `MOR/safety`, of the scheme's
/// bytes followed by the key's (Identity, §3). The scheme is a signature's, "the
/// scheme having been checked to be 2".
pub fn chain_key_commitment(scheme: &Scheme, key: &[u8]) -> Hash {
    tagged_hash_parts(tag::CHAIN_KEY, &[&scheme_bytes(scheme), key])
}

// ---------------------------------------------------------------- signing

/// A Schnorr signing key (BIP-340), from its 32-byte secret.
#[derive(Clone)]
pub struct SchnorrKey(k256::schnorr::SigningKey);

impl SchnorrKey {
    /// Fails only if the secret is zero or not below the group order.
    pub fn from_secret(secret: &[u8; 32]) -> Option<Self> {
        k256::schnorr::SigningKey::from_bytes(secret).ok().map(Self)
    }

    /// The 32-byte x-only public key.
    pub fn public(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes().into()
    }

    /// Sign an act id. `aux` is BIP-340's auxiliary randomness; the caller
    /// draws it fresh (zeros are allowed and deterministic).
    pub fn sign(&self, act_id: &Hash, aux: &[u8; 32]) -> Signature {
        let s = self.0.sign_raw(act_id, aux).expect("BIP-340 signing");
        Signature {
            scheme: SCHNORR,
            key: self.public().to_vec(),
            sig: s.to_bytes().to_vec(),
        }
    }
}

/// A chain key: an SLH-DSA-SHA2-128s key pair.
#[derive(Clone)]
pub struct SlhKey(s128::PrivateKey);

impl SlhKey {
    /// A key pair from FIPS 205's three 16-byte seeds (`slh_keygen_internal`).
    pub fn from_seeds(sk_seed: &[u8; 16], sk_prf: &[u8; 16], pk_seed: &[u8; 16]) -> Self {
        Self(s128::KG::keygen_with_seeds(sk_seed, sk_prf, pk_seed).1)
    }

    /// The 32-byte public key: `pk_seed || pk_root`.
    pub fn public(&self) -> [u8; 32] {
        self.0.get_public_key().into_bytes()
    }

    /// The commitment that must precede this key's use.
    pub fn commitment(&self) -> Hash {
        chain_key_commitment(&SLH_128S, &self.public())
    }

    /// Sign an act id, context `MOR`. With `opt_rand` absent the signature is
    /// deterministic (FIPS 205's `opt_rand = pk_seed`); otherwise it is
    /// hedged with the caller's 16 fresh bytes.
    pub fn sign(&self, act_id: &Hash, opt_rand: Option<&[u8; 16]>) -> Signature {
        let mut rng = GivenBytes(opt_rand.map(|r| r.to_vec()).unwrap_or_default());
        let sig = self
            .0
            .try_sign_with_rng(&mut rng, act_id, SLH_CONTEXT, opt_rand.is_some())
            .expect("SLH-DSA signing");
        Signature {
            scheme: SLH_128S,
            key: self.public().to_vec(),
            sig: sig.to_vec(),
        }
    }
}

/// A "random" source that yields exactly the bytes the caller supplied, so
/// the library itself never draws randomness.
struct GivenBytes(Vec<u8>);

impl rand_core::RngCore for GivenBytes {
    fn next_u32(&mut self) -> u32 {
        unimplemented!("SLH-DSA draws bytes only")
    }
    fn next_u64(&mut self) -> u64 {
        unimplemented!("SLH-DSA draws bytes only")
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.try_fill_bytes(dest)
            .expect("opt_rand has the wrong length")
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        if dest.len() > self.0.len() {
            let code = core::num::NonZeroU32::new(rand_core::Error::CUSTOM_START).unwrap();
            return Err(rand_core::Error::from(code));
        }
        let rest = self.0.split_off(dest.len());
        dest.copy_from_slice(&self.0);
        self.0 = rest;
        Ok(())
    }
}

impl rand_core::CryptoRng for GivenBytes {}
