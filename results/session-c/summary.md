runs: 3; iterations per run: [2000]

| scheme | hops | ct B | header B | sender build us p50 | per-hop us p50 | per-hop p50 vs classical | decap or DH us p50 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 3 | 0 | 227 | 234.7 to 247.4 | 110.3 to 115.4 | 1.00x | 54.7 to 56.9 |
| X25519 | 3 | 32 | 291 | 217.1 to 229.3 | 55.5 to 57.9 | 0.50x to 0.50x | 54.6 to 56.6 |
| ML-KEM-768 | 3 | 1088 | 3459 | 193.0 to 199.1 | 86.2 to 89.1 | 0.77x to 0.78x | 81.8 to 83.9 |
| X-Wing (seed key, crate as shipped) | 3 | 1120 | 3555 | 412.2 to 434.8 | 213.2 to 224.7 | 1.93x to 1.95x | 207.4 to 216.4 |
| X-Wing (expanded key cached) | 3 | 1120 | 3555 | 411.9 to 435.6 | 141.7 to 150.2 | 1.28x to 1.30x | 138.2 to 143.7 |
| Classical Sphinx (X25519, blinded alpha) | 5 | 0 | 357 | 375.8 to 400.1 | 105.6 to 114.2 | 1.00x | 51.3 to 56.4 |
| X25519 | 5 | 32 | 485 | 369.3 to 388.8 | 56.2 to 59.4 | 0.51x to 0.53x | 55.0 to 58.0 |
| ML-KEM-768 | 5 | 1088 | 5765 | 341.2 to 352.0 | 89.1 to 91.7 | 0.80x to 0.84x | 82.2 to 83.7 |
| X-Wing (seed key, crate as shipped) | 5 | 1120 | 5925 | 710.8 to 748.2 | 219.0 to 229.6 | 1.98x to 2.07x | 209.3 to 218.6 |
| X-Wing (expanded key cached) | 5 | 1120 | 5925 | 711.6 to 746.8 | 147.5 to 153.2 | 1.33x to 1.40x | 139.7 to 143.6 |

Per run (DERIVED from per-run p50s): X-Wing caching saving = 1 - cached/shipped per-hop; cached X-Wing / ML-KEM-768 per-hop.
caching saving: 32.6% to 33.5% over 6 run-and-path-length cells
cached X-Wing vs ML-KEM-768: 1.64x to 1.69x

Per run (DERIVED from per-run p50s): per-hop growth from the shortest to the longest path length, per scheme.
Classical Sphinx (X25519, blinded alpha): 3 to 5 hops -4.7 to -1.2 us (-4.3% to -1.0%), longer path slower in 0 of 3 runs
X25519: 3 to 5 hops +0.5 to +1.5 us (+0.9% to +2.6%), longer path slower in 3 of 3 runs
ML-KEM-768: 3 to 5 hops +2.6 to +2.9 us (+2.9% to +3.4%), longer path slower in 3 of 3 runs
X-Wing (seed key, crate as shipped): 3 to 5 hops +3.2 to +5.8 us (+1.4% to +2.7%), longer path slower in 3 of 3 runs
X-Wing (expanded key cached): 3 to 5 hops +3.0 to +5.8 us (+2.0% to +4.1%), longer path slower in 3 of 3 runs
