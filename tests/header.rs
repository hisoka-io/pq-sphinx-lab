use pq_sphinx_lab::classical;
use pq_sphinx_lab::kem::{HopKem, MlKem768Kem, X25519Kem, XWingCachedKem, XWingExpanded, XWingSeedKem};
use pq_sphinx_lab::sphinx::{self, Processed, ReplayCache, SphinxError};
use sha2::{Digest, Sha256};

/// Deterministic randomness: SHA-256 counter stream from a label.
fn stream(label: &str) -> impl FnMut(&mut [u8; 64]) {
    let mut ctr = 0u64;
    let label = label.to_owned();
    move |out: &mut [u8; 64]| {
        for half in 0..2 {
            let mut h = Sha256::new();
            h.update(label.as_bytes());
            h.update(ctr.to_le_bytes());
            h.update([half as u8]);
            out[32 * half..32 * half + 32].copy_from_slice(&h.finalize());
        }
        ctr += 1;
    }
}

fn seed(i: usize, tag: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(tag.as_bytes());
    h.update((i as u64).to_le_bytes());
    h.finalize().into()
}

fn addr(i: usize) -> [u8; 32] {
    [i as u8 + 1; 32]
}

struct Path<K: HopKem> {
    sks: Vec<K::Sk>,
    pks: Vec<K::Pk>,
}

fn path<K: HopKem>(r: usize) -> Path<K> {
    let (sks, pks) = (0..r).map(|i| K::keygen(&seed(i, K::NAME))).unzip();
    Path { sks, pks }
}

fn header<K: HopKem>(p: &Path<K>, label: &str) -> Vec<u8> {
    let hops: Vec<(&K::Pk, [u8; 32])> = p.pks.iter().enumerate().map(|(i, pk)| (pk, addr(i))).collect();
    sphinx::build::<K>(&hops, [0xdd; 32], &mut stream(label)).expect("build")
}

/// Walks the whole path; returns the exit destination and every hop's replay tag.
fn walk<K: HopKem>(p: &Path<K>, mut h: Vec<u8>) -> Result<([u8; 32], Vec<[u8; 32]>), (usize, SphinxError)> {
    let r = p.sks.len();
    let mut tags = Vec::new();
    for i in 0..r {
        let mut seen = ReplayCache::default();
        match sphinx::process::<K>(&p.sks[i], &h, r, &mut seen).map_err(|e| (i, e))? {
            Processed::Forward { next_addr, header, tag } => {
                assert_eq!(next_addr, addr(i + 1), "hop {i} next address");
                assert_eq!(header.len(), h.len(), "header length constant");
                tags.push(tag);
                h = header;
            }
            Processed::Exit { dest, tag } => {
                assert_eq!(i, r - 1, "exit only at the last hop");
                tags.push(tag);
                return Ok((dest, tags));
            }
        }
    }
    panic!("path ended without an exit slot")
}

fn round_trip<K: HopKem>() {
    for r in 1..=5 {
        let p = path::<K>(r);
        let h = header::<K>(&p, "rt");
        assert_eq!(h.len(), sphinx::header_len(K::CT_LEN, r), "{} r={r} length", K::NAME);
        let (dest, tags) = walk::<K>(&p, h).expect("honest path");
        assert_eq!(dest, [0xdd; 32]);
        let mut uniq = tags.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), tags.len(), "tags differ per hop");
    }
}

#[test]
fn round_trip_x25519() {
    round_trip::<X25519Kem>();
}
#[test]
fn round_trip_mlkem768() {
    round_trip::<MlKem768Kem>();
}
#[test]
fn round_trip_xwing_seed() {
    round_trip::<XWingSeedKem>();
}
#[test]
fn round_trip_xwing_cached() {
    round_trip::<XWingCachedKem>();
}

/// Flip one bit at a set of offsets covering ct, every slot of beta and gamma; the first hop must reject each with
/// a MAC failure, and a flip made after hop 0 (in the forwarded header) must be rejected by hop 1.
fn tamper<K: HopKem>() {
    let r = 5;
    let p = path::<K>(r);
    let h = header::<K>(&p, "tamper");
    let len = h.len();
    let c = K::CT_LEN;
    let slot = sphinx::slot_len(c);
    let mut offsets = vec![0, c / 2, c - 1];
    for s in 0..r - 1 {
        offsets.extend([c + s * slot, c + s * slot + 1, c + s * slot + 40, c + s * slot + slot - 1]);
    }
    let fin = c + (r - 1) * slot;
    offsets.extend([fin, fin + 1, fin + sphinx::FINAL_LEN - 1, len - 32, len - 1]);
    assert_eq!(fin + sphinx::FINAL_LEN + 32, len);
    for &off in &offsets {
        for bit in [0u8, 7] {
            let mut t = h.clone();
            t[off] ^= 1 << bit;
            let mut seen = ReplayCache::default();
            let got = sphinx::process::<K>(&p.sks[0], &t, r, &mut seen).err();
            assert_eq!(got, Some(SphinxError::Mac), "{} offset {off} bit {bit}", K::NAME);
        }
    }
    let mut seen = ReplayCache::default();
    let fwd = match sphinx::process::<K>(&p.sks[0], &h, r, &mut seen).expect("hop 0") {
        Processed::Forward { header, .. } => header,
        Processed::Exit { .. } => panic!("hop 0 exited"),
    };
    for off in [0, c - 1, c + 3, fwd.len() - 1] {
        let mut t = fwd.clone();
        t[off] ^= 0x80;
        let mut seen1 = ReplayCache::default();
        let got = sphinx::process::<K>(&p.sks[1], &t, r, &mut seen1).err();
        assert_eq!(got, Some(SphinxError::Mac), "{} hop 1 offset {off}", K::NAME);
    }
    let short = &h[..len - 1];
    let got = sphinx::process::<K>(&p.sks[0], short, r, &mut ReplayCache::default()).err();
    assert_eq!(got, Some(SphinxError::Length { expected: len, got: len - 1 }));
}

#[test]
fn tamper_x25519() {
    tamper::<X25519Kem>();
}
#[test]
fn tamper_mlkem768() {
    tamper::<MlKem768Kem>();
}
#[test]
fn tamper_xwing_seed() {
    tamper::<XWingSeedKem>();
}
#[test]
fn tamper_xwing_cached() {
    tamper::<XWingCachedKem>();
}

/// The same header twice at one node: the second copy is refused. A fresh header to the same node is accepted.
fn replay<K: HopKem>() {
    let r = 3;
    let p = path::<K>(r);
    let h = header::<K>(&p, "replay-a");
    let mut seen = ReplayCache::default();
    assert!(sphinx::process::<K>(&p.sks[0], &h, r, &mut seen).is_ok());
    assert_eq!(sphinx::process::<K>(&p.sks[0], &h, r, &mut seen).err(), Some(SphinxError::Replay));
    let h2 = header::<K>(&p, "replay-b");
    assert!(sphinx::process::<K>(&p.sks[0], &h2, r, &mut seen).is_ok());
}

#[test]
fn replay_x25519() {
    replay::<X25519Kem>();
}
#[test]
fn replay_mlkem768() {
    replay::<MlKem768Kem>();
}
#[test]
fn replay_xwing_seed() {
    replay::<XWingSeedKem>();
}
#[test]
fn replay_xwing_cached() {
    replay::<XWingCachedKem>();
}

#[test]
fn classical_round_trip_tamper_replay() {
    for r in 1..=5 {
        let ks: Vec<_> = (0..r).map(|i| classical::keygen(&seed(i, "classical"))).collect();
        let hops: Vec<_> = ks.iter().enumerate().map(|(i, (_, pk))| (pk, addr(i))).collect();
        let mut h = classical::build(&hops, [0xdd; 32], seed(99, "x")).expect("build");
        assert_eq!(h.len(), classical::header_len(r));
        let h0 = h.clone();
        for (i, (sk, _)) in ks.iter().enumerate() {
            match classical::process(sk, &h, r, &mut ReplayCache::default()).expect("hop") {
                Processed::Forward { next_addr, header, .. } => {
                    assert_eq!(next_addr, addr(i + 1));
                    h = header;
                }
                Processed::Exit { dest, .. } => {
                    assert_eq!((i, dest), (r - 1, [0xdd; 32]));
                }
            }
        }
        for off in [1, 31, 32, 33, 32 + 65, h0.len() - 33, h0.len() - 1].into_iter().filter(|&o| o < h0.len()) {
            let mut t = h0.clone();
            t[off] ^= 0x01;
            let got = classical::process(&ks[0].0, &t, r, &mut ReplayCache::default()).err();
            assert_eq!(got, Some(SphinxError::Mac), "classical r={r} offset {off}");
        }
        let mut seen = ReplayCache::default();
        assert!(classical::process(&ks[0].0, &h0, r, &mut seen).is_ok());
        assert_eq!(classical::process(&ks[0].0, &h0, r, &mut seen).err(), Some(SphinxError::Replay));
    }
}

/// The classical header's alpha is an X25519 u-coordinate whose top bit X25519 ignores. A copy with that bit
/// flipped still verifies at the hop, and lands on the same replay tag, so the replay cache drops it.
#[test]
fn classical_alpha_top_bit_is_caught_by_replay_tag() {
    let ks: Vec<_> = (0..3).map(|i| classical::keygen(&seed(i, "classical"))).collect();
    let hops: Vec<_> = ks.iter().enumerate().map(|(i, (_, pk))| (pk, addr(i))).collect();
    let h = classical::build(&hops, [0xdd; 32], seed(7, "x")).expect("build");
    let mut t = h.clone();
    t[31] ^= 0x80;
    let tag = |hdr: &[u8]| match classical::process(&ks[0].0, hdr, 3, &mut ReplayCache::default()).expect("ok") {
        Processed::Forward { tag, .. } | Processed::Exit { tag, .. } => tag,
    };
    assert_eq!(tag(&h), tag(&t));
    let mut seen = ReplayCache::default();
    assert!(classical::process(&ks[0].0, &h, 3, &mut seen).is_ok());
    assert_eq!(classical::process(&ks[0].0, &t, 3, &mut seen).err(), Some(SphinxError::Replay));
}

#[test]
fn sizes_match_formula() {
    for r in [3usize, 5] {
        for c in [32usize, 1088, 1120] {
            assert_eq!(sphinx::header_len(c, r), r * (c + 65));
        }
        assert_eq!(classical::header_len(r), 32 + (r - 1) * 65 + 33 + 32);
    }
}

#[derive(serde::Deserialize)]
struct Vector {
    eseed: String,
    ss: String,
    sk: String,
    pk: String,
    ct: String,
}

/// X-Wing vectors shipped with x-wing 0.1.1 (identical shared secrets appear in drafts 06 and 11): the crate path
/// and the cached expanded-key path must both reproduce ct and ss.
#[test]
fn xwing_vectors_seed_and_cached() {
    use x_wing::KeyExport;
    let raw = std::fs::read_to_string("tests/vectors/x-wing-0.1.1-test-vectors.json").expect("vectors");
    let vs: Vec<Vector> = serde_json::from_str(&raw).expect("json");
    assert_eq!(vs.len(), 3);
    for v in vs {
        let sk: [u8; 32] = hex::decode(&v.sk).unwrap().try_into().unwrap();
        let eseed: [u8; 64] = hex::decode(&v.eseed).unwrap().try_into().unwrap();
        let ct = hex::decode(&v.ct).unwrap();
        let ss = hex::decode(&v.ss).unwrap();
        let (dk, pk) = XWingSeedKem::keygen(&sk);
        assert_eq!(pk.to_bytes().as_slice(), hex::decode(&v.pk).unwrap().as_slice());
        let mut c = vec![0u8; 1120];
        assert_eq!(XWingSeedKem::encap(&pk, &eseed, &mut c).as_slice(), ss.as_slice());
        assert_eq!(c, ct);
        assert_eq!(XWingSeedKem::decap(&dk, &ct).as_slice(), ss.as_slice());
        assert_eq!(XWingCachedKem::decap(&XWingExpanded::expand(&sk), &ct).as_slice(), ss.as_slice());
    }
}

#[test]
fn xwing_cached_equals_seed_on_random_and_tampered() {
    let mut rnd = stream("eq");
    for i in 0..32 {
        let s = seed(i, "eq");
        let (dk, pk) = XWingSeedKem::keygen(&s);
        let ex = XWingExpanded::expand(&s);
        let mut r = [0u8; 64];
        rnd(&mut r);
        let mut ct = vec![0u8; 1120];
        XWingSeedKem::encap(&pk, &r, &mut ct);
        assert_eq!(XWingSeedKem::decap(&dk, &ct), XWingCachedKem::decap(&ex, &ct));
        let mut t = ct.clone();
        t[i * 31 % 1088] ^= 0x10;
        assert_eq!(XWingSeedKem::decap(&dk, &t), XWingCachedKem::decap(&ex, &t), "ML-KEM part, i={i}");
        // ct_X is bytes 1088..1120; i = 31 flips bit 7 of byte 1119, the u-coordinate bit X25519 ignores.
        let mut t = ct.clone();
        t[1088 + i] ^= 1 << (i % 8);
        assert_eq!(XWingSeedKem::decap(&dk, &t), XWingCachedKem::decap(&ex, &t), "ct_X part, i={i}");
        assert_ne!(XWingCachedKem::decap(&ex, &t), XWingCachedKem::decap(&ex, &ct), "ct_X flip changes ss, i={i}");
    }
}

/// The X25519 KEM secret is bound to the node's public key: the same scalar paired with a different stored public
/// key must give a different secret.
#[test]
fn x25519_kem_secret_binds_node_public_key() {
    let ((sk, pk), _) = X25519Kem::keygen(&seed(0, "pk-bind"));
    let ((_, other_pk), _) = X25519Kem::keygen(&seed(1, "pk-bind"));
    let mut ct = [0u8; 32];
    let ss = X25519Kem::encap(&pk, &[7u8; 64], &mut ct);
    assert_eq!(X25519Kem::decap(&(sk.clone(), pk), &ct), ss);
    assert_ne!(X25519Kem::decap(&(sk, other_pk), &ct), ss);
}

/// A one-hop header whose routing slot decrypts to an unknown flag byte, under a valid MAC, is refused with
/// `SphinxError::Flag`, never treated as an exit or a forward.
fn unknown_flag<K: HopKem>() {
    let p = path::<K>(1);
    for flag in [0x02u8, 0x80, 0xff] {
        let mut ct = vec![0u8; K::CT_LEN];
        let ss = K::encap(&p.pks[0], &[9u8; 64], &mut ct);
        let k = sphinx::derive(&ss);
        let mut beta = vec![0u8; sphinx::FINAL_LEN];
        beta[0] = flag;
        beta[1..].copy_from_slice(&[0xdd; 32]);
        sphinx::xor_stream(&k.rho, &mut beta);
        let gamma = sphinx::mac(&k.mu, &beta);
        let h = [ct, beta, gamma.to_vec()].concat();
        let got = sphinx::process::<K>(&p.sks[0], &h, 1, &mut ReplayCache::default()).err();
        assert_eq!(got, Some(SphinxError::Flag(flag)), "{} flag {flag:#04x}", K::NAME);
    }
}

#[test]
fn unknown_flag_refused_x25519() {
    unknown_flag::<X25519Kem>();
}
#[test]
fn unknown_flag_refused_xwing_cached() {
    unknown_flag::<XWingCachedKem>();
}

/// Stream key, MAC key and replay tag come from distinct labels: no two are equal, and the tag a hop reports is
/// the derived tag, not the stream or MAC key.
#[test]
fn hop_keys_are_separated() {
    for i in 0..16 {
        let k = sphinx::derive(&seed(i, "sep"));
        assert_ne!(k.rho, k.mu, "rho = mu at {i}");
        assert_ne!(k.rho, k.tag, "rho = tag at {i}");
        assert_ne!(k.mu, k.tag, "mu = tag at {i}");
    }
    let p = path::<X25519Kem>(1);
    let mut ct = vec![0u8; 32];
    let ss = X25519Kem::encap(&p.pks[0], &[3u8; 64], &mut ct);
    let k = sphinx::derive(&ss);
    let mut beta = vec![0u8; sphinx::FINAL_LEN];
    beta[0] = sphinx::FLAG_EXIT;
    sphinx::xor_stream(&k.rho, &mut beta);
    let gamma = sphinx::mac(&k.mu, &beta);
    let h = [ct, beta, gamma.to_vec()].concat();
    match sphinx::process::<X25519Kem>(&p.sks[0], &h, 1, &mut ReplayCache::default()).expect("exit") {
        Processed::Exit { tag, .. } => {
            assert_eq!(tag, k.tag);
            assert_ne!(tag, k.rho);
            assert_ne!(tag, k.mu);
        }
        Processed::Forward { .. } => panic!("one-hop header forwarded"),
    }
}
