//! One-hop key encapsulation used by the KEM Sphinx header.
//!
//! Every scheme maps a public key and 64 bytes of sender randomness to a ciphertext and a 32-byte shared secret.
//! Randomness is passed in so tests and benches can be deterministic; production callers draw it from the OS.

use ml_kem::{FromSeed, MlKem768};
use sha3::{Digest, Sha3_256};
use shake::{ExtendableOutput, Shake256, Update, XofReader};
use x25519_dalek::{PublicKey, StaticSecret};

/// A KEM as seen by one mix hop.
pub trait HopKem {
    /// Short label used in tables.
    const NAME: &'static str;
    /// Ciphertext length in bytes; one of these rides in the header per hop.
    const CT_LEN: usize;
    /// Public key length in bytes (what a directory publishes per node).
    const PK_LEN: usize;
    type Pk;
    type Sk;
    /// Deterministic key generation from a 32-byte seed.
    fn keygen(seed: &[u8; 32]) -> (Self::Sk, Self::Pk);
    /// Encapsulate to `pk` with the given randomness; writes `CT_LEN` bytes into `ct`.
    fn encap(pk: &Self::Pk, rand: &[u8; 64], ct: &mut [u8]) -> [u8; 32];
    /// Decapsulate `ct` (exactly `CT_LEN` bytes). Never fails: a malformed or tampered ciphertext yields an
    /// unrelated secret, which the header MAC then rejects.
    fn decap(sk: &Self::Sk, ct: &[u8]) -> [u8; 32];
}

/// X25519 as a KEM: ephemeral public key as ciphertext, shared secret SHA3-256(label || dh || ct || pk).
/// Hashing ct and pk binds the secret to the exact ciphertext bytes, so a re-encoded u-coordinate (the ignored top
/// bit) yields a different secret instead of a second packet with the same keys.
pub struct X25519Kem;

const X25519_KEM_LABEL: &[u8] = b"pq-sphinx-lab x25519 kem v1";

impl HopKem for X25519Kem {
    const NAME: &'static str = "X25519";
    const CT_LEN: usize = 32;
    const PK_LEN: usize = 32;
    type Pk = PublicKey;
    /// The node keeps its own public key next to the secret, so decapsulation is one X25519 and one hash.
    type Sk = (StaticSecret, PublicKey);

    fn keygen(seed: &[u8; 32]) -> ((StaticSecret, PublicKey), PublicKey) {
        let sk = StaticSecret::from(*seed);
        let pk = PublicKey::from(&sk);
        ((sk, pk), pk)
    }

    fn encap(pk: &PublicKey, rand: &[u8; 64], ct: &mut [u8]) -> [u8; 32] {
        let mut e = [0u8; 32];
        e.copy_from_slice(&rand[..32]);
        let eph = StaticSecret::from(e);
        let epk = PublicKey::from(&eph);
        ct.copy_from_slice(epk.as_bytes());
        let dh = eph.diffie_hellman(pk);
        x25519_combine(dh.as_bytes(), epk.as_bytes(), pk.as_bytes())
    }

    fn decap(sk: &(StaticSecret, PublicKey), ct: &[u8]) -> [u8; 32] {
        let mut c = [0u8; 32];
        c.copy_from_slice(ct);
        let dh = sk.0.diffie_hellman(&PublicKey::from(c));
        x25519_combine(dh.as_bytes(), &c, sk.1.as_bytes())
    }
}

fn x25519_combine(dh: &[u8; 32], ct: &[u8; 32], pk: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha3_256::new();
    Digest::update(&mut h, X25519_KEM_LABEL);
    Digest::update(&mut h, dh);
    Digest::update(&mut h, ct);
    Digest::update(&mut h, pk);
    h.finalize().into()
}

/// ML-KEM-768 (FIPS 203) through RustCrypto `ml-kem`. The decapsulation key holds the expanded form.
pub struct MlKem768Kem;

type MlDk = ml_kem::ml_kem_768::DecapsulationKey;
type MlEk = ml_kem::ml_kem_768::EncapsulationKey;

impl HopKem for MlKem768Kem {
    const NAME: &'static str = "ML-KEM-768";
    const CT_LEN: usize = 1088;
    const PK_LEN: usize = 1184;
    type Pk = MlEk;
    type Sk = MlDk;

    fn keygen(seed: &[u8; 32]) -> (MlDk, MlEk) {
        let mut s = [0u8; 64];
        let mut xof = Shake256::default();
        xof.update(b"pq-sphinx-lab ml-kem-768 keygen v1");
        xof.update(seed);
        xof.finalize_xof().read(&mut s);
        MlKem768::from_seed(&s.into())
    }

    fn encap(pk: &MlEk, rand: &[u8; 64], ct: &mut [u8]) -> [u8; 32] {
        let mut m = [0u8; 32];
        m.copy_from_slice(&rand[..32]);
        let (c, k) = pk.encapsulate_deterministic(&m.into());
        ct.copy_from_slice(&c);
        k.into()
    }

    fn decap(sk: &MlDk, ct: &[u8]) -> [u8; 32] {
        use ml_kem::Decapsulate;
        let c = ml_kem::Ciphertext::<MlKem768>::try_from(ct).expect("ciphertext length is CT_LEN");
        sk.decapsulate(&c).into()
    }
}

/// X-Wing (draft-connolly-cfrg-xwing-kem, crate `x-wing` 0.1.1, which implements draft 06) used as shipped: the
/// decapsulation key is the 32-byte seed and every decapsulation re-runs the key expansion (ML-KEM-768 key
/// generation plus one X25519 base multiplication).
pub struct XWingSeedKem;

impl HopKem for XWingSeedKem {
    const NAME: &'static str = "X-Wing (seed key, crate as shipped)";
    const CT_LEN: usize = x_wing::CIPHERTEXT_SIZE;
    const PK_LEN: usize = x_wing::ENCAPSULATION_KEY_SIZE;
    type Pk = x_wing::EncapsulationKey;
    type Sk = x_wing::DecapsulationKey;

    fn keygen(seed: &[u8; 32]) -> (Self::Sk, Self::Pk) {
        use x_wing::Decapsulator;
        let sk = x_wing::DecapsulationKey::from(*seed);
        let pk = sk.encapsulation_key().clone();
        (sk, pk)
    }

    fn encap(pk: &Self::Pk, rand: &[u8; 64], ct: &mut [u8]) -> [u8; 32] {
        let (c, k) = pk.encapsulate_deterministic(&(*rand).into());
        ct.copy_from_slice(&c);
        k.into()
    }

    fn decap(sk: &Self::Sk, ct: &[u8]) -> [u8; 32] {
        use x_wing::Decapsulate;
        let c = x_wing::Ciphertext::try_from(ct).expect("ciphertext length is CT_LEN");
        sk.decapsulate(&c).into()
    }
}

/// X-Wing with the decapsulation key expanded once at node start (draft section 5.2, `expandDecapsulationKey`) and
/// kept in memory. Same ciphertexts and shared secrets as [`XWingSeedKem`]; the tests check this on the crate's
/// published vectors and on random encapsulations.
pub struct XWingCachedKem;

pub struct XWingExpanded {
    sk_m: MlDk,
    sk_x: StaticSecret,
    pk_x: PublicKey,
}

const X_WING_LABEL: &[u8; 6] = br"\.//^\";

impl XWingExpanded {
    /// `expandDecapsulationKey(sk)`: SHAKE256(sk, 96); ML-KEM-768 seed d || z = bytes 0..64, X25519 key = 64..96.
    pub fn expand(sk: &[u8; 32]) -> Self {
        let mut e = [0u8; 96];
        let mut xof = Shake256::default();
        xof.update(sk);
        xof.finalize_xof().read(&mut e);
        let mut seed = [0u8; 64];
        seed.copy_from_slice(&e[..64]);
        let (sk_m, _pk_m) = MlKem768::from_seed(&seed.into());
        let mut x = [0u8; 32];
        x.copy_from_slice(&e[64..]);
        let sk_x = StaticSecret::from(x);
        let pk_x = PublicKey::from(&sk_x);
        XWingExpanded { sk_m, sk_x, pk_x }
    }
}

impl HopKem for XWingCachedKem {
    const NAME: &'static str = "X-Wing (expanded key cached)";
    const CT_LEN: usize = x_wing::CIPHERTEXT_SIZE;
    const PK_LEN: usize = x_wing::ENCAPSULATION_KEY_SIZE;
    type Pk = x_wing::EncapsulationKey;
    type Sk = XWingExpanded;

    fn keygen(seed: &[u8; 32]) -> (XWingExpanded, Self::Pk) {
        let (_, pk) = XWingSeedKem::keygen(seed);
        (XWingExpanded::expand(seed), pk)
    }

    fn encap(pk: &Self::Pk, rand: &[u8; 64], ct: &mut [u8]) -> [u8; 32] {
        XWingSeedKem::encap(pk, rand, ct)
    }

    fn decap(sk: &XWingExpanded, ct: &[u8]) -> [u8; 32] {
        use ml_kem::Decapsulate;
        let c_m = ml_kem::Ciphertext::<MlKem768>::try_from(&ct[..1088]).expect("1088-byte ML-KEM part");
        let ss_m = sk.sk_m.decapsulate(&c_m);
        let mut ct_x = [0u8; 32];
        ct_x.copy_from_slice(&ct[1088..1120]);
        let ss_x = sk.sk_x.diffie_hellman(&PublicKey::from(ct_x));
        let mut h = Sha3_256::new();
        Digest::update(&mut h, ss_m.as_slice());
        Digest::update(&mut h, ss_x.as_bytes());
        Digest::update(&mut h, ct_x);
        Digest::update(&mut h, sk.pk_x.as_bytes());
        Digest::update(&mut h, X_WING_LABEL);
        h.finalize().into()
    }
}
