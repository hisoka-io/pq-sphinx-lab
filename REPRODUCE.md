# Reproduce

Needs a Rust toolchain (tested with rustc 1.98.1 and 1.89.0; the crate declares 1.89, the lowest version every crate
in `Cargo.lock` accepts), perl for the plant script, python3 for the summary, and network access to crates.io for the
pinned dependencies in `Cargo.lock`. Everything runs locally.

```sh
git clone <this repository> pq-sphinx-lab && cd pq-sphinx-lab

# 1. Tests: 21 of 21 should pass (round trips, tamper, replay, flags, key separation, sizes, X-Wing vectors and
#    cached/shipped equality).
cargo test --release

# 2. Show the tests can fail: 10 planted bugs, each red then green after a byte-identical restore.
bash scripts/plant.sh runs/plant        # needs perl; prints one PLANT block per bug, exit code 0 when all 10 behave

# 3. Header sizes and timings: three runs, then the summary table used in RESULTS.md section 2.
cargo build --release --bin bench && mkdir -p runs
for i in 1 2 3; do target/release/bench 2000 > runs/bench-$i.log 2>&1; done
python3 -I scripts/summarize.py runs/bench-*.log
```

What to expect:

- Header bytes are exact and must match RESULTS.md section 1 (227 / 291 / 3,459 / 3,555 at 3 hops and 357 / 485 /
  5,765 / 5,925 at 5 hops).
- Timings depend on the CPU and on background load, and every range below moved at its edges between sessions, so
  compare effect sizes rather than exact bounds. Two figures stayed in narrow bands over the 9 runs in RESULTS.md
  and are the ones to start with: the X-Wing caching saving, about one third (32.6% to 35.9%, printed at the end
  of the summary), and the X25519 KEM at about half the classical hop (0.50x to 0.53x). The other "vs classical"
  ratios mix ML-KEM and X25519 arithmetic and moved further with load (ML-KEM-768 0.77x to 1.06x, X-Wing cached
  1.28x to 1.66x, X-Wing as shipped 1.93x to 2.50x). The summary also prints per-hop growth from 3 to 5 hops per
  scheme: expect ML-KEM-768 and cached X-Wing to be a few percent slower at 5 hops; for X-Wing as shipped the same
  few percent sits inside its run spread, so a single run can show either sign. The logs used for RESULTS.md are in
  `results/session-{a,b,c}/`.
- One bench run took 26 s wall clock and 63,324 kB peak resident memory on that machine (MEASURED with
  `/usr/bin/time -v`).

`RUNNER` lets the plant script run each cargo command through a wrapper, for example
`RUNNER="nice -n 10" bash scripts/plant.sh`.
