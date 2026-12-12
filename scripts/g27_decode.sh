#!/usr/bin/env bash
# G27-A decode receipts: 24-bit FLAC -> 16-bit WAV, BOTH variants.
# The container ffmpeg decodes to RAW s16le (canonical wrapping is done by
# scripts/g27_wrap.py — the wav muxer's EXTENSIBLE streaming header is
# rejected by the classic-PCM parse, the G24-E lesson). Rates stay 96 kHz
# (no resampling). Variants: plain truncate (ffmpeg default; the exact
# s24>>8 rule measured in the gate doc) and triangular dither.
# The hashes are the re-verification targets (gate F idempotency).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="${1:-$HOME/navidrome/g27-originals/flac24}"
OUT="${2:-$HOME/navidrome/g27-derivatives}"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
decode_one() {
    local short="$1" dither="$2" flacsha="$3" bytes="$4" sha="$5" got
    ( cd "$SRC" && shasum -a 256 --check <<< "$flacsha  $short.flac" >/dev/null )
    local dir
    if [[ -n "$dither" ]]; then dir="$OUT/wav16-dither"; else dir="$OUT/wav16-trunc"; fi
    local out="$dir/$short.wav"
    mkdir -p "$dir"
    if [[ -f "$out" ]]; then
        got=$(stat -f%z "$out")
        [[ "$got" == "$bytes" ]] || { echo "REGENERATE $out"; rm -f "$out"; }
    fi
    if [[ ! -f "$out" ]]; then
        docker exec -i navidrome-g26 ffmpeg -v error -i pipe:0 \
            ${dither:+-dither_method $dither }-c:a pcm_s16le -f s16le pipe:1 \
            < "$SRC/$short.flac" > "$TMP/$short.pcm"
        python3 "$HERE/g27_wrap.py" "$TMP/$short.pcm" "$out" 96000 2 >/dev/null
    fi
    got=$(shasum -a 256 "$out" | cut -d' ' -f1)
    [[ "$got" == "$sha" ]] || { echo "SHA MISMATCH $out"; exit 1; }
    echo "$out OK ($bytes B)"
}
decode_one "aria" "" "ea6b2443f39a017ca9ca7306287a02c0e6df078c711b0a5dbe33adcb2784d89f" "115015680" "9c60524996934c1247097b9a5e3a8a8113fe80a4ff9ade7a18fea23759df434b"
decode_one "aria" "triangular " "ea6b2443f39a017ca9ca7306287a02c0e6df078c711b0a5dbe33adcb2784d89f" "115015680" "3ae1da141e71c808b0b841b13d2e9c58fa59c09e2b286a97b3964366ab123db1"
decode_one "var-01" "" "5c1bd5952691c2ebc8b5bdc0b47158df490ee8579b90977019db7fb59548b7ca" "44339200" "ea683769c1f7b0c1f6101356c80d8044a2ffb18d482bf749a2affad469212de1"
decode_one "var-01" "triangular " "5c1bd5952691c2ebc8b5bdc0b47158df490ee8579b90977019db7fb59548b7ca" "44339200" "295cd7e0b1317c45e9f08dc5bb3db7638196feaa0955dd24d054e1ea1566c13a"
decode_one "var-04" "" "d544334f6f23133caa930e3654d1ebc46f0c1d3e31e6fb382d915f2bd3d1397d" "26332160" "cd20be6c4eecff0421697a775e454e01490e92d9f5721787302f7d74943d23d8"
decode_one "var-04" "triangular " "d544334f6f23133caa930e3654d1ebc46f0c1d3e31e6fb382d915f2bd3d1397d" "26332160" "b454286e034a6cae6cec439e992163fcdac8e4a71052cdf637fc57cc32924cb7"
decode_one "var-06-canon2" "" "02e9018f02bba4342b0747430ebcdba1bcd17ac79d542e77f4f0d2988a9ab9b5" "37667840" "b96bf3b27045cbef67846b43560495f268a09419bbb80a237b974faa1d6ec89f"
decode_one "var-06-canon2" "triangular " "02e9018f02bba4342b0747430ebcdba1bcd17ac79d542e77f4f0d2988a9ab9b5" "37667840" "edc30caed965b5cc21abe4794d53884e0ef73c81ef99b2e9f2978dbdb1ffd708"
decode_one "var-09-canon3" "" "27f22b09ad1c806b08cfa27a3853c46e48841d2c55cebea32abdec4e00e3d2f3" "48476156" "5cb44b9715bc6d6d94378ac043fda1d9230841d0681beca1a813e210e2f264ec"
decode_one "var-09-canon3" "triangular " "27f22b09ad1c806b08cfa27a3853c46e48841d2c55cebea32abdec4e00e3d2f3" "48476156" "ee2a5cdbb7916ff73d57b20132592032190039948ffb108b44a6391ce2f92caf"
decode_one "var-10-fughetta" "" "44569853c0e6cebd3ed6f64551fc6634974d902dadee0d673f2716d39510bf55" "40606720" "c6d3e4dc0ba40962413f391c11be675d40e91a7e1c326bca3ac07861ec215015"
decode_one "var-10-fughetta" "triangular " "44569853c0e6cebd3ed6f64551fc6634974d902dadee0d673f2716d39510bf55" "40606720" "83c54867fe68d0e62c260336d39c6bf40c21db9c0d25435ec0dc2e39aa29c77a"
decode_one "var-16-overture" "" "b25796a2e71d389fcd05327e7b73e43df2e7150917c4443316d19a57311d1fec" "72447996" "2f64680421effa7d10a15a1b191c444ad1921327f4020681c99e3e454533e728"
decode_one "var-16-overture" "triangular " "b25796a2e71d389fcd05327e7b73e43df2e7150917c4443316d19a57311d1fec" "72447996" "4b7e9204a6f59f82a5566f80f94950a16c493af7d3b853b9b93a197d0ac26c9c"
decode_one "var-18-canon6" "" "1d85c11273f1740dace622a5ed25713076e75e317cbe57e5c1b39209330c32d0" "41963516" "b50a04f72667f222522f2e100084a5d07fcf00954813149868c924890960d5ad"
decode_one "var-18-canon6" "triangular " "1d85c11273f1740dace622a5ed25713076e75e317cbe57e5c1b39209330c32d0" "41963516" "5ef7cccbb9e18e669ce0eea5a812cdf508d89633da7419b708e3be58daa5665d"
decode_one "var-20" "" "8b11859c17d9c35988bcd5a9a356968666a97ec2d777ad4183175620286b7433" "48092160" "41952887ca24dfb057b72a542d1d60879546f24468f07cc33fd37ccfdefced4d"
decode_one "var-20" "triangular " "8b11859c17d9c35988bcd5a9a356968666a97ec2d777ad4183175620286b7433" "48092160" "4c90e5e315bc9a2dc82b5daf1bf7eff989e95646dcd498d44ba4d3947c32cef0"
decode_one "var-25" "" "970b8da9bc193934983bc3cd265e10331a32c7c10e9f2c9041a6915cb7342d1f" "214389760" "f09863a22edb59bcd605ede6ce3a51b6954efa6a6a8df616630d73bab1a1b18a"
decode_one "var-25" "triangular " "970b8da9bc193934983bc3cd265e10331a32c7c10e9f2c9041a6915cb7342d1f" "214389760" "55e3de8307d39930db2c4fd50df0a8c9eb0d1da52877db6b176ed9f041e9c1a2"
decode_one "var-30-quodlibet" "" "11340533eb435da68e0f7e5e1a4babab1678340bd430213dfe87fbfc0302e0b7" "46545920" "c6a3872a3258cbbe7f2180468add9c561f1ae3af94d3fe8c0b4340267b3c7352"
decode_one "var-30-quodlibet" "triangular " "11340533eb435da68e0f7e5e1a4babab1678340bd430213dfe87fbfc0302e0b7" "46545920" "042600e77b5da0d6769e26f5d8b4c723c18a95ab7016f9dad0f123f6b7b3ffd7"
decode_one "aria-da-capo" "" "f5cab0de2e2d9055442d4af8fcacea2c30deb3a9456b7f40ce70c812395f0758" "65331208" "07b4d0f5af8e181874bbcd65a1d41e93a676b1d1933c92ebf1fa393f5c83e1b2"
decode_one "aria-da-capo" "triangular " "f5cab0de2e2d9055442d4af8fcacea2c30deb3a9456b7f40ce70c812395f0758" "65331208" "b44889c5b55d583371fd0fde79fe54d4e1cee9ea9be284bee83e9153480a7340"
echo "G27-A decode receipts complete"
