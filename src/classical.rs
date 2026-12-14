//! Classical Sphinx header (Danezis and Goldberg 2009) over X25519 with a blinded group element, in the same
//! shape as the KEM header so the two compare byte for byte: one 32-byte element alpha leads the header and each
//! hop blinds it for the next, so no per-hop ciphertext rides in beta.
//!
//!   header = alpha (32) || beta ((r - 1) * SLOT + FINAL) || gamma (32),  SLOT = flag (1) || addr (32) || gamma_next (32)
//!
//! The blinding factor hashes alpha and the shared secret (as in the Sphinx paper). This mirrors the layout of the
//! Apache-2.0 Sphinx in hisoka-io/nox (`crates/nox-crypto/src/sphinx/mod.rs`), with fixed 32-byte addresses.

use crate::sphinx::{
    beta_len, derive, filler, mac, xor_stream, Processed, ReplayCache, SphinxError, ADDR_LEN, FLAG_EXIT,
    FLAG_FORWARD, MAC_LEN,
};
use curve25519_dalek::montgomery::MontgomeryPoint;
use curve25519_dalek::scalar::Scalar;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use x25519_dalek::{PublicKey, StaticSecret};

pub const SLOT: usize = 1 + ADDR_LEN + MAC_LEN;

pub const fn header_len(hops: usize) -> usize {
    32 + beta_len(SLOT, hops) + MAC_LEN
}

fn blinding(alpha: &[u8; 32], ss: &[u8; 32]) -> Scalar {
    let mut h = Sha256::new();
    h.update(b"pq-sphinx-lab blind v1");
    h.update(alpha);
    h.update(ss);
    Scalar::from_bytes_mod_order(h.finalize().into())
}

pub fn keygen(seed: &[u8; 32]) -> (StaticSecret, PublicKey) {
    let sk = StaticSecret::from(*seed);
    let pk = PublicKey::from(&sk);
    (sk, pk)
}

/// Sender: `x_bytes` is the 32-byte ephemeral secret (reduced mod the group order).
pub fn build(
    path: &[(&PublicKey, [u8; ADDR_LEN])],
    dest: [u8; ADDR_LEN],
    x_bytes: [u8; 32],
) -> Result<Vec<u8>, SphinxError> {
    let r = path.len();
    if r == 0 {
        return Err(SphinxError::EmptyPath);
    }
    let beta_len = beta_len(SLOT, r);
    let mut x = Scalar::from_bytes_mod_order(x_bytes);
    let alpha0 = MontgomeryPoint::mul_base(&x).to_bytes();
    let mut alpha = alpha0;
    let mut keys = Vec::with_capacity(r);
    for (pk, _) in path {
        let ss = (MontgomeryPoint(pk.to_bytes()) * x).to_bytes();
        let b = blinding(&alpha, &ss);
        keys.push(derive(&ss));
        x *= b;
        alpha = MontgomeryPoint::mul_base(&x).to_bytes();
    }
    let rhos: Vec<[u8; 32]> = keys.iter().map(|k| k.rho).collect();
    let fill = filler(&rhos, beta_len, SLOT);

    let mut beta = vec![0u8; beta_len];
    beta[0] = FLAG_EXIT;
    beta[1..1 + ADDR_LEN].copy_from_slice(&dest);
    let open = beta_len - fill.len();
    xor_stream(&keys[r - 1].rho, &mut beta[..open]);
    beta[open..].copy_from_slice(&fill);
    let mut gamma = mac(&keys[r - 1].mu, &beta);

    for i in (0..r - 1).rev() {
        let mut next = vec![0u8; beta_len];
        next[0] = FLAG_FORWARD;
        next[1..1 + ADDR_LEN].copy_from_slice(&path[i + 1].1);
        next[1 + ADDR_LEN..SLOT].copy_from_slice(&gamma);
        next[SLOT..].copy_from_slice(&beta[..beta_len - SLOT]);
        xor_stream(&keys[i].rho, &mut next);
        gamma = mac(&keys[i].mu, &next);
        beta = next;
    }

    let mut out = Vec::with_capacity(header_len(r));
    out.extend_from_slice(&alpha0);
    out.extend_from_slice(&beta);
    out.extend_from_slice(&gamma);
    Ok(out)
}

/// Mix node: one X25519 for the secret, one scalar multiplication to blind alpha for the next hop.
pub fn process(
    sk: &StaticSecret,
    header: &[u8],
    hops: usize,
    seen: &mut ReplayCache,
) -> Result<Processed, SphinxError> {
    if hops == 0 {
        return Err(SphinxError::EmptyPath);
    }
    let beta_len = beta_len(SLOT, hops);
    let expected = header_len(hops);
    if header.len() != expected {
        return Err(SphinxError::Length { expected, got: header.len() });
    }
    let mut alpha = [0u8; 32];
    alpha.copy_from_slice(&header[..32]);
    let beta = &header[32..32 + beta_len];
    let gamma = &header[32 + beta_len..];

    let ss = sk.diffie_hellman(&PublicKey::from(alpha)).to_bytes();
    let k = derive(&ss);
    if mac(&k.mu, beta).ct_eq(gamma).unwrap_u8() != 1 {
        return Err(SphinxError::Mac);
    }
    if !seen.insert(k.tag) {
        return Err(SphinxError::Replay);
    }

    let mut ext = vec![0u8; beta_len + SLOT];
    ext[..beta_len].copy_from_slice(beta);
    xor_stream(&k.rho, &mut ext);
    let mut addr = [0u8; ADDR_LEN];
    addr.copy_from_slice(&ext[1..1 + ADDR_LEN]);
    match ext[0] {
        FLAG_FORWARD => {
            let next_alpha = (MontgomeryPoint(alpha) * blinding(&alpha, &ss)).to_bytes();
            let mut h = Vec::with_capacity(expected);
            h.extend_from_slice(&next_alpha);
            h.extend_from_slice(&ext[SLOT..SLOT + beta_len]);
            h.extend_from_slice(&ext[1 + ADDR_LEN..SLOT]);
            Ok(Processed::Forward { next_addr: addr, header: h, tag: k.tag })
        }
        FLAG_EXIT => Ok(Processed::Exit { dest: addr, tag: k.tag }),
        f => Err(SphinxError::Flag(f)),
    }
}
