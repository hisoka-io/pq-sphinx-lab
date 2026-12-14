runs: 3; iterations per run: [2000]

| scheme | hops | ct B | header B | sender build us p50 | per-hop us p50 | per-hop p50 vs classical | decap or DH us p50 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 3 | 0 | 227 | 176.4 to 188.9 | 79.5 to 85.7 | 1.00x | 38.5 to 41.7 |
| X25519 | 3 | 32 | 291 | 164.3 to 182.2 | 40.4 to 44.4 | 0.51x to 0.52x | 38.6 to 42.6 |
| ML-KEM-768 | 3 | 1088 | 3459 | 186.0 to 194.4 | 82.6 to 86.1 | 1.00x to 1.04x | 77.3 to 81.3 |
| X-Wing (seed key, crate as shipped) | 3 | 1120 | 3555 | 355.7 to 381.7 | 191.1 to 204.8 | 2.39x to 2.40x | 184.5 to 198.0 |
| X-Wing (expanded key cached) | 3 | 1120 | 3555 | 359.6 to 384.7 | 126.1 to 134.9 | 1.56x to 1.59x | 118.4 to 126.7 |
| Classical Sphinx (X25519, blinded alpha) | 5 | 0 | 357 | 283.1 to 310.8 | 78.8 to 88.4 | 1.00x | 38.1 to 42.7 |
| X25519 | 5 | 32 | 485 | 269.3 to 295.9 | 39.8 to 44.0 | 0.50x to 0.51x | 38.2 to 42.1 |
| ML-KEM-768 | 5 | 1088 | 5765 | 326.5 to 347.0 | 83.9 to 88.9 | 1.00x to 1.06x | 75.6 to 81.1 |
| X-Wing (seed key, crate as shipped) | 5 | 1120 | 5925 | 613.2 to 666.3 | 197.0 to 214.2 | 2.42x to 2.50x | 186.6 to 204.0 |
| X-Wing (expanded key cached) | 5 | 1120 | 5925 | 623.1 to 660.2 | 131.2 to 137.2 | 1.55x to 1.66x | 120.7 to 127.5 |

Per run (DERIVED from per-run p50s): X-Wing caching saving = 1 - cached/shipped per-hop; cached X-Wing / ML-KEM-768 per-hop.
caching saving: 33.4% to 35.9% over 6 run-and-path-length cells
cached X-Wing vs ML-KEM-768: 1.53x to 1.57x

Per run (DERIVED from per-run p50s): per-hop growth from the shortest to the longest path length, per scheme.
Classical Sphinx (X25519, blinded alpha): 3 to 5 hops -0.7 to +2.7 us (-0.9% to +3.2%), longer path slower in 1 of 3 runs
X25519: 3 to 5 hops -0.6 to +0.1 us (-1.5% to +0.2%), longer path slower in 1 of 3 runs
ML-KEM-768: 3 to 5 hops +1.3 to +3.1 us (+1.6% to +3.6%), longer path slower in 3 of 3 runs
X-Wing (seed key, crate as shipped): 3 to 5 hops +3.5 to +9.4 us (+1.7% to +4.6%), longer path slower in 3 of 3 runs
X-Wing (expanded key cached): 3 to 5 hops +2.3 to +5.1 us (+1.7% to +4.0%), longer path slower in 3 of 3 runs
