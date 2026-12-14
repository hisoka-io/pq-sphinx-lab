# Replay and tagging in a KEM-per-hop Sphinx header

Scope: the header built in `src/sphinx.rs` and the classical baseline in `src/classical.rs`. This is a short
engineering note; each point is backed by a test in `tests/header.rs`. For formal results on a closely related
KEM-per-hop format (integrity, payload secrecy, replay safety and unlinkability in ProVerif; the packet algebra in
Lean; the hybrid combiner in EasyCrypt and Lean), see the pq-sphinx README and `docs/formal/` at
https://github.com/Roasbeef/pq-sphinx (commit `c11fb2d9`), which states the scope of those models.

## Replay

Each hop derives a replay tag from its shared secret, `tag = SHA-256("pq-sphinx-lab replay v1" || ss)`, and refuses
a header whose tag it has already seen, after the MAC check (`tests/header.rs`, `replay_*`). The tag, stream key and
MAC key come from distinct labels (`hop_keys_are_separated`; plant `keysep` derives the tag with the stream-key label
and turns it red).

For this to catch every copy of a packet, two encodings of "the same" packet must either fail the MAC or land on
the same tag. Per scheme:

- **ML-KEM-768.** Decapsulation re-encrypts and compares (the Fujisaki-Okamoto transform in FIPS 203); any other
  ciphertext yields the implicit-rejection secret, which depends on the ciphertext bytes. A modified ciphertext
  therefore gives a different secret and fails the MAC. Tested by flipping bits across the ciphertext.
- **X25519 KEM (this repo).** X25519 ignores the top bit of the u-coordinate, so two ciphertext encodings give the
  same Diffie-Hellman value. The secret hashes the ciphertext bytes, so the flipped copy gets a different secret and
  fails the MAC. `scripts/plant.sh` (plant `x25519ct`) removes the ciphertext from the hash and shows
  `tamper_x25519` going red on exactly that flip. The hash also covers the node public key
  (`x25519_kem_secret_binds_node_public_key`; plant `pkbind`).
- **X-Wing.** The combiner hashes the X25519 ciphertext and public key next to both secrets
  (`SHA3-256(ss_M || ss_X || ct_X || pk_X || label)`), and the ML-KEM part behaves as above. Tested on both the crate
  and the cached-key path, including a flip of the ignored top bit of `ct_X` (plant `ctxtop` hashes `ct_X` with that
  bit cleared and turns the equality and tamper tests red).
- **Classical baseline.** The same top-bit flip of alpha passes the MAC (the hop derives the same secret) but lands
  on the same replay tag, so the cache drops it (`classical_alpha_top_bit_is_caught_by_replay_tag`). The replay
  cache, not the MAC, is what stops this copy.

Replay tags must be kept for as long as the node key is valid; key rotation bounds the cache. This is the same for
every scheme here.

## Tagging

A tagging attacker modifies a packet at one point and looks for the modification later on the path.

- **Header.** Each hop's MAC covers its whole routing block, which carries the next hop's MAC and ciphertext, so a
  change anywhere in the routing block is caught at the next hop that reads it; a change to the leading ciphertext
  changes the secret (above) and is caught at that hop. `tamper_*` flips bits in the ciphertext, in every forward
  slot, in the exit slot and in the MAC, at hop 0 and in the header forwarded to hop 1, and expects a MAC failure
  every time.
- **Payload.** Outside this header lab. A header-only MAC leaves the payload to a wide-block cipher (Lioness in the
  Sphinx paper and in hisoka-io/nox), so a modified payload decrypts to noise at the exit. This holds for every
  per-hop KEM here: in a full packet the payload keys would come from the same per-hop secret.

## What changes with a KEM per hop

- No group element is blinded, so per-hop malleability of alpha (the classical case above) disappears, and the
  node does one decapsulation instead of a Diffie-Hellman plus a blinding multiplication.
- The ciphertexts are fresh per hop and travel encrypted inside the routing stream, so an observer between hops sees
  a fresh leading ciphertext at every hop, as with a re-blinded alpha.
- The header grows by one ciphertext per hop (see RESULTS.md), and the node's public key grows to the KEM's
  encapsulation key (1,184 B for ML-KEM-768, 1,216 B for X-Wing) in the directory.
