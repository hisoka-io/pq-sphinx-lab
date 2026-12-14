runs: 9; iterations per run: [2000]

| scheme | hops | ct B | header B | sender build us p50 | per-hop us p50 | per-hop p50 vs classical | decap or DH us p50 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 3 | 0 | 227 | 176.4 to 247.4 | 79.5 to 115.4 | 1.00x | 38.5 to 56.9 |
| X25519 | 3 | 32 | 291 | 164.3 to 229.3 | 40.4 to 57.9 | 0.50x to 0.52x | 38.6 to 56.6 |
| ML-KEM-768 | 3 | 1088 | 3459 | 186.0 to 199.1 | 82.6 to 89.1 | 0.77x to 1.04x | 77.3 to 83.9 |
| X-Wing (seed key, crate as shipped) | 3 | 1120 | 3555 | 355.7 to 434.8 | 191.1 to 224.7 | 1.93x to 2.40x | 184.5 to 216.4 |
| X-Wing (expanded key cached) | 3 | 1120 | 3555 | 359.6 to 435.6 | 126.1 to 150.2 | 1.28x to 1.59x | 118.4 to 143.7 |
| Classical Sphinx (X25519, blinded alpha) | 5 | 0 | 357 | 283.1 to 400.1 | 78.8 to 114.2 | 1.00x | 38.1 to 56.4 |
| X25519 | 5 | 32 | 485 | 269.3 to 388.8 | 39.8 to 59.4 | 0.50x to 0.53x | 38.2 to 58.0 |
| ML-KEM-768 | 5 | 1088 | 5765 | 326.5 to 352.0 | 83.9 to 91.7 | 0.80x to 1.06x | 75.6 to 83.7 |
| X-Wing (seed key, crate as shipped) | 5 | 1120 | 5925 | 613.2 to 748.2 | 197.0 to 229.6 | 1.98x to 2.50x | 186.6 to 218.6 |
| X-Wing (expanded key cached) | 5 | 1120 | 5925 | 623.1 to 746.8 | 131.2 to 153.2 | 1.33x to 1.66x | 120.7 to 143.6 |

Per run (DERIVED from per-run p50s): X-Wing caching saving = 1 - cached/shipped per-hop; cached X-Wing / ML-KEM-768 per-hop.
caching saving: 32.6% to 35.9% over 18 run-and-path-length cells
cached X-Wing vs ML-KEM-768: 1.53x to 1.69x

Per run (DERIVED from per-run p50s): per-hop growth from the shortest to the longest path length, per scheme.
Classical Sphinx (X25519, blinded alpha): 3 to 5 hops -4.7 to +2.7 us (-4.3% to +3.2%), longer path slower in 2 of 9 runs
X25519: 3 to 5 hops -0.6 to +1.5 us (-1.5% to +2.6%), longer path slower in 7 of 9 runs
ML-KEM-768: 3 to 5 hops +1.3 to +3.6 us (+1.6% to +4.1%), longer path slower in 9 of 9 runs
X-Wing (seed key, crate as shipped): 3 to 5 hops +2.8 to +9.4 us (+1.3% to +4.6%), longer path slower in 9 of 9 runs
X-Wing (expanded key cached): 3 to 5 hops +2.0 to +5.8 us (+1.4% to +4.1%), longer path slower in 9 of 9 runs
