runs: 3; iterations per run: [2000]

| scheme | hops | ct B | header B | sender build us p50 | per-hop us p50 | per-hop p50 vs classical | decap or DH us p50 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Classical Sphinx (X25519, blinded alpha) | 3 | 0 | 227 | 234.0 to 239.1 | 109.0 to 111.5 | 1.00x | 53.8 to 55.0 |
| X25519 | 3 | 32 | 291 | 217.1 to 223.6 | 55.0 to 56.6 | 0.50x to 0.51x | 53.8 to 55.3 |
| ML-KEM-768 | 3 | 1088 | 3459 | 194.5 to 196.7 | 86.7 to 87.3 | 0.78x to 0.80x | 82.1 to 82.2 |
| X-Wing (seed key, crate as shipped) | 3 | 1120 | 3555 | 417.0 to 427.6 | 215.2 to 220.5 | 1.96x to 1.98x | 208.9 to 213.3 |
| X-Wing (expanded key cached) | 3 | 1120 | 3555 | 420.3 to 428.7 | 144.8 to 146.4 | 1.31x to 1.33x | 137.9 to 140.0 |
| Classical Sphinx (X25519, blinded alpha) | 5 | 0 | 357 | 376.1 to 392.8 | 108.2 to 111.8 | 1.00x | 53.4 to 55.1 |
| X25519 | 5 | 32 | 485 | 366.6 to 376.8 | 55.3 to 56.9 | 0.51x to 0.51x | 53.8 to 55.3 |
| ML-KEM-768 | 5 | 1088 | 5765 | 342.1 to 347.5 | 89.3 to 90.8 | 0.81x to 0.83x | 81.9 to 82.9 |
| X-Wing (seed key, crate as shipped) | 5 | 1120 | 5925 | 715.6 to 739.6 | 220.1 to 223.3 | 2.00x to 2.03x | 210.4 to 213.7 |
| X-Wing (expanded key cached) | 5 | 1120 | 5925 | 721.0 to 734.5 | 146.8 to 150.0 | 1.33x to 1.37x | 137.4 to 140.7 |

Per run (DERIVED from per-run p50s): X-Wing caching saving = 1 - cached/shipped per-hop; cached X-Wing / ML-KEM-768 per-hop.
caching saving: 32.7% to 33.6% over 6 run-and-path-length cells
cached X-Wing vs ML-KEM-768: 1.63x to 1.68x

Per run (DERIVED from per-run p50s): per-hop growth from the shortest to the longest path length, per scheme.
Classical Sphinx (X25519, blinded alpha): 3 to 5 hops -0.8 to +0.3 us (-0.7% to +0.3%), longer path slower in 1 of 3 runs
X25519: 3 to 5 hops +0.2 to +0.3 us (+0.4% to +0.5%), longer path slower in 3 of 3 runs
ML-KEM-768: 3 to 5 hops +2.6 to +3.6 us (+3.0% to +4.1%), longer path slower in 3 of 3 runs
X-Wing (seed key, crate as shipped): 3 to 5 hops +2.8 to +4.9 us (+1.3% to +2.3%), longer path slower in 3 of 3 runs
X-Wing (expanded key cached): 3 to 5 hops +2.0 to +3.6 us (+1.4% to +2.5%), longer path slower in 3 of 3 runs
