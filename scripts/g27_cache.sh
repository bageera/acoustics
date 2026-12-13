#!/usr/bin/env bash
# G27-F operational prototype: content-addressed mixed-derivative cache.
# Key = sha256(payload) + sha256(sidecar) + renderer version + output config.
# Uses ONLY existing ACOUSTICS/ffmpeg command lines; atomic publish (mv).
# The prototype writes untagged FLAC (tags are D1's already-receipted
# pass, unchanged); cache mechanics are what gate F receipts.
#   ponytail: untagged outputs; production wraps the D1 tag-transfer step.
# Hardening (post-52a89d3 review): per-job staging INSIDE the cache dir —
# pid-unique tmp dirs, same filesystem as the final mv, so the
# rename-atomicity guarantee always holds (no cross-fs exposure); each
# publish gets a .sha256 sidecar and WARM HITS re-verify it — a mismatched
# or missing checksum purges the artifact and regenerates (self-healing).
# No lock: same-key concurrent writers stage separate pid dirs and mv
# identical bytes (idempotent). Bounded concurrency lives in the caller
# (xargs -P N), not here — one process = one job is the tool's contract.
set -euo pipefail
CACHE="${G27_CACHE:-$HOME/navidrome/g27-cache}"
RENDERER="acoustics-0.13.0"
OUTCFG="flac16-96k"
HERE="$(cd "$(dirname "$0")/.." && pwd)"   # repo root (script lives in scripts/)
CLI="$HERE/target/release/acoustics"
FF="docker exec -i navidrome-g26 ffmpeg -v error"
TMP="${G27_TMP:-$CACHE/.staging}"          # staging lives ON the cache fs by default
mkdir -p "$CACHE" "$TMP"

key_for() {  # payload sidecar
  local p=$1 s=$2
  { cat "$p" "$s"; echo "$RENDERER $OUTCFG"; } | shasum -a 256 | cut -d' ' -f1
}

preflight_storage() {  # required-bytes check on the cache filesystem
  local need=$1 vol
  vol=$(df -k "$CACHE" | awk 'NR==2 {print $4}')
  [ $((vol * 1024)) -ge "$need" ]
}

sweep_tmp() {
  find "$TMP" -maxdepth 1 -user "$(id -un)" -name 'tmp-*' -mmin +60 -exec rm -rf {} + 2>/dev/null || true
}

cmd_request() {  # request <payload.acoust> <sidecar.acaux> <outname>
  local payload=$1 aux=$2 name=$3 key out sha stage hit
  sweep_tmp
  key=$(key_for "$payload" "$aux")
  out="$CACHE/$key-$name"
  sha="$CACHE/$key-$name.sha256"
  # warm hit: re-verify the published artifact (self-healing cache)
  hit=0
  if [ -f "$out" ] && [ -f "$sha" ] &&
     [ "$(shasum -a 256 "$out" | cut -d' ' -f1)" = "$(cut -d' ' -f1 "$sha")" ]; then
    echo "WARM $key $name ($(stat -f%z "$out") B)"
    echo "$out"
    return 0
  fi
  [ -f "$out" ] || [ -f "$sha" ] || hit=1   # genuinely cold
  rm -f "$out" "$sha"                        # purge unverifiable/partial artifacts
  ( cd "$HERE" && "$CLI" aux verify "$payload" "$aux" >/dev/null ) || {
    echo "REFUSE binding mismatch: $payload + $aux"; return 3; }
  local psize
  psize=$(stat -f%z "$payload")
  preflight_storage $((psize * 5)) || { echo "REFUSE insufficient storage for $name"; return 4; }
  stage="$TMP/tmp-$key.$$"                   # per-job, pid-unique, ON the cache fs
  mkdir -p "$stage"
  ( cd "$HERE" && "$CLI" aux mix "$payload" "$aux" "$stage/out.wav" >/dev/null )
  $FF -i pipe:0 -c:a flac -f flac pipe:1 < "$stage/out.wav" > "$stage/out.flac"
  [ -s "$stage/out.flac" ] || { echo "REFUSE empty transcode $name"; return 5; }
  rm -rf "$stage/out.wav"
  shasum -a 256 "$stage/out.flac" | cut -d' ' -f1 > "$stage/out.sha256"
  mv "$stage/out.sha256" "$sha" && mv "$stage/out.flac" "$out"   # atomic, same-fs
  rm -rf "$stage"
  echo "COLD $key $name ($(stat -f%z "$out") B)"
  echo "$out"
}

cmd_verify() {  # verify <published.flac> <payload> <sidecar> — no silent substitution
  local out=$1 payload=$2 aux=$3 key
  key=$(key_for "$payload" "$aux")
  case "$(basename "$out")" in
    "$key"*) ( cd "$HERE" && "$CLI" aux verify "$payload" "$aux" >/dev/null ) &&
      echo "PUBLISHED-BINDING OK $out" ;;
    *) echo "REFUSE published file does not match key (substitution risk)"; return 6 ;;
  esac
}

cmd_clean() { find "$TMP" -maxdepth 1 -user "$(id -un)" -name 'tmp-*' -exec rm -rf {} + 2>/dev/null; echo "cleaned"; }

case "${1:-}" in
  request) shift; cmd_request "$@" ;;
  verify) shift; cmd_verify "$@" ;;
  clean) cmd_clean ;;
  *) echo "usage: g27_cache.sh request|verify|clean" ;;
esac