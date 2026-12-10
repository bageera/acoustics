#!/usr/bin/env bash
# G24-A corpus fetcher — the applied-research genre corpus (CC0, hash-locked).
# Files are LARGE (~110 MB total): stored under testdata/g24/ which is
# GITIGNORED — acquisition is reproducible from this script + the locked
# hashes (the repo carries the recipe + provenance, not the bytes).
# Provenance: OpenGameArt.org per-file licenses (recorded below); the
# classical piano class re-uses the g12 acquisition (same source URL +
# hash). Provenance table: docs/g24-program.md.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p testdata/g24
export UA="acoustics-g24/0.1 (github.com/bageera/acoustics)"

fetch() {
  local name="$1" url="$2" want="$3"
  local out="testdata/g24/$name"
  if [ -f "$out" ] && [ "$(shasum -a 256 "$out" | awk '{print $1}')" = "$want" ]; then
    echo "have (verified): $out"
    return
  fi
  curl -sL -m 600 -A "$UA" "$url" -o "$out"
  local got
  got="$(shasum -a 256 "$out" | awk '{print $1}')"
  if [ "$got" != "$want" ]; then
    echo "FAIL: $name hash mismatch (got $got, want $want)" >&2
    exit 1
  fi
  echo "fetched (verified): $out"
}

# Wikimedia Commons (CC0): piano performance, 16-bit stereo 44.1k — the
# g12 emotional_piano acquisition, re-fetching under the g24 tree so the
# program's corpus directory is self-contained.
fetch classical_piano.wav \
  "https://commons.wikimedia.org/wiki/Special:FilePath/Emotional_piano.wav" \
  "9661f81d37c59f230b324b830ab68c0482336af3ec117c92e73108ffb4095f15"
# Wikimedia Commons (CC0, uploader Daniel William Lawrence): two FULL
# instrumental albums as the G24-F independent evaluation holdouts —
# never used in A-E; 16-bit PCM stereo 48 kHz. Provenance pages:
#   A: https://commons.wikimedia.org/wiki/File:A_Land_of_Corn_and_Wine_-_Daniel_William_Lawrence_-_Archival,_Instrumental_Blues_and_Folk_Music_Recording.wav
#   B: https://commons.wikimedia.org/wiki/File:Blessed_is_the_Wood_-_Full_Album_-_Daniel_William_Lawrence_-_Instrumental_Americana,_Blues,_Folk.wav
fetch g24f_holdout_a.wav \
  "https://commons.wikimedia.org/wiki/Special:FilePath/A%20Land%20of%20Corn%20and%20Wine%20-%20Daniel%20William%20Lawrence%20-%20Archival%2C%20Instrumental%20Blues%20and%20Folk%20Music%20Recording.wav" \
  "39512f9f0ad63f63a10b2a2ee3a3e82edcb03b4fec00bcb84469bd6fa7875b99"
fetch g24f_holdout_b.wav \
  "https://commons.wikimedia.org/wiki/Special:FilePath/Blessed%20is%20the%20Wood%20-%20Full%20Album%20-%20Daniel%20William%20Lawrence%20-%20Instrumental%20Americana%2C%20Blues%2C%20Folk.wav" \
  "56292c2eb2bb27d1c6106d8fd377399640de83bb5aede7ad4134445bb7772f15"
# OpenGameArt (CC0, uploader Pro Sensory): jazz instrumental,
# 16-bit stereo 44.1k
fetch jazz.wav \
  "https://opengameart.org/sites/default/files/Jazz.wav" \
  "4214c563b8d53ff7da230f96253276bc8efe82dba8c6c93d8740d4b471aa3e48"
# OpenGameArt (CC0, "Of Far Different Nature"): electro/funky house,
# 16-bit stereo 44.1k
fetch electro_funk.wav \
  "https://opengameart.org/sites/default/files/Of%20Far%20Different%20Nature%20-%20Funky%20House%20%28CC0%29.wav" \
  "63e07cb24cbed4681eb760067f7109c190eb0b16ec14ca8e5aeb2727ebb28034"
# OpenGameArt (CC0, RUOK): 160-BPM electronic loop, 16-bit stereo 96k.
# NOTE G24-A format finding: most OGA/Commons music "WAV" masters are
# IEEE-float (format 3 — synth_3, void_estate, and the 64 MB Boston Pops
# 1954 recording all probed float); the engine is 16-bit PCM only and
# originals are never converted. 16-bit-PCM masters are the scarce
# resource; each find gets hash-locked here.
fetch electronic_loop.wav \
  "https://opengameart.org/sites/default/files/160bpm_electronic_loop.wav" \
  "c660a0ac9cdf06e5abe2ce83021319c589b6b43b265d87b97e679fb9d8bb8943"
# OpenGameArt (CC0, Emma_MA): jazz n' brass loop (90s-console-style),
# 16-bit stereo 44.1k
fetch jazz_brass.wav \
  "https://opengameart.org/sites/default/files/jazznbrass%20loop.wav" \
  "015a8b9e20f6a07a63e017faf8dc71d91e1d96eccb30c8688f0baf71973ebf08"
# OpenGameArt (CC0, Wolfgang_, "At Home - Orchestral"): calm cinematic
# orchestral piece, 16-bit stereo 44.1k
fetch cinematic_calm.wav \
  "https://opengameart.org/sites/default/files/cinematic-calm.wav" \
  "2977b4e410edc2d21269406b0d464f3602c4678fbd81d81d6b8b36e30963360f"

file testdata/g24/*.wav
echo "G24 corpus verified: 6 classes, hash-locked."
