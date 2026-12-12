# G27 — Operational music-library qualification (engineering gate)

Starting checkpoint: G26 CLOSED and ACCEPTED by the owner (647bf9c; the
owner's decision memo freezes the interoperability result). G27 is a NEW
gate in a different class: NOT codec research — it qualification-tests
ACOUSTICS as an everyday participant in Beets/Navidrome library
management, at ALBUM scale.

## Objective

Determine whether the G26 derivative workflow (WAV/ACOUSTICS archive +
ACAUX sidecar + ACAUX-rendered playback derivatives + a standard-codec
Navidrome library) is PRACTICAL TO OPERATE CONTINUOUSLY over a real album,
and whether the storage economics justify the operational complexity.
Storage arithmetic is settled WITH MEASUREMENTS before any custom
Navidrome support is considered (the derivative approach is the gate's
ground truth; no native `.acoust` decoder work).

## Pipeline under test (per album)

```
NAS originals (protected) → Beets (catalog/metadata) → ACOUSTICS archive
(+ optional ACAUX binding) → { original, ACAUX-rendered } playback
derivatives → production-style Navidrome library → actual clients
```

## Gate table (the owner's memo)

| # | Gate | Objective |
|---|------|-----------|
| A | Album ingest | Select 10–15 supported tracks through Beets (real album, catalogued) |
| B | Storage economics | Compare ACOUSTICS-payload vs source vs derivative storage — the go/no-go arithmetic, measured first |
| C | Metadata | Preserve artist, album, track order, artwork and identifiers from ingest through derivatives |
| D | Batch rendering | Verify original/mixed variants and ACAUX binding for every track (the G26 recipe, batched) |
| E | Playback experience | Actual client playback: seeking, transitions, gapless behavior |
| F | Operational reliability | Idempotent re-runs, failed jobs, restarts, safe cleanup — the library survives operator error |
| G | Deployment | Reproduce the workflow in the homelab (alphanas) without changing NAS originals |

## Boundaries (carried from G26's frozen constraints)

- Wire v8 and the ACAUX grammar unchanged; published 0.13.0 unchanged; no
  native Navidrome decode work (derivative approach only).
- NAS/Beets originals are never modified by any gate step — every stage
  either reads originals or writes to separate derivative trees; originals
  re-verified by hash at closure.
- No physiological claim anywhere; digital-delivery language only.
- Isolation rules from G26 carry into every stack step (read-only
  originals; separate derivative trees; explicit admin config for any
  persistent instance — and a unique secret replacing the seeded test
  credential, since ND 0.65's autocreate made `admin` regardless of the
  env var).

## Preconditions and open decisions (before A starts)

1. **Album source**: a real 10–15-track album whose license permits
   hashing + derivative publication (the CC0/hash-locked corpus recipe
   pattern); the choice is an owner decision. Existing G24/G26 fixtures
   are single tracks, not an album.
2. **FLAC decode step**: the ACOUSTICS CLI ingests 16-bit PCM WAV only.
   Source FLACs need a metadata-preserving decode step before encode
   (bit depth is a real constraint: 24-bit sources are outside the CLI's
   current input contract — the gate records the decision either way).
3. **Derivative format**: G26 served WAV derivatives; an album may call
   for FLAC derivatives (Navidrome indexes FLAC) — the size/quality trade
   is part of gate B's measurement, not a predecision.
4. **Client for gate E**: G26 measured server delivery only; E needs a real
   playback client (browser / subsonic client) — selection is open.

## Status

- 2026-12-12: charter opened per the owner's post-G26 decision memo
  ("G27 as an operational qualification gate, not another codec research
  phase"). Nothing measured yet; gates A–G each land receipts in this doc
  per the G-series convention (measured receipts + hashes + honest
  negatives; no gate loosened until its criterion holds).
- 2026-12-12: **gate A album DECIDED by the owner: the Open Goldberg
  Variations — Kimiko Ishizaka, Bach BWV 988** (archive.org item
  `OpenGoldbergVariations`, CC0-1.0, 24-bit FLAC, Aria + 30 variations +
  Aria da Capo). Gate A plans a ~12-track ingested subset through Beets
  (piano-solo continuity with the qualified G24/G26 piano precedent).
- **Gate A — ALBUM INGEST, receipted 2026-12-12** (fetch recipe
  `scripts/g27_fetch.sh` + decode recipe `scripts/g27_decode.sh`, both
  idempotent and hash-locked; the 12-track selection is the owner decision
  recorded above):
  - Fetch: 12 files from the archive.org item, **581,015,123 B total,
    byte-exact against the item's advertised sizes** (the archive's own
    length receipt), per-track sha256s pinned in `scripts/g27_fetch.sh`
    and re-verified (12/12 OK on the idempotency probe; the repo carries
    the recipe + hashes, never the bytes).
  - Bit-format receipts (per track, through the container ffmpeg):
    the FLACs are **96 kHz / 24-bit FLAC** (the embedded cover art rides
    as stream 0; the audio stream decodes 2 ch @ 96,000 — frame arithmetic
    matches the declared durations exactly, e.g. Aria 299.52 s ⋅ 96,000 ⋅
    4 B = 115,015,974 B).
  - The 24→16 decode measurement: an LSB census on the master shows the
    lowest 8 bits are ALWAYS ZERO in the Aria's opening 10 s — yet
    Variatio 4 carries genuine 24-bit content (nonzero low bytes) — so
    the drop to 16 bits is lossy ON REAL CONTENT and both candidates are
    receipted, per the charter: the ffmpeg default
    (plain truncate) and `-dither_method triangular` — 24 WAVs,
    1,602,424,244 B, 12+12 hash-pinned and idempotent (24/24 OK). Rates
    stay at 96 kHz (no resampling: an SRC would make the decode-vs-
    original reconstruction unmeasurable).
  - **The quantization rule is measured, not assumed**: over 13,166,080
    aligned samples of Variatio 4, the s16 output equals
    `s24 >> 8` (arithmetic floor shift) with **0 mismatches** — the
    ffmpeg default conversion is EXACTLY a low-8-bit truncation (floor,
    no dither, no rounding); the dither variant is hash-distinct by
    construction. The truncate variant is therefore bit-reconstructable
    FROM THE 16-BIT WAV only in the forward sense; the archive's
    reversibility target stays the decoded WAV (G26's contract).
  - Storage standing (gate B inputs, measured here as a side effect):
    FLAC 24/96 originals 563 MB → 16-bit WAV derivatives 764 MB each —
    the RAW-decoded WAV is BIGGER than its FLAC master (the first
    economics row; the ACOUSTICS payload compression comparison is gate
    B's next measurement).
  - Beets ingest (an ISOLATED gate library so the G26 catalog is touched
    by nothing): `BEETSDIR=~/navidrome/g27` with its own
    `g27.blb` + `directory: ~/navidrome/g27-originals`, `copy: no`
    (in-place import), `beet import -A -q` → **12 items, one album** —
    artist "Kimiko Ishizaka", album 'J.S. Bach: "Open" Goldberg
    Variations, BWV 988 (Piano)', original track numbers PRESERVED
    (01/02/05/07/10/11/17/19/21/26/30/31 — the album's real numbering,
    not 1..12), durations + ~2.2 Mbps 24-bit rates receipted. The G26
    library DB and its config are sha-verified UNCHANGED
    (`beets.blb 8bcb37df…`, config `0dcba6d9…`).
  - The archive/derivative VARIANT choice (truncate vs dither) is
    deferred to gate B's measured encode economics by the charter; both
    trees stand receipted (`~/navidrome/g27-derivatives/wav16-trunc/`,
    `wav16-dither/`).
