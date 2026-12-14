//! KEM Sphinx header (Stainton, "Post Quantum Sphinx", IACR ePrint 2023/1960, KEM variant): the sender
//! encapsulates once to every hop; the first ciphertext leads the header, each later one rides in the previous
//! hop's routing slot, encrypted under that hop's stream key and covered by its MAC.
//!
//! Layout for a fixed path length `r` and ciphertext length `C`:
//!   header = ct_0 (C) || beta ((r - 1) * SLOT + FINAL) || gamma (32)
//!   SLOT = flag (1) || addr (32) || gamma_next (32) || ct_next (C),  FINAL = flag (1) || dest (32)
//! so header bytes = r * (C + 65) exactly: one ciphertext and 65 bytes of routing per hop.
//! Every hop reads one slot and shifts beta left by SLOT, refilling with keystream (the Sphinx filler), so the
//! header keeps its length and position on the path stays hidden.

use crate::kem::HopKem;
use chacha20::cipher::{KeyIvInit, StreamCipher};
use chacha20::ChaCha20;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use subtle::ConstantTimeEq;

pub const ADDR_LEN: usize = 32;
pub const MAC_LEN: usize = 32;
pub const FLAG_FORWARD: u8 = 0x00;
pub const FLAG_EXIT: u8 = 0x01;

#[derive(Debug, PartialEq, Eq)]
pub enum SphinxError {
    /// Header bytes do not match the length implied by the scheme and path length.
    Length { expected: usize, got: usize },
    /// The header MAC did not verify for this hop's keys.
    Mac,
    /// The decrypted routing slot carries an unknown flag byte.
    Flag(u8),
    /// This hop already processed a packet with the same replay tag.
    Replay,
    /// Path is empty.
    EmptyPath,
}

/// Per-hop keys derived from the shared secret: stream key, MAC key, replay tag.
pub struct HopKeys {
    pub rho: [u8; 32],
    pub mu: [u8; 32],
    pub tag: [u8; 32],
}

fn labelled(label: &[u8], ss: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(label);
    h.update(ss);
    h.finalize().into()
}

pub fn derive(ss: &[u8; 32]) -> HopKeys {
    HopKeys {
        rho: labelled(b"pq-sphinx-lab rho v1", ss),
        mu: labelled(b"pq-sphinx-lab mu v1", ss),
        tag: labelled(b"pq-sphinx-lab replay v1", ss),
    }
}

/// XOR the ChaCha20 keystream under `key` (zero nonce: each key is used for exactly one stream) into `buf`.
pub fn xor_stream(key: &[u8; 32], buf: &mut [u8]) {
    let mut c = ChaCha20::new(key.into(), &[0u8; 12].into());
    c.apply_keystream(buf);
}

pub fn mac(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    m.update(data);
    m.finalize().into_bytes().into()
}

/// Sphinx filler for a path whose stream keys are `rhos` (all hops), beta length `beta_len`, slot `slot`.
/// Returns (r - 1) * slot bytes.
pub fn filler(rhos: &[[u8; 32]], beta_len: usize, slot: usize) -> Vec<u8> {
    let mut f: Vec<u8> = Vec::new();
    for rho in rhos.iter().take(rhos.len().saturating_sub(1)) {
        let mut ks = vec![0u8; beta_len + slot];
        xor_stream(rho, &mut ks);
        let start = beta_len - f.len();
        for (j, b) in f.iter_mut().enumerate() {
            *b ^= ks[start + j];
        }
        f.extend_from_slice(&ks[beta_len..beta_len + slot]);
    }
    f
}

/// Seen replay tags at one node.
#[derive(Default)]
pub struct ReplayCache(HashSet<[u8; 32]>);

impl ReplayCache {
    /// Records `tag`; false if it was already present.
    pub fn insert(&mut self, tag: [u8; 32]) -> bool {
        self.0.insert(tag)
    }
}

pub const fn slot_len(ct_len: usize) -> usize {
    1 + ADDR_LEN + MAC_LEN + ct_len
}

/// Bytes the exit hop reads: flag and destination.
pub const FINAL_LEN: usize = 1 + ADDR_LEN;

pub const fn beta_len(slot: usize, hops: usize) -> usize {
    (hops - 1) * slot + FINAL_LEN
}

pub const fn header_len(ct_len: usize, hops: usize) -> usize {
    ct_len + beta_len(slot_len(ct_len), hops) + MAC_LEN
}

pub enum Processed {
    Forward { next_addr: [u8; ADDR_LEN], header: Vec<u8>, tag: [u8; 32] },
    Exit { dest: [u8; ADDR_LEN], tag: [u8; 32] },
}

/// Sender side: build a header for `path` (public key, address of that hop) ending at `dest`.
/// `rand` supplies 64 bytes of encapsulation randomness per hop.
pub fn build<K: HopKem>(
    path: &[(&K::Pk, [u8; ADDR_LEN])],
    dest: [u8; ADDR_LEN],
    rand: &mut dyn FnMut(&mut [u8; 64]),
) -> Result<Vec<u8>, SphinxError> {
    let r = path.len();
    if r == 0 {
        return Err(SphinxError::EmptyPath);
    }
    let c = K::CT_LEN;
    let slot = slot_len(c);
    let beta_len = beta_len(slot, r);

    let mut cts = vec![vec![0u8; c]; r];
    let mut keys = Vec::with_capacity(r);
    for (i, (pk, _)) in path.iter().enumerate() {
        let mut rnd = [0u8; 64];
        rand(&mut rnd);
        let ss = K::encap(pk, &rnd, &mut cts[i]);
        keys.push(derive(&ss));
    }
    let rhos: Vec<[u8; 32]> = keys.iter().map(|k| k.rho).collect();
    let fill = filler(&rhos, beta_len, slot);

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
        next[1 + ADDR_LEN..1 + ADDR_LEN + MAC_LEN].copy_from_slice(&gamma);
        next[1 + ADDR_LEN + MAC_LEN..slot].copy_from_slice(&cts[i + 1]);
        next[slot..].copy_from_slice(&beta[..beta_len - slot]);
        xor_stream(&keys[i].rho, &mut next);
        gamma = mac(&keys[i].mu, &next);
        beta = next;
    }

    let mut out = Vec::with_capacity(header_len(c, r));
    out.extend_from_slice(&cts[0]);
    out.extend_from_slice(&beta);
    out.extend_from_slice(&gamma);
    Ok(out)
}

/// Mix-node side: decapsulate, verify the MAC, check replay, peel one slot.
pub fn process<K: HopKem>(
    sk: &K::Sk,
    header: &[u8],
    hops: usize,
    seen: &mut ReplayCache,
) -> Result<Processed, SphinxError> {
    let c = K::CT_LEN;
    if hops == 0 {
        return Err(SphinxError::EmptyPath);
    }
    let slot = slot_len(c);
    let beta_len = beta_len(slot, hops);
    let expected = header_len(c, hops);
    if header.len() != expected {
        return Err(SphinxError::Length { expected, got: header.len() });
    }
    let (ct, rest) = header.split_at(c);
    let (beta, gamma) = rest.split_at(beta_len);

    let ss = K::decap(sk, ct);
    let k = derive(&ss);
    if mac(&k.mu, beta).ct_eq(gamma).unwrap_u8() != 1 {
        return Err(SphinxError::Mac);
    }
    if !seen.insert(k.tag) {
        return Err(SphinxError::Replay);
    }

    let mut ext = vec![0u8; beta_len + slot];
    ext[..beta_len].copy_from_slice(beta);
    xor_stream(&k.rho, &mut ext);
    let mut addr = [0u8; ADDR_LEN];
    addr.copy_from_slice(&ext[1..1 + ADDR_LEN]);
    match ext[0] {
        FLAG_FORWARD => {
            let mut h = Vec::with_capacity(expected);
            h.extend_from_slice(&ext[1 + ADDR_LEN + MAC_LEN..slot]);
            h.extend_from_slice(&ext[slot..slot + beta_len]);
            h.extend_from_slice(&ext[1 + ADDR_LEN..1 + ADDR_LEN + MAC_LEN]);
            Ok(Processed::Forward { next_addr: addr, header: h, tag: k.tag })
        }
        FLAG_EXIT => Ok(Processed::Exit { dest: addr, tag: k.tag }),
        f => Err(SphinxError::Flag(f)),
    }
}
