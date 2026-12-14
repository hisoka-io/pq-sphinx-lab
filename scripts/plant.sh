#!/usr/bin/env bash
# Show that the tests can fail: plant one bug at a time, run the tests (expect red), restore the file
# byte-identical (checked by sha256), run again (expect green).
# Usage: bash scripts/plant.sh [logdir]   (from the repo root; default logdir runs/plant)
# RUNNER, if set, prefixes every cargo command (for example a memory-capped wrapper).
set -uo pipefail
cd "$(dirname "$0")/.."
logs=${1:-runs/plant}
mkdir -p "$logs"
backup=$(mktemp)
trap 'rm -f "$backup"' EXIT
run_tests() { ${RUNNER:-} cargo test --release --test header 2>&1; }
status=0

plant() { # id file perl-substitution expected-failing-test-pattern
  local id=$1 f=$2 sub=$3 want=$4 before after failed green
  before=$(sha256sum "$f" | cut -d' ' -f1)
  cp "$f" "$backup"
  perl -0pi -e "$sub" "$f"
  if [ "$(sha256sum "$f" | cut -d' ' -f1)" = "$before" ]; then echo "PLANT $id: substitution did not apply"; status=1; return; fi
  run_tests > "$logs/plant-$id-red.log"
  cp "$backup" "$f"
  after=$(sha256sum "$f" | cut -d' ' -f1)
  [ "$after" = "$before" ] || { echo "PLANT $id: restore mismatch"; status=1; return; }
  run_tests > "$logs/plant-$id-green.log"
  failed=$(grep -E '^test .* FAILED$' "$logs/plant-$id-red.log" | awk '{print $2}' | sort | tr '\n' ' ')
  green=$(grep -E '^test result:' "$logs/plant-$id-green.log" | grep -v ' 0 passed' | tail -1)
  echo "PLANT $id $f sha256=$before restored=$after"
  echo "  red:   $failed"
  echo "  green: $green"
  if ! echo "$failed" | grep -qE "$want"; then echo "  expected a failing test matching /$want/"; status=1; fi
  if ! echo "$green" | grep -q ' 0 failed'; then echo "  green run did not pass"; status=1; fi
}

# 1. Drop the header MAC check: every tamper test must fail.
plant mac      src/sphinx.rs    's/if mac\(&k\.mu, beta\)\.ct_eq\(gamma\)\.unwrap_u8\(\) != 1 \{/if false {/' 'tamper_'
# 2. Record the replay tag but never refuse: every replay test must fail.
plant replay   src/sphinx.rs    's/if !seen\.insert\(k\.tag\) \{/if { seen.insert(k.tag); false } {/' 'replay_'
# 3. Stop hashing the X25519 ciphertext into the secret: the top-bit flip of ct now verifies.
plant x25519ct src/kem.rs       's/Digest::update\(&mut h, ct\);\n    Digest::update\(&mut h, pk\);/Digest::update(&mut h, pk);/' 'tamper_x25519'
# 4. Drop ct_X from the cached X-Wing combiner: vectors and equality with the crate must fail.
plant xwingctx src/kem.rs       's/Digest::update\(&mut h, ct_x\);\n//' 'xwing_'
# 5. Drop the classical header MAC check.
plant cmac     src/classical.rs 's/if mac\(&k\.mu, beta\)\.ct_eq\(gamma\)\.unwrap_u8\(\) != 1 \{/if false {/' 'classical_round_trip'
# 6. Break the Sphinx filler: multi-hop round trips must fail.
plant filler   src/sphinx.rs    's/\*b \^= ks\[start \+ j\];/*b ^= 0;/' 'round_trip_'
# 7. Drop the node public key from the X25519 KEM hash: the pk-binding test must fail.
plant pkbind   src/kem.rs       's/Digest::update\(&mut h, ct\);\n    Digest::update\(&mut h, pk\);/Digest::update(&mut h, ct);/' 'x25519_kem_secret_binds'
# 8. Treat an unknown routing flag as an exit: the unknown-flag tests must fail.
plant flag     src/sphinx.rs    's/f => Err\(SphinxError::Flag\(f\)\),/_ => Ok(Processed::Exit { dest: addr, tag: k.tag }),/' 'unknown_flag_refused'
# 9. Derive the replay tag with the stream-key label: the key-separation test must fail.
plant keysep   src/sphinx.rs    's/tag: labelled\(b"pq-sphinx-lab replay v1", ss\)/tag: labelled(b"pq-sphinx-lab rho v1", ss)/' 'hop_keys_are_separated'
# 10. Hash ct_X with its top bit cleared in the cached X-Wing combiner: equality with the crate must fail.
plant ctxtop   src/kem.rs       's/Digest::update\(&mut h, ct_x\);/Digest::update(&mut h, { let mut y = ct_x; y[31] &= 0x7f; y });/' 'xwing_cached_equals'
exit $status
