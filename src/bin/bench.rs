//! Header bytes and timings for every scheme at 3 and 5 hops.
//! Usage: bench [iterations] (default 2000). Prints one JSON line per row, then a Markdown table.
//!
//! Single-threaded. All headers are built first; then the timed calls run in rounds of BLOCK calls per scheme,
//! round-robin over the schemes, so every scheme meets the same background load. Every timed call works on a
//! distinct header. Ratios against the classical row of the same run are printed next to the times.

use pq_sphinx_lab::classical;
use pq_sphinx_lab::kem::{HopKem, MlKem768Kem, X25519Kem, XWingCachedKem, XWingSeedKem};
use pq_sphinx_lab::sphinx::{self, ReplayCache};
use std::hint::black_box;
use std::time::Instant;

const BLOCK: usize = 50;

fn rand64(out: &mut [u8; 64]) {
    getrandom::fill(out).expect("OS randomness");
}

fn rand32() -> [u8; 32] {
    let mut s = [0u8; 32];
    getrandom::fill(&mut s).expect("OS randomness");
    s
}

fn pct(mut v: Vec<u128>) -> [f64; 3] {
    v.sort_unstable();
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize] as f64 / 1000.0;
    [at(0.10), at(0.50), at(0.90)]
}

/// One scheme at one path length, with three timed operations indexed by iteration.
struct Case {
    scheme: &'static str,
    hops: usize,
    ct_len: usize,
    pk_len: usize,
    header_bytes: usize,
    build: Box<dyn FnMut(usize) -> u128>,
    hop: Box<dyn FnMut(usize) -> u128>,
    decap: Box<dyn FnMut(usize) -> u128>,
    t: [Vec<u128>; 3],
}

fn kem_case<K: HopKem + 'static>(hops: usize, n: usize) -> Case
where
    K::Sk: 'static,
    K::Pk: 'static,
{
    let keys: std::rc::Rc<Vec<(K::Sk, K::Pk)>> =
        std::rc::Rc::new((0..hops).map(|_| K::keygen(&rand32())).collect());
    let headers: std::rc::Rc<Vec<Vec<u8>>> = std::rc::Rc::new(
        (0..n)
            .map(|_| {
                let path: Vec<(&K::Pk, [u8; 32])> =
                    keys.iter().enumerate().map(|(i, (_, pk))| (pk, [i as u8; 32])).collect();
                sphinx::build::<K>(&path, [0xee; 32], &mut rand64).expect("build")
            })
            .collect(),
    );
    let header_bytes = headers[0].len();
    assert_eq!(header_bytes, sphinx::header_len(K::CT_LEN, hops));
    let (kb, kh, kd) = (keys.clone(), keys.clone(), keys);
    let (hh, hd) = (headers.clone(), headers);
    let mut seen = ReplayCache::default();
    Case {
        scheme: K::NAME,
        hops,
        ct_len: K::CT_LEN,
        pk_len: K::PK_LEN,
        header_bytes,
        build: Box::new(move |_| {
            let path: Vec<(&K::Pk, [u8; 32])> =
                kb.iter().enumerate().map(|(i, (_, pk))| (pk, [i as u8; 32])).collect();
            let t = Instant::now();
            black_box(sphinx::build::<K>(black_box(&path), [0xee; 32], &mut rand64).expect("build"));
            t.elapsed().as_nanos()
        }),
        hop: Box::new(move |i| {
            let t = Instant::now();
            let out = sphinx::process::<K>(&kh[0].0, black_box(&hh[i]), hops, &mut seen);
            let e = t.elapsed().as_nanos();
            assert!(black_box(out).is_ok());
            e
        }),
        decap: Box::new(move |i| {
            let t = Instant::now();
            black_box(K::decap(&kd[0].0, black_box(&hd[i][..K::CT_LEN])));
            t.elapsed().as_nanos()
        }),
        t: [Vec::new(), Vec::new(), Vec::new()],
    }
}

fn classical_case(hops: usize, n: usize) -> Case {
    let keys = std::rc::Rc::new((0..hops).map(|_| classical::keygen(&rand32())).collect::<Vec<_>>());
    let headers: std::rc::Rc<Vec<Vec<u8>>> = std::rc::Rc::new(
        (0..n)
            .map(|_| {
                let path: Vec<_> = keys.iter().enumerate().map(|(i, (_, pk))| (pk, [i as u8; 32])).collect();
                classical::build(&path, [0xee; 32], rand32()).expect("build")
            })
            .collect(),
    );
    let header_bytes = headers[0].len();
    let (kb, kh, kd) = (keys.clone(), keys.clone(), keys);
    let (hh, hd) = (headers.clone(), headers);
    let mut seen = ReplayCache::default();
    Case {
        scheme: "Classical Sphinx (X25519, blinded alpha)",
        hops,
        ct_len: 0,
        pk_len: 32,
        header_bytes,
        build: Box::new(move |_| {
            let path: Vec<_> = kb.iter().enumerate().map(|(i, (_, pk))| (pk, [i as u8; 32])).collect();
            let x = rand32();
            let t = Instant::now();
            black_box(classical::build(black_box(&path), [0xee; 32], x).expect("build"));
            t.elapsed().as_nanos()
        }),
        hop: Box::new(move |i| {
            let t = Instant::now();
            let out = classical::process(&kh[0].0, black_box(&hh[i]), hops, &mut seen);
            let e = t.elapsed().as_nanos();
            assert!(black_box(out).is_ok());
            e
        }),
        decap: Box::new(move |i| {
            let mut a = [0u8; 32];
            a.copy_from_slice(&hd[i][..32]);
            let t = Instant::now();
            black_box(kd[0].0.diffie_hellman(&x25519_dalek::PublicKey::from(black_box(a))));
            t.elapsed().as_nanos()
        }),
        t: [Vec::new(), Vec::new(), Vec::new()],
    }
}

fn main() {
    let n: usize = std::env::args().nth(1).map(|s| s.parse().expect("iterations")).unwrap_or(2000);
    assert!(n % BLOCK == 0, "iterations must be a multiple of {BLOCK}");
    let load = || std::fs::read_to_string("/proc/loadavg").unwrap_or_default().trim().to_owned();
    eprintln!("iterations {n}, block {BLOCK}; loadavg at start: {}", load());
    let mut cases = Vec::new();
    for hops in [3usize, 5] {
        cases.push(classical_case(hops, n));
        cases.push(kem_case::<X25519Kem>(hops, n));
        cases.push(kem_case::<MlKem768Kem>(hops, n));
        cases.push(kem_case::<XWingSeedKem>(hops, n));
        cases.push(kem_case::<XWingCachedKem>(hops, n));
    }
    for c in cases.iter_mut() {
        for i in 0..BLOCK {
            (c.build)(i);
            (c.decap)(i);
        }
    }
    for round in 0..n / BLOCK {
        for c in cases.iter_mut() {
            for i in round * BLOCK..(round + 1) * BLOCK {
                let b = (c.build)(i);
                let h = (c.hop)(i);
                let d = (c.decap)(i);
                c.t[0].push(b);
                c.t[1].push(h);
                c.t[2].push(d);
            }
        }
    }
    eprintln!("loadavg at end: {}", load());

    struct Row {
        scheme: &'static str,
        hops: usize,
        ct: usize,
        pk: usize,
        hdr: usize,
        b: [f64; 3],
        h: [f64; 3],
        d: [f64; 3],
    }
    let rows: Vec<Row> = cases
        .into_iter()
        .map(|c| {
            let [tb, th, td] = c.t;
            Row {
                scheme: c.scheme,
                hops: c.hops,
                ct: c.ct_len,
                pk: c.pk_len,
                hdr: c.header_bytes,
                b: pct(tb),
                h: pct(th),
                d: pct(td),
            }
        })
        .collect();
    for r in &rows {
        println!(
            "{{\"scheme\":\"{}\",\"hops\":{},\"ct_bytes\":{},\"pk_bytes\":{},\"header_bytes\":{},\"iterations\":{n},\
             \"build_us_p10_p50_p90\":[{:.1},{:.1},{:.1}],\"hop_us_p10_p50_p90\":[{:.1},{:.1},{:.1}],\
             \"decap_us_p10_p50_p90\":[{:.1},{:.1},{:.1}]}}",
            r.scheme, r.hops, r.ct, r.pk, r.hdr, r.b[0], r.b[1], r.b[2], r.h[0], r.h[1], r.h[2], r.d[0], r.d[1], r.d[2]
        );
    }
    println!();
    println!("| scheme | hops | ct B | header B | build us p50 | hop us p10 / p50 / p90 | hop p50 vs classical | decap or DH us p50 |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|");
    for r in &rows {
        let base = rows.iter().find(|b| b.hops == r.hops && b.ct == 0).map(|b| b.h[1]).unwrap_or(f64::NAN);
        println!(
            "| {} | {} | {} | {} | {:.1} | {:.1} / {:.1} / {:.1} | {:.2}x | {:.1} |",
            r.scheme, r.hops, r.ct, r.hdr, r.b[1], r.h[0], r.h[1], r.h[2], r.h[1] / base, r.d[1]
        );
    }
}
