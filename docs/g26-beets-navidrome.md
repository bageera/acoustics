# G26 — Beets / ACOUSTICS / Navidrome interoperability (engineering gate)

Starting checkpoint: G24 FROZEN at the G24-G closure (`a7af566`). G26 is a
NEW interoperability gate — it reopens nothing in the G24 record and adopts
no new carrier, selector or grammar.

## Objective

Demonstrate that **Beets-managed music survives the complete
Beets → ACOUSTICS 0.13.0 (+ verified ACAUX) → Navidrome → playback-client
path** with its original PCM intact and the authored theta-rate modulation
reproducibly delivered. Success = reproducible digital delivery from a real
library. Success does NOT mean any therapeutic, entrainment, focus or sleep
effect — the neurological question is OUTSIDE this gate (see bounds).

## Test matrix

| # | Test | Question | Acceptance | Instrument |
|---|------|----------|-----------|------------|
| 1 | Codec integrity | Does ACOUSTICS reconstruct Beets-managed music exactly? | Bit-identical PCM | CLI `encode`/`decode` + python struct byte-compare (release gate pattern) |
| 2 | ACAUX integrity | Does the sidecar stay associated with the correct payload? | Binding verification passes; wrong payload REJECTED | `acoustics aux verify`, sha256-of-payload binding |
| 3 | Modulation fidelity | Does rendering preserve the specified 5.859 Hz AM envelope? | Frequency/depth/phase within the S1-qualified tolerances | the G24-D instruments (ratiometric demod, I/Q lock-in) reused as-is |
| 4 | Musical integration | Does the overlay dominate or interfere with the music? | Measured, recorded — added energy + local line, no threshold invented here | G24-E/F estimators (Hann lines, mix energy) |
| 5 | Streaming delivery | Does the modulation survive Navidrome's ACTUAL streaming path? | Carrier + sidebands recovered post-retrieval from the real HTTP stream; depth ratio and added energy recorded | post-stream fetch → the same D/E demod; codec/transcode provenance recorded per the G24-E receipt style |
| 6 | Neurological response | Does listening change measured theta activity? | **OUTSIDE THE INTEGRATION TEST** — never measured, never claimed by G26 | a separately preregistered physiological program (per the frozen G24-G verdict) |

## First real-library experiment

One existing **qualified 60-byte ACAUX sidecar** (the grammar's canonical
theta configuration: 40 Hz carrier, 5.859 Hz theta AM, depth 0.5, 0.75 FS,
routing both) bound to **its exact matching payload**. The published CLI
exposes `aux inspect|verify|render|mix` only — descriptor authoring is NOT
a CLI feature, by design (the G24-G authoring rule). Binding a sidecar to a
fresh library payload uses the same in-crate API the golden-sidecar and G24
tests use; the sidecar bytes then move through the pipeline as opaque data
and every stage (Beets import, ACOUSTICS verify, Navidrome serve, client
fetch) re-verifies rather than re-authors.

## Environment (preconditions)

- **Beets**: library manager holding real 16-bit PCM WAV files with
  metadata. Not present on this host or the probed LAN (checked 2026-12-10).
- **Navidrome**: streaming server (default :4533) serving the same library.
  Not present on this host or the probed LAN. Docker daemon down
  (colima socket not running).
- The gauntlet itself reuses the G24 corpus as the development fixture;
  the REAL-library measurements additionally require the preconditions
  above. Missing infrastructure is recorded as a limitation, never
  simulated: mockups of the streaming stage would fake exactly the row
  this gate exists to measure.

## Boundaries (carried verbatim from the frozen record)

- Original PCM preserved at every stage; archival decode reconstructs the
  input exactly.
- Wire v8 and the ACAUX v1 grammar unchanged; published 0.13.0 unchanged.
- No neurological, clinical, cognitive, spiritual or sleep-efficacy claim
  anywhere in G26.
- No new carrier, selector, descriptor field or CLI authoring feature.
- Playback-device variability is a delivery measurement, not a fidelity
  guarantee: claims stay scoped to the tested path (the G24-E/G3 rule:
  tested transfer functions only).

## Status

- 2026-12-10: charter opened. Rows 1-4's instruments exist and are
  receipted (G24 + release gate); rows 5's instrument is the G24-E codec
  battery pointed at the real HTTP stream.
- 2026-12-10: **stack stood up on this host (Jon's decision: fastest
  loop)** — Navidrome `deluan/navidrome:latest` container :4533 (admin
  `jon`, per the seeded-password convention, first-user createAdmin),
  library `~/navidrome/g26-music` (two hash-locked G24 corpus WAVs, the
  real-library stand-in with real embedded tags), beets 2.15.0 (homebrew)
  managing the same directory (`beet import -A` receipts: 2 items, jazz
  tags accepted, piano ASIS-fallback recorded).
- Row-5 first receipts — what Navidrome actually serves
  (`/rest/stream`, client `acoustics-g26`): **format=raw returns the
  library WAV BYTE-IDENTICAL** (2,822,444 B == source sha-for-byte);
  `format=opus` returns an OggS transcode (318,759 B) and `format=mp3`
  an ID3/MP3 transcode (385,611 B) — real Navidrome ffmpeg transformations
  for the demodulators to quantify. No simulated path needed.
- **Row-1 enabler shipped (CLI engineering, no wire/grammar change)**:
  `src/main.rs` dispatches on channel count — stereo input encodes via
  the existing wire v8 selection path (`encode_v8_select`, Balanced),
  mono keeps the exact v7 path (`acoustics::encode`, byte-identical to
  the prior binary by hash), `decode`/`info` dispatch v8-first (mono and
  stereo frames) with the v7 fallback untouched (the version byte keeps
  the dispatch clean); `>2` channels rejected with a clear message.
  Receipts: clippy 0 warnings; suite 133/0 + 41 gated; mono payload
  hash identical before/after; **the beets-managed stereo WAV
  roundtrips the CLI bit-identically** (2,822,400 B PCM, 39.1% of PCM
  payload). CHANGELOG [Unreleased] carries the CLI note; no crate
  version bump (library API unchanged — the reader/encoder were already
  in the published surface).
- **Row-2 receipts — ACAUX integrity (binding), shipped 2026-12-12**:
  `g26::tests::g26_row2_acaux_binding` (corpus-gated, `--ignored`) re-authors
  the QUALIFIED one-stream sidecar against the real library payload through
  the in-crate API the golden-sidecar and G24 tests use, with the binding
  derived from the PAYLOAD FILE bytes (what `aux verify` hashes), then
  asserts the CLI's exact path (`aux::parse` + `verify_binding`): VERIFY
  PASS 705,600 frames @ 44,100 Hz (= 16.000 s — the stereo timeline counts
  per-channel frames; the same-day review caught the original channel-length
  SUM receipt of 1,411,200, corrected under "Correction" below); the
  jazz_brass payload (3,622,515 B, same grammar, same encoder) REJECTED with
  "aux binding: mismatched primary payload"; container-level
  `AuxSpec::parse(+expected binding)` passes only for the match. CLI
  instrument receipts on the same bytes (testdata/g26/, gitignored
  receipts workspace; fixtures = the hash-locked G24 corpus, sha-identical
  to the library copies):
  - `acoustics aux inspect library_piano.acaux`: ACAUX v1, 1 stream, 60 B;
    stream 1: theta-AM gamma, carrier 40 Hz, phase 0 turns, amp 0.75,
    routing 0x03; modulation 5.859 Hz, depth 0.500; start 0, duration 0.
  - `acoustics aux verify library_piano.acoust library_piano.acaux` →
    BINDING OK, exit 0.
  - `acoustics aux verify library_jazz.acoust library_piano.acaux` →
    error, exit 1.
  - Cross-checks (two independent hash paths agreed): payload 1,102,429 B
    (39.06% of the 2,822,400 B PCM — row-1-consistent), sha256
    `937ec337f98a5783832400fe944b340f4119dc13db9ea316d3e252e0037cbf91`;
    sidecar 60 B, sha256
    `ad07716febf3eb02f471bce2788458d04e1c2d151bad3098dbf280e3b3773771`;
    python `sha256(payload)[..8]` == sidecar bytes 6..14. (No wire/grammar
    change here; the CHANGELOG note under [Unreleased] belongs to the
    timeline correction below.)
- **Correction — the stereo timeline, shipped 2026-12-12 (row-2 review
  finding)**: `AuxHandle::verify_binding` had derived the stereo primary's
  timeline from SUMMED channel lengths (2N for an N-frame stereo payload)
  while the spec's schedule bounds (`0..=primary_sample_count`, spec §3)
  and the renderer's index `i` count per-channel FRAMES. The consequences
  were real: `aux render` sizes its window from `sample_count`, so a
  16 s stereo source could yield a 32 s auxiliary WAV, and a schedule
  could validate past the primary's true end. Fix: the v8 path now uses
  the decoded first channel's length after an all-channels-equal check
  (rejecting empty/unequal channel sets with explicit messages); the v7
  mono path and all sidecar/payload bytes are unchanged. Re-qualified by
  the always-on `g26_stereo_timeline_counts_frames` (frames-not-2N; the
  mix/render output bounded at the primary end; a schedule through the
  last frame valid; a schedule starting AT the frame count valid under the
  spec's inclusive bound but rendering nothing; one starting BEYOND the
  frame count rejected; the wrong payload still rejected; v7 mono timeline
  unchanged) plus the re-run row-2 receipts above. Re-run CLI receipts
  (rebuilt binary, python-struct WAV checks): `aux verify` → 705600
  samples @ 44100 Hz,
  exit 0; `aux render` → 705,600 frames = 16.000 s (2,822,444 B stereo
  WAV PASS — pre-fix the same command emitted a 32 s 5,644,844 B WAV,
  receipt live); `aux mix` → 16.000 s PASS with the applied headroom
  scale RECORDED: Σ P_max 36,868, primary peak 22,936, applied scale
  0.249 (Q16 16311), clamped 0 — the 0.75 FS descriptor is ADMITTED
  scaled, not refused. No wire or grammar change; published-
  registry carry-over is deferred to the next packaging decision.
- Next: rows 3-5 (row 3-4 instruments exist and are receipted per G24; the
  overlay mix goes through Navidrome's raw/opus/mp3 streaming paths → the
  G24-E/G24-D demodulators, with provenance recorded per the G24-E
  receipt style).
