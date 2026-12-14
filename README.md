# pq-sphinx-lab

A Rust lab that measures what happens to a fixed-size mixnet Sphinx header when each hop uses a key encapsulation
mechanism (KEM) instead of a blinded Diffie-Hellman element: X25519, ML-KEM-768 and X-Wing (the hybrid of
ML-KEM-768 and X25519), side by side with a classical blinded Sphinx header, at 3 and 5 hops, from one harness.

**Answer.** A KEM-per-hop header costs one ciphertext plus 65 B of routing per hop: 3,555 B (X-Wing) and 3,459 B
(ML-KEM-768) at 3 hops, 5,925 B and 5,765 B at 5 hops, against 227 B and 357 B for the classical header. With the
RustCrypto `x-wing` 0.1.1 crate used as shipped, every decapsulation re-expands the node key from its 32-byte seed;
expanding it once and keeping it cuts per-hop time by about one third (32.6% to 35.9% over 9 runs), with identical
shared secrets. Per hop, ML-KEM-768 runs at 0.77x to 1.06x the classical header's time and X-Wing with a cached key
at 1.28x to 1.66x, on a shared machine whose load moved these cross-scheme ratios. Per-hop time grows slightly with
path length for ML-KEM-768 and cached X-Wing (+1.4% to +4.1% from 3 to 5 hops, slower at 5 hops in 9 of 9 runs),
from symmetric work over the longer header; for X-Wing as shipped the same few percent sits inside its run spread.

**Status:** experimental research code for measurement, header only. Built and measured on one shared machine;
header sizes are exact, timings carry the machine's load (see RESULTS.md). Two of the three timing sessions ran from
clean clones, one of them following this README only. Next milestones: timings on an idle machine and a reply
(SURB) header.

## Run it

```sh
cargo test --release                       # 21 tests: round trips, tamper, replay, flags, keys, sizes, vectors
cargo build --release --bin bench && target/release/bench 2000
bash scripts/plant.sh runs/plant           # 10 planted bugs, each turns its tests red, then green after restore
```

Full steps and expected output: [REPRODUCE.md](REPRODUCE.md).

## Headline numbers

Header bytes are MEASURED and equal the formula `r * (C + 65)` (KEM) or `32 + (r - 1) * 65 + 33 + 32` (classical).
Timings are MEASURED: range of the per-run median over 9 runs of 2,000 calls (three sessions, two of them from
clean clones), single-threaded, AMD Ryzen 7 9800X3D under background load; "vs classical" is taken inside each run.
Details and tags in [RESULTS.md](RESULTS.md).

| Scheme | Ciphertext (B) | Header 3 hops (B) | Header 5 hops (B) | Per-hop us, 5 hops | vs classical, 5 hops |
|---|---:|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 32 (alpha) | 227 | 357 | 78.8 to 114.2 | 1.00x |
| X25519 KEM | 32 | 291 | 485 | 39.8 to 59.4 | 0.50x to 0.53x |
| ML-KEM-768 | 1,088 | 3,459 | 5,765 | 83.9 to 91.7 | 0.80x to 1.06x |
| X-Wing, expanded key cached | 1,120 | 3,555 | 5,925 | 131.2 to 153.2 | 1.33x to 1.66x |
| X-Wing, `x-wing` 0.1.1 as shipped | 1,120 | 3,555 | 5,925 | 197.0 to 229.6 | 1.98x to 2.50x |

In a 32,768 B packet (the size used by hisoka-io/nox), a hypothetical 5-hop X-Wing header leaves a 26,843 B body
(DERIVED). nox at commit 77e9fe27 caps paths at 4 hops and adds an 8 B PoW nonce; RESULTS.md section 1 has the
details.

## What this adds to existing work

- [Roasbeef/pq-sphinx](https://github.com/Roasbeef/pq-sphinx) (Go, MIT) builds a KEM-per-hop onion for Lightning's
  BOLT 4 with ML-KEM and DHKEM-secp/P-521 hybrids, test vectors and formal models. This lab adds a Rust mixnet-shaped
  header, an X-Wing (X25519-based) hybrid, a classical baseline from the same harness, and per-hop timings. Its
  ML-KEM-768 per-hop size (1,220 B, with a 132 B Lightning frame) and ours (1,153 B, with 65 B routing) follow the
  same one-ciphertext-per-hop rule.
- The construction is the KEM variant of David Stainton's
  ["Post Quantum Sphinx"](https://eprint.iacr.org/2023/1960); the classical baseline follows
  [Sphinx](https://cypherpunks.ca/~iang/pubs/Sphinx_Oakland09.pdf) (Danezis and Goldberg) in the shape of the
  Apache-2.0 [hisoka-io/nox](https://github.com/hisoka-io/nox) header.
- Replay and tagging: [docs/replay-and-tagging.md](docs/replay-and-tagging.md), with each point tied to a test. It
  cites pq-sphinx's formal models instead of redoing them.

Scope: the header. The payload and its wide-block cipher are the same for every scheme and sit outside this lab.
Research code for measurement; a constant-time review is the next milestone before any live traffic use.

## Layout

- `src/kem.rs`: the per-hop KEMs (X25519, ML-KEM-768, X-Wing as shipped, X-Wing with a cached expanded key).
- `src/sphinx.rs`: KEM Sphinx header build and per-hop processing, replay cache.
- `src/classical.rs`: classical blinded Sphinx header in the same layout.
- `src/bin/bench.rs`: sizes and interleaved timings. `scripts/summarize.py`: summary table. `scripts/plant.sh`:
  planted-bug runs.
- `tests/header.rs`, `tests/vectors/`: tests and the X-Wing vectors from the `x-wing` crate.
- `results/`: the nine bench logs (three sessions) and the summaries behind RESULTS.md.

## Licence

MIT OR Apache-2.0, at your option (LICENSE, LICENSE-MIT, LICENSE-APACHE). Upstream credits in [NOTICE](NOTICE);
every source in [SOURCES.md](SOURCES.md).
