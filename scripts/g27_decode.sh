#!/usr/bin/env bash
# G27-A decode receipts: 24-bit FLAC -> 16-bit WAV, BOTH variants
# (plain truncate = the ffmpeg default s24->s16 = EXACT arithmetic >>8 of
# the 24-bit value, and triangular-dither). Decodes run through the
# navidrome container's ffmpeg (the host has none): ffmpeg -i in -map_metadata 0
# [dither] -c:a pcm_s16le -f wav out. Rates stay 96 kHz (no resampling —
# an SRC would make reconstruction vs the original unmeasurable). The
# hashes below are the re-verification targets (gate F idempotency).
set -euo pipefail
FFMPEG="docker exec -i navidrome-g26 ffmpeg -v error"
SRC="${1:-$HOME/navidrome/g27-originals/flac24}"
OUT="${2:-$HOME/navidrome/g27-derivatives}"
receipt() {
    local short="$1" variant="$2" sha="$3" bytes="$4" dither="$5"
    local dir="$OUT/wav16-$variant"
    local out="$dir/$short.wav"
    mkdir -p "$dir"
    if [[ -f "$out" ]]; then
        local have; have=$(stat -f%z "$out")
        [[ "$have" == "$bytes" ]] || { echo "REGENERATE $out (size $have != $bytes)"; rm -f "$out"; }
    fi
    if [[ ! -f "$out" ]]; then
        $FFMPEG -i "$SRC/$short.flac" -map_metadata 0 ${dither}-c:a pcm_s16le -f wav pipe:1 < "$SRC/$short.flac" > "$out"
    fi
    local got; got=$(shasum -a 256 "$out" | cut -d' ' -f1)
    [[ "$got" == "$sha" ]] || { echo "SHA MISMATCH $out"; exit 1; }
    echo "$short/$variant OK ($bytes B)"
}
receipt "aria" "trunc" "c92760268d5a751bd2fbee800860581ebdf1eadd115fb759a5987cebfff45f49" "115015974" \
  ""
receipt "aria" "dither" "8d1d789de2c62be202fdbecb748480ab1e958b2ad606e0a652050ba2a343b8f0" "115015974" \
  "-dither_method triangular "
receipt "var-01" "trunc" "d81a3812c58c62e1f5a97b3b59dad2d6159a44a3648e200b04d1a724252ebbba" "44339510" \
  ""
receipt "var-01" "dither" "64540b9ff2ae0ad932b442a0d8e2ee511e6f764ba231cc55d94af313d91f4502" "44339510" \
  "-dither_method triangular "
receipt "var-04" "trunc" "bbd82679fede49b112a89bfc87f0efa17ec1f9a17421d31cb1cfb77fc022d897" "26332470" \
  ""
receipt "var-04" "dither" "cbf554f4fc8316c3d3c8e04dd0dcd8fdeb68015f81b0961e323ff4a70a8a8a4c" "26332470" \
  "-dither_method triangular "
receipt "var-06-canon2" "trunc" "15591be4087050851f6c36c95c1b0a4865539ffd47c46ea297acf02ae3df048e" "37668170" \
  ""
receipt "var-06-canon2" "dither" "4135e10e4a598197d11b5f940819d57875acff5226170425f97c9af3affcb810" "37668170" \
  "-dither_method triangular "
receipt "var-09-canon3" "trunc" "15b14daf918c5b370793002b6dec9060e3b992832ed507f6d9098f221460a49f" "48476486" \
  ""
receipt "var-09-canon3" "dither" "3e6a44982f6fb7930863af0490dd0768fdc44fc9c713a8fbebff3d0b5d15a420" "48476486" \
  "-dither_method triangular "
receipt "var-10-fughetta" "trunc" "7c69f8ef23e5c78cdfa40a2ba65fd4580b9adaf7814d9f5727f39b52b4976291" "40607042" \
  ""
receipt "var-10-fughetta" "dither" "0d2a3ef8a864824da077500501561195cb7329690ee654fdd38b6586af7efae3" "40607042" \
  "-dither_method triangular "
receipt "var-16-overture" "trunc" "7d1876298416751cc65f7841ae5ccbdde9b5e03216266025268dc99756183d80" "72448318" \
  ""
receipt "var-16-overture" "dither" "c0591a8892a72c2ae1d12f5444fcfca9bc9fc42c29832a9c270b8fc0f32a2dc5" "72448318" \
  "-dither_method triangular "
receipt "var-18-canon6" "trunc" "f401df7a6102621138d9ad96d6428bac5d3ae890de450cdf0160d0da401689ac" "41963846" \
  ""
receipt "var-18-canon6" "dither" "97f148a64f3c92824b2aac62db096e3b168637579ab0003d2a9bf6e4c32ce1ce" "41963846" \
  "-dither_method triangular "
receipt "var-20" "trunc" "b9e195c0079f7bc19806a66450fbff98c2e68ca47fe3563bb38af171dfa3e0e6" "48092472" \
  ""
receipt "var-20" "dither" "a8025d1361ff19a4333573a1c01989c99ec54bc532954c9b3d91ab6df012acf8" "48092472" \
  "-dither_method triangular "
receipt "var-25" "trunc" "229ec84dc9d94addbb33f96c074770d702515da34cefe44b60665498e365743f" "214390072" \
  ""
receipt "var-25" "dither" "94a976e69ffe62e679227a33d824bc6146d687d281de2fb207fdd160231683a5" "214390072" \
  "-dither_method triangular "
receipt "var-30-quodlibet" "trunc" "a28c91f2dc7d71693164bc611997dbb70d35b6133e727c436dfd9f785b63474b" "46546242" \
  ""
receipt "var-30-quodlibet" "dither" "30cb18b5d085e96312859108104999ac618baaf5f7bc47311cfac683bf718085" "46546242" \
  "-dither_method triangular "
receipt "aria-da-capo" "trunc" "9084778230e882b0c84b7bde948283c6784051622542b8cc2a1997e53f4ffd55" "65331520" \
  ""
receipt "aria-da-capo" "dither" "45ce10055c4dc26b464f6ba69511e55a22cfee09ff455b537f7da68e02e1771a" "65331520" \
  "-dither_method triangular "
echo "G27-A decode receipts complete"
