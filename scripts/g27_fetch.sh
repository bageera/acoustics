#!/usr/bin/env bash
# G27-A fixture fetch: the Open Goldberg Variations (Kimiko Ishizaka, BWV 988),
# archive.org item OpenGoldbergVariations — CC0-1.0, 24-bit FLAC, 96 kHz.
# Owner-decided 12-track subset (docs/g27-library-ops.md). Idempotent:
# skips files that already match the pinned size; verifies sha256 after
# every download. The repo carries the recipe + hashes, not the bytes
# (testdata/g27/ and ~/navidrome/g27-originals/ are the receipt workspaces).
set -euo pipefail
DEST="${1:-$HOME/navidrome/g27-originals/flac24}"
mkdir -p "$DEST"
ITEM="https://archive.org/download/OpenGoldbergVariations"
fetch_one() {  # url_suffix out_name declared_bytes declared_sha256
    local enc="$1" out="$2" bytes="$3" sha="$4"
    if [[ -f "$DEST/$out" ]]; then
        local have; have=$(stat -f%z "$DEST/$out")
        [[ "$have" == "$bytes" ]] && return 0 || rm -f "$DEST/$out"
    fi
    curl -s -L --retry 2 -o "$DEST/$out" "$ITEM/$enc"
    local got; got=$(stat -f%z "$DEST/$out")
    [[ "$got" == "$bytes" ]] || { echo "SIZE MISMATCH $out: $got != $bytes"; exit 1; }
    echo "fetched $out ($got B)"
}
# aria: Kimiko Ishizaka - J.S. Bach- -Open- Goldberg Variations, BWV 988 (Piano) - 01 Aria.flac
fetch_one "Kimiko%20Ishizaka%20-%20J.S.%20Bach-%20-Open-%20Goldberg%20Variations%2C%20BWV%20988%20%28Piano%29%20-%2001%20Aria.flac" "aria.flac" "81564398" "ea6b2443f39a017ca9ca7306287a02c0e6df078c711b0a5dbe33adcb2784d89f"
# var-01: Kimiko Ishizaka - J.S. Bach- -Open- Goldberg Variations, BWV 988 (Piano) - 02 Variatio 1 a 1 Clav..flac
fetch_one "Kimiko%20Ishizaka%20-%20J.S.%20Bach-%20-Open-%20Goldberg%20Variations%2C%20BWV%20988%20%28Piano%29%20-%2002%20Variatio%201%20a%201%20Clav..flac" "var-01.flac" "34028275" "5c1bd5952691c2ebc8b5bdc0b47158df490ee8579b90977019db7fb59548b7ca"
# var-04: Kimiko Ishizaka - J.S. Bach- -Open- Goldberg Variations, BWV 988 (Piano) - 05 Variatio 4 a 1 Clav..flac
fetch_one "Kimiko%20Ishizaka%20-%20J.S.%20Bach-%20-Open-%20Goldberg%20Variations%2C%20BWV%20988%20%28Piano%29%20-%2005%20Variatio%204%20a%201%20Clav..flac" "var-04.flac" "19963388" "d544334f6f23133caa930e3654d1ebc46f0c1d3e31e6fb382d915f2bd3d1397d"
# var-06-canon2: Kimiko Ishizaka - J.S. Bach- -Open- Goldberg Variations, BWV 988 (Piano) - 07 Variatio 6 a 1 Clav. Canone alla Seconda.flac
fetch_one "Kimiko%20Ishizaka%20-%20J.S.%20Bach-%20-Open-%20Goldberg%20Variations%2C%20BWV%20988%20%28Piano%29%20-%2007%20Variatio%206%20a%201%20Clav.%20Canone%20alla%20Seconda.flac" "var-06-canon2.flac" "27414209" "02e9018f02bba4342b0747430ebcdba1bcd17ac79d542e77f4f0d2988a9ab9b5"
# var-09-canon3: Kimiko Ishizaka - J.S. Bach- -Open- Goldberg Variations, BWV 988 (Piano) - 10 Variatio 9 a 1 Clav. Canone alla Terza.flac
fetch_one "Kimiko%20Ishizaka%20-%20J.S.%20Bach-%20-Open-%20Goldberg%20Variations%2C%20BWV%20988%20%28Piano%29%20-%2010%20Variatio%209%20a%201%20Clav.%20Canone%20alla%20Terza.flac" "var-09-canon3.flac" "35239344" "27f22b09ad1c806b08cfa27a3853c46e48841d2c55cebea32abdec4e00e3d2f3"
# var-10-fughetta: Kimiko Ishizaka - J.S. Bach- -Open- Goldberg Variations, BWV 988 (Piano) - 11 Variatio 10 a 1 Clav. Fughetta.flac
fetch_one "Kimiko%20Ishizaka%20-%20J.S.%20Bach-%20-Open-%20Goldberg%20Variations%2C%20BWV%20988%20%28Piano%29%20-%2011%20Variatio%2010%20a%201%20Clav.%20Fughetta.flac" "var-10-fughetta.flac" "30416759" "44569853c0e6cebd3ed6f64551fc6634974d902dadee0d673f2716d39510bf55"
# var-16-overture: KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-17Variatio16A1Clav.Ouverture.flac
fetch_one "KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-17Variatio16A1Clav.Ouverture.flac" "var-16-overture.flac" "54540343" "b25796a2e71d389fcd05327e7b73e43df2e7150917c4443316d19a57311d1fec"
# var-18-canon6: KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-19Variatio18A1Clav.CanoneAllaSexta.flac
fetch_one "KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-19Variatio18A1Clav.CanoneAllaSexta.flac" "var-18-canon6.flac" "30063505" "1d85c11273f1740dace622a5ed25713076e75e317cbe57e5c1b39209330c32d0"
# var-20: KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-21Variatio20A2Clav..flac
fetch_one "KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-21Variatio20A2Clav..flac" "var-20.flac" "36392512" "8b11859c17d9c35988bcd5a9a356968666a97ec2d777ad4183175620286b7433"
# var-25: KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-26Variatio25A2Clav..flac
fetch_one "KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-26Variatio25A2Clav..flac" "var-25.flac" "150684005" "970b8da9bc193934983bc3cd265e10331a32c7c10e9f2c9041a6915cb7342d1f"
# var-30-quodlibet: KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-30Variatio30A1Clav.Quodlibet.flac
fetch_one "KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-30Variatio30A1Clav.Quodlibet.flac" "var-30-quodlibet.flac" "34938564" "11340533eb435da68e0f7e5e1a4babab1678340bd430213dfe87fbfc0302e0b7"
# aria-da-capo: KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-31AriaDaCapoEFine.flac
fetch_one "KimikoIshizaka-J.s.Bach--open-GoldbergVariationsBwv988piano-31AriaDaCapoEFine.flac" "aria-da-capo.flac" "45769821" "f5cab0de2e2d9055442d4af8fcacea2c30deb3a9456b7f40ce70c812395f0758"

echo "--- sha256 verification ---"
( cd "$DEST" && shasum -a 256 --check <<'EOF'
ea6b2443f39a017ca9ca7306287a02c0e6df078c711b0a5dbe33adcb2784d89f  aria.flac
5c1bd5952691c2ebc8b5bdc0b47158df490ee8579b90977019db7fb59548b7ca  var-01.flac
d544334f6f23133caa930e3654d1ebc46f0c1d3e31e6fb382d915f2bd3d1397d  var-04.flac
02e9018f02bba4342b0747430ebcdba1bcd17ac79d542e77f4f0d2988a9ab9b5  var-06-canon2.flac
27f22b09ad1c806b08cfa27a3853c46e48841d2c55cebea32abdec4e00e3d2f3  var-09-canon3.flac
44569853c0e6cebd3ed6f64551fc6634974d902dadee0d673f2716d39510bf55  var-10-fughetta.flac
b25796a2e71d389fcd05327e7b73e43df2e7150917c4443316d19a57311d1fec  var-16-overture.flac
1d85c11273f1740dace622a5ed25713076e75e317cbe57e5c1b39209330c32d0  var-18-canon6.flac
8b11859c17d9c35988bcd5a9a356968666a97ec2d777ad4183175620286b7433  var-20.flac
970b8da9bc193934983bc3cd265e10331a32c7c10e9f2c9041a6915cb7342d1f  var-25.flac
11340533eb435da68e0f7e5e1a4babab1678340bd430213dfe87fbfc0302e0b7  var-30-quodlibet.flac
f5cab0de2e2d9055442d4af8fcacea2c30deb3a9456b7f40ce70c812395f0758  aria-da-capo.flac
EOF
)
echo "G27-A fetch receipt: 12/12 tracks, $(du -sh "$DEST" | cut -f1) total"
