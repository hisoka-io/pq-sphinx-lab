# Sources

Every source found for this repository, with what was reused or learned. Read on 2026-12-13 and 2026-12-14.

## Constructions and specifications

| Source | Licence | Used for |
|---|---|---|
| G. Danezis, I. Goldberg, "Sphinx: A Compact and Provably Secure Mix Format", IEEE S&P 2009 | paper | Classical header: blinded group element, routing stream, filler, header MAC. Basis of `src/classical.rs`. |
| D. Stainton, "Post Quantum Sphinx", IACR ePrint 2023/1960, https://eprint.iacr.org/2023/1960 | paper | KEM variant: one ciphertext per hop, each later ciphertext inside the previous hop's routing slot. Basis of `src/sphinx.rs`. |
| draft-connolly-cfrg-xwing-kem, revisions 06 and 11 (2026-09-23), https://datatracker.ietf.org/doc/draft-connolly-cfrg-xwing-kem/ | IETF | `expandDecapsulationKey` and `Combiner` pseudocode for `XWingCachedKem`. Revisions 06 (sha256 of the text `318cae42b369fbe5...`) and 11 (`1353f61f0d706199...`) give the same expansion, combiner, sizes and the same three test-vector shared secrets. |
| FIPS 203 (ML-KEM) | NIST | ML-KEM-768 sizes and the implicit-rejection behaviour relied on in the tagging note. |
| M. Rial, A. Piotrowska, H. Halpin, "Outfox", arXiv 2412.19937 v2, https://arxiv.org/abs/2412.19937 | arXiv licence | Read (abstract, v2): a simplified Sphinx variant for mixnets with fixed-length routes, with a UC security proof, that "reduces both computational and communication costs". The X25519 KEM rows here measure one such saving: no per-hop blinding multiplication. Outfox itself is not implemented here. |
| Echomix (Infeld, Stainton, Ryge, Threebit Hacker), arXiv 2501.02933, https://arxiv.org/abs/2501.02933, and katzenpost.network/specs/kemsphinx.pdf | paper and spec | Read for ideas only: KEM Sphinx with a hybrid KEM option and X-Wing as a suggested default. The Katzenpost code is AGPL-3.0; no code from it was read while writing this repository. |

## Implementations

| Source | Licence | Used for |
|---|---|---|
| Roasbeef/pq-sphinx, https://github.com/Roasbeef/pq-sphinx at `c11fb2d93077e85dcc1efe09542670dd3b72a016` | MIT | Related artifact (Go, Lightning BOLT 4 onion, KEM per hop, ML-KEM and DHKEM-secp/P-521 hybrids, formal models). README read for the size formula `max_hops * (C + 132) + 33` and the ML-KEM-768 rows (1,220 B per hop; 4,913 B at 4 hops). Its README states the formal results (Lean, ProVerif, EasyCrypt, Goose) and their limits; the replay and tagging note cites them. No code copied. |
| hisoka-io/nox, https://github.com/hisoka-io/nox at `77e9fe27e4b84f6a9096261d113b3f343190b899`, `crates/nox-crypto/src/sphinx/{mod,packet}.rs` | Apache-2.0 | Classical Sphinx in a fixed-size mixnet packet: `HEADER_SIZE` 472 B (32 + 400 + 32 + 8), `SHIFT_SIZE` 128, `PACKET_SIZE` 32,768 B. Shape of the baseline header and the packet budget rows. No code copied. |
| nymtech/nym `nym-outfox` crate, https://github.com/nymtech/nym | Apache-2.0 | Read only: an Outfox implementation over X25519. Not used. |
| RustCrypto `x-wing` 0.1.1, https://github.com/RustCrypto/KEMs | Apache-2.0 OR MIT | Dependency. States it implements draft 06. Its `DecapsulationKey` keeps the 32-byte seed and runs `expand_key` inside every `decapsulate` (`src/lib.rs`, `decapsulate_inner`). Test vectors copied (see NOTICE). |
| RustCrypto `ml-kem` 0.3.2, `kem` 0.3.0 | Apache-2.0 OR MIT | Dependency: ML-KEM-768 and the KEM traits. |

## Dependency licences (from each crate's Cargo.toml as resolved in Cargo.lock)

| Crate | Version | Licence |
|---|---|---|
| x-wing | 0.1.1 | Apache-2.0 OR MIT |
| ml-kem | 0.3.2 | Apache-2.0 OR MIT |
| kem | 0.3.0 | Apache-2.0 OR MIT |
| x25519-dalek | 3.0.0 | BSD-3-Clause |
| curve25519-dalek | 5.1.0 | BSD-3-Clause |
| sha3 | 0.12.0 | MIT OR Apache-2.0 |
| shake | 0.1.0 | MIT OR Apache-2.0 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| hmac | 0.12.1 | MIT OR Apache-2.0 |
| chacha20 | 0.9.1 | Apache-2.0 OR MIT |
| subtle | 2.6.1 | BSD-3-Clause |
| getrandom | 0.4.2 | MIT OR Apache-2.0 |
| hex, serde, serde_json (tests only) | 0.4.3, 1.0.228, 1.0.140 | MIT OR Apache-2.0 |

Transitive crates: all 79 registry crates in `Cargo.lock` carry a permissive licence or a permissive option (MIT,
Apache-2.0, BSD-3-Clause and Zlib appear; some also offer BSL-1.0, Unicode-3.0, Unlicense or BSD-1-Clause), read
from each crate's Cargo.toml (anyhow 1.0.105 from its crates.io record, same checksum as the lock) on 2026-12-14.
