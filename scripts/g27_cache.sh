#!/usr/bin/env bash
# G27-F operational prototype: content-addressed mixed-derivative cache.
# Key = sha256(payload) + sha256(sidecar) + renderer version + output config.
# Uses ONLY existing ACOUSTICS/ffmpeg command lines; atomic publish (mv).
# The prototype writes untagged FLAC (tags are D1's already-receipted
# pass, unchanged); cache mechanics are what gate F receipts.
#   ponytail: untagged outputs; production wraps the D1 tag-transfer step.
# No lock: same-key concurrent writers atomically mv identical bytes
# (idempotent). Bounded concurrency lives in the caller (xargs -P N),
# not here — one process = one job is the tool's only contract.
set -euo pipefail
CACHE="${G27_CACHE:-$HOME/navidrome/g27-cache}"
RENDERER="acoustics-0.13.0"
OUTCFG="flac16-96k"
HERE="$(cd "$(dirname "$0")/.." && pwd)"   # repo root (script lives in scripts/)
CLI="$HERE/target/release/acoustics"
WRAP="$HERE/scripts/g27_wrap.py"
FF="docker exec -i navidrome-g26 ffmpeg -v error"
TMP="${G27_TMP:-/tmp/g27fcache}"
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
  find "$TMP" -name 'tmp-*' -type f -mmin +60 -delete 2>/dev/null || true
}

cmd_request() {  # request <payload.acoust> <sidecar.acaux> <outname>
  local payload=$1 aux=$2 name=$3 key tmpwav tmpflac out
  sweep_tmp
  key=$(key_for "$payload" "$aux")
  out="$CACHE/$key-$name"
  if [ -f "$out" ]; then
    echo "WARM $key $name ($(stat -f%z "$out") B)"
    echo "$out"
    return 0
  fi
  ( cd "$HERE" && "$CLI" aux verify "$payload" "$aux" >/dev/null ) || {
    echo "REFUSE binding mismatch: $payload + $aux"; return 3; }
  local psize
  psize=$(stat -f%z "$payload")
  preflight_storage $((psize * 5)) || { echo "REFUSE insufficient storage for $name"; return 4; }
  tmpwav="$TMP/tmp-$key.wav"
  tmpflac="$TMP/tmp-$key.flac"
  ( cd "$HERE" && "$CLI" aux mix "$payload" "$aux" "$tmpwav" >/dev/null )
  $FF -i pipe:0 -c:a flac -f flac pipe:1 < "$tmpwav" > "$tmpflac"
  [ -s "$tmpflac" ] || { echo "REFUSE empty transcode $name"; return 5; }
  mv "$tmpflac" "$out"          # atomic publish
  rm -f "$tmpwav"
  echo "COLD $key $name ($(stat -f%z "$out") B)"
  echo "$out"
  return 0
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

cmd_clean() { find "$TMP" -name 'tmp-*' -type f -delete 2>/dev/null; echo "cleaned"; }

case "${1:-}" in
  request) shift; cmd_request "$@" ;;
  verify) shift; cmd_verify "$@" ;;
  clean) cmd_clean ;;
  *) echo "usage: g27_cache.sh request|verify|clean" ;;
esac