#!/bin/bash
# G25-A — the isolated per-profile RSS sweep (the G25 execution gate's P0,
# the 0.12.0 resource statement's flagged follow-up).
#
# Protocol: every (class, profile) cell runs in a FRESH test-binary process
# under /usr/bin/time -l, so no allocator cache can carry from an earlier
# cell or from an earlier recording (the same isolated-probe protocol that
# corrected the G21-M memory attribution). One CSV row per cell:
# target/g25_rss.csv (raw cell logs: target/g25_cells/). Receipts carry the
# exact bytes, the decode-exactness proof, the PCM digest and the encode
# allocation count; the shell adds peak RSS (macOS ru_maxrss, bytes) and
# wall seconds.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"

mkdir -p target/g25_cells
# build once, then drive the test binary directly — no cargo in the timed path
cargo test --release --locked g25_isolated_profile_cell --no-run \
  2>&1 | tee target/g25_build.log >/dev/null
BIN=$(grep 'unittests src/lib.rs' target/g25_build.log \
  | grep -oE 'target/release/deps/acoustics-[0-9a-f]+' | tail -1)
[ -n "$BIN" ] || { echo "G25: lib test binary not found (see target/g25_build.log)"; exit 1; }

{
  echo "# machine: $(sysctl -n machdep.cpu.brand_string) / macOS $(sw_vers -productVersion) / $(uname -m) / $(sysctl -n hw.memsize) bytes RAM"
  echo "# build: $(git rev-parse --short HEAD) $BIN"
} > target/g25_machine.txt
cat target/g25_machine.txt

CSV=target/g25_rss.csv
# resumable: rows survive a failed run; re-run continues where it stopped
[ -f "$CSV" ] || echo "class,profile,n_samples,mono,out_bytes,encode_ms,total_ms,encode_allocs,max_rss_bytes,wall_s,pcm_sha256" > "$CSV"

kv() { printf '%s\n' "$2" | tr ' ' '\n' | grep "^$1=" | cut -d= -f2-; }

for class in piano birds river speech1 speech2 speech3; do
  for profile in fast balanced maximum; do
    if grep -q "^$class,$profile," "$CSV"; then
      echo "--- G25 cell $class:$profile already measured, skipping"
      continue
    fi
    log="target/g25_cells/${class}_${profile}.log"
    echo "=== G25 cell $class:$profile ==="
    start=$(date +%s)
    G25_CELL="$class:$profile" /usr/bin/time -l "$BIN" g25_isolated_profile_cell \
      --ignored --nocapture >"$log" 2>&1 || {
        echo "G25 CELL FAILED: $class:$profile (last lines of $log):"
        tail -20 "$log"
        exit 1
      }
    wall=$(($(date +%s) - start))
    recv=$(grep -m1 '^G25R ' "$log")
    [ -n "$recv" ] || { echo "G25: no receipt in $log"; exit 1; }
    echo "$class,$profile,$(kv n "$recv"),$(kv mono "$recv"),$(kv out_bytes "$recv"),\
$(kv encode_ms "$recv"),$(kv total_ms "$recv"),$(kv encode_allocs "$recv"),\
$(grep 'maximum resident set size' "$log" | head -1 | awk '{print $1}'),$wall,\
$(kv pcm_sha "$recv")" | tr -d ' ' >> "$CSV"
  done
done

echo "G25-A sweep complete: $CSV"
cat "$CSV"
