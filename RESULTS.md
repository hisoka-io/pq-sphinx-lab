# Results

Tags: **MEASURED** (run here; command and log named), **DERIVED** (arithmetic on measured or read inputs, formula
shown), **READ** (cited source, link and date), **INFERRED** (reasoning).

Machine for every MEASURED row: AMD Ryzen 7 9800X3D (8 cores, 16 threads), WSL2, rustc 1.98.1, release profile
(`opt-level 3`, thin LTO, one codegen unit), single-threaded. The machine was shared with other jobs throughout.
Timings come from three sessions on 2026-12-14 with the same `src/` (no source change since): session A (3 runs
from 04:43Z, 1-minute load average 16.9 to 24.1), session B (3 runs from a clean clone, from 05:06Z, load 29.6 to
36.4) and session C (3 runs from a second clean clone that followed only README and REPRODUCE, about 05:30Z, load
30.6 to 37.8 in runs 2 and 3); the load is printed in each log under `results/session-*/` except session C run 1,
whose log begins with the result rows. The bench interleaves schemes in blocks of 50 calls so that, inside one
run, every scheme meets the same load.

Which timing figures are stable: ratios between operations of the same kind stayed in narrow bands over the 9 runs
(X-Wing shipped vs cached, 32.6% to 35.9%; X25519 KEM vs classical, both X25519 arithmetic, 0.50x to 0.53x). Each
session moved the band edges a little, so read them as effect sizes. Ratios between ML-KEM and X25519 arithmetic
moved further with the load (ML-KEM-768 vs classical: 1.00x to 1.06x in session A, 0.78x to 0.83x in session B,
0.77x to 0.84x in session C), so they are given as ranges over all three sessions. Absolute microseconds on an idle
machine are expected to be lower (INFERRED).

## 1. Header bytes (3 and 5 hops)

MEASURED: length of the built header (`header_bytes` in `results/session-*/bench-run-*.log`; also asserted in
`tests/header.rs` for 1 to 5 hops). DERIVED: KEM header = `r * (C + 65)`, classical = `32 + (r - 1) * 65 + 33 + 32`,
where 65 = flag 1 + address 32 + MAC 32 and C is the ciphertext length. Measured and derived agree for 10 of 10 rows.

| Scheme | Ciphertext C (B) | Node public key (B) | 3 hops (B) | 5 hops (B) |
|---|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 0 (32 B alpha) | 32 | 227 | 357 |
| X25519 KEM | 32 | 32 | 291 | 485 |
| ML-KEM-768 | 1,088 | 1,184 | 3,459 | 5,765 |
| X-Wing (ML-KEM-768 + X25519) | 1,120 | 1,216 | 3,555 | 5,925 |

### Against a 32,768 B mixnet packet

READ: hisoka-io/nox at `77e9fe27` uses `PACKET_SIZE` 32,768 B and `HEADER_SIZE` 472 B (32 + 400 routing + 32 MAC +
8 PoW nonce; variable-length addresses, at most 4 hops), so its body is 32,296 B
(`crates/nox-crypto/src/sphinx/{mod,packet}.rs`, read 2026-12-14).
DERIVED: body = 32,768 - header; change against the 32,296 B body.

| Header | Body left (B) | Share of packet | Body change vs 32,296 B |
|---|---:|---:|---:|
| ML-KEM-768, 3 hops | 29,309 | 89.4% | -2,987 B (-9.2%) |
| X-Wing, 3 hops | 29,213 | 89.2% | -3,083 B (-9.5%) |
| ML-KEM-768, 5 hops | 27,003 | 82.4% | -5,293 B (-16.4%) |
| X-Wing, 5 hops | 26,843 | 81.9% | -5,453 B (-16.9%) |

A PoW nonce or longer addresses would add the same bytes to every row (INFERRED).

### Cross-check with pq-sphinx

READ (https://github.com/Roasbeef/pq-sphinx README at `c11fb2d9`, read 2026-12-14): packet = `max_hops * (C + 132) +
33`; ML-KEM-768 1,220 B per hop and 4,913 B at 4 hops. DERIVED here: 4 * (1,088 + 65) = 4,612 B at 4 hops. Both are
one ciphertext per hop plus fixed routing; the per-hop routing differs (65 B here; 132 B there, a Lightning frame
that carries a per-hop payload) (INFERRED from the two formulas).

## 2. Per-hop processing and sender build time

MEASURED: `target/release/bench 2000`, 9 runs (3 per session), logs `results/session-{a,b,c}/bench-run-{1,2,3}.log`,
summarised by `python3 -I scripts/summarize.py results/session-*/bench-run-*.log`
into `results/summary-all.md` (per session: `results/session-*/summary.md`). Each cell is the range of the per-run
median (p50) over the 9 runs, 2,000 calls per run per cell, every call on a distinct header.
"Per-hop" = decapsulate (or Diffie-Hellman), derive keys, verify the MAC, check and record the replay tag, decrypt
and shift the routing block, and for the classical header blind alpha. "Decap" = the decapsulation (or the single
X25519) alone. Payload processing sits outside these timings (it is the same for every scheme).

| Scheme | Hops | Sender build us | Per-hop us | Per-hop vs classical (same run) | Decap us |
|---|---:|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 3 | 176.4 to 247.4 | 79.5 to 115.4 | 1.00x | 38.5 to 56.9 |
| X25519 KEM | 3 | 164.3 to 229.3 | 40.4 to 57.9 | 0.50x to 0.52x | 38.6 to 56.6 |
| ML-KEM-768 | 3 | 186.0 to 199.1 | 82.6 to 89.1 | 0.77x to 1.04x | 77.3 to 83.9 |
| X-Wing, crate as shipped | 3 | 355.7 to 434.8 | 191.1 to 224.7 | 1.93x to 2.40x | 184.5 to 216.4 |
| X-Wing, expanded key cached | 3 | 359.6 to 435.6 | 126.1 to 150.2 | 1.28x to 1.59x | 118.4 to 143.7 |
| Classical Sphinx (X25519, blinded alpha) | 5 | 283.1 to 400.1 | 78.8 to 114.2 | 1.00x | 38.1 to 56.4 |
| X25519 KEM | 5 | 269.3 to 388.8 | 39.8 to 59.4 | 0.50x to 0.53x | 38.2 to 58.0 |
| ML-KEM-768 | 5 | 326.5 to 352.0 | 83.9 to 91.7 | 0.80x to 1.06x | 75.6 to 83.7 |
| X-Wing, crate as shipped | 5 | 613.2 to 748.2 | 197.0 to 229.6 | 1.98x to 2.50x | 186.6 to 218.6 |
| X-Wing, expanded key cached | 5 | 623.1 to 746.8 | 131.2 to 153.2 | 1.33x to 1.66x | 120.7 to 143.6 |

What the table shows:

- **Caching the expanded X-Wing key saves about one third of per-hop time** (32.6% to 35.9% over the 9 runs;
  DERIVED from the per-run p50s, 1 - cached / shipped, over 18 run and path-length cells; printed by the summary
  script). The crate's `DecapsulationKey` keeps only the 32-byte seed and re-runs `expand_key` (ML-KEM-768 key
  generation from the seed and one X25519 base multiplication) inside every `decapsulate` (READ: x-wing 0.1.1
  `src/lib.rs`, `decapsulate_inner`); the time difference is that expansion (INFERRED). Both paths produce identical
  secrets on the crate's 3 published vectors, on 32 random ciphertexts, on 32 tampered in the ML-KEM part and on 32
  tampered in `ct_X` (one bit flipped in each of its 32 bytes, including the ignored top bit of byte 1,119) (MEASURED,
  `tests/header.rs`).
- **The X25519 KEM about halves per-hop work against blinded Sphinx** (0.50x to 0.53x over the 9 runs; MEASURED):
  it drops the blinding multiplication, at 32 B of header per hop.
- **ML-KEM-768 per hop costs 0.77x to 1.06x the classical header** and **X-Wing with a cached key 1.28x to 1.66x**
  (MEASURED; the spread is the load effect described above). Per hop, cached X-Wing costs 1.53x to 1.69x ML-KEM-768
  alone (DERIVED from the per-run p50s, printed by the summary script): the X25519 half of the hybrid
  (INFERRED).
- **Per-hop time grows slightly with path length for ML-KEM-768 and cached X-Wing**: from 3 to 5 hops, ML-KEM-768
  +1.6% to +4.1% and X-Wing cached +1.4% to +4.1%, slower at 5 hops in 9 of 9 runs each (DERIVED from the per-run
  p50s, printed by the summary script). X-Wing as shipped shows +1.3% to +4.6% in these 9 runs, the same few
  percent on a larger and noisier per-hop time, so on a loaded machine a single run can show either sign
  (INFERRED). The public-key part stays flat (decap columns above). The cause is symmetric work: each hop runs
  ChaCha20 and HMAC-SHA256 over beta, which is two routing slots (2,306 B for ML-KEM-768, 2,370 B for X-Wing)
  longer at 5 hops (INFERRED). For the classical header and the X25519 KEM (65 B and 97 B slots) the change stays
  inside run spread (classical -4.3% to +3.2%, slower in 2 of 9 runs; X25519 KEM -1.5% to +2.6%, slower in 7 of 9).
  Header bytes grow by one ciphertext plus 65 B per hop.
- **Sender build time is dominated by encapsulation**, about r times one encapsulation plus small stream work (INFERRED
  from build time scaling with hops: 3 to 5 hops multiplies it by 1.60 to 1.78 in session A, DERIVED from the
  per-run p50s).

## 3. Tests and their ability to fail

MEASURED: `cargo test --release` passes 21 of 21 (`tests/header.rs`): round trips for 1 to 5 hops in
all five schemes, tamper at the ciphertext, every forward slot, the exit slot and the MAC (at hop 0 and in the
forwarded header at hop 1), replay, the classical alpha top-bit case, size formulas, X-Wing vectors, cached/shipped
equality (including `ct_X` tampering), the X25519 KEM's binding to the node public key, refusal of an unknown
routing flag under a valid MAC (`SphinxError::Flag`), and separation of the stream key, MAC key and replay tag.
`bash scripts/plant.sh` plants 10 bugs one at a time; each turns the expected tests red and, after a byte-identical
restore (sha256 checked), green again: 10 of 10.

| Plant | Tests that go red |
|---|---|
| drop the header MAC check | `tamper_*` (4 of 4 KEM schemes) |
| never refuse a seen replay tag | `replay_*` (4 of 4) |
| drop the ciphertext from the X25519 KEM hash | `tamper_x25519` (the top-bit flip of the ciphertext now verifies) |
| drop `ct_X` from the cached X-Wing combiner | 5 cached-path tests: vectors, equality, round trip, tamper, replay |
| drop the classical MAC check | `classical_round_trip_tamper_replay` |
| break the filler | `round_trip_*` (4 of 4) and the classical round trip |
| drop the node public key from the X25519 KEM hash | `x25519_kem_secret_binds_node_public_key` |
| accept an unknown routing flag as an exit | `unknown_flag_refused_*` (2 of 2) |
| derive the replay tag with the stream-key label | `hop_keys_are_separated` |
| clear the top bit of `ct_X` in the hash | `xwing_cached_equals_seed_on_random_and_tampered`, `tamper_xwing_cached` |

## 4. Replay and tagging

See `docs/replay-and-tagging.md` (INFERRED reasoning, each point tied to a test above).

## 5. Stability across sessions

The three sessions ran the same `src/` (sessions B and C from clean clones, session C following README and
REPRODUCE only). Header bytes were identical in all 9 runs (10 of 10 rows each, MEASURED). The timing
figures above are ranges over all 9 runs: the caching saving (32.6% to 35.9%) and the X25519 KEM ratio (0.50x to
0.53x) held narrow bands, and the ratios that mix ML-KEM and X25519 arithmetic moved with the machine's load (section
2). Timings on an idle machine are the next milestone.
