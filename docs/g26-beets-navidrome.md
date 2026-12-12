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
- **G26-3 — the frozen modulation reference, receipted 2026-12-12**
  (`g26::tests::g26_row3_modulation_reference`, corpus-gated, + the
  always-on `g26_demod_synthetic_am_lines`):
  - Fresh release binary rebuilt before every CLI run (a stale
    `target/release/acoustics` printed pre-fix numbers once and was caught;
    `cargo test` does not relink the bin).
  - Frozen bytes re-verified: payload `937ec337…7cbf91`, sidecar
    `ad07716f…7737771`, fixture (beets library copy) `9661f81d…4095f15`.
  - Reference artifacts (705,600 frames @ 44,100 Hz each, full-window
    sha256): render `0938f458…4ebdd0`, mix `6390c74b…cbcb7`, plain decode
    `9661f81d…4095f15` — BYTE-IDENTICAL to the source library WAV.
  - Headroom policy: applied scale 0.249 (Q16 16311; Σ P_max 36,868,
    primary peak 22,936), clamped **0** — the mixer ADMITS the 0.75 FS
    descriptor scaled, it is not refused; the unscaled aux-only render's
    45,219 clamps are the declared A×(1+d) overshoot the policy exists to
    prevent.
  - Demod (full-window lock-in on the crate's own 48-bit/Q14 oscillator;
    40,000/34,141/45,859 mHz): rendered overlay carrier 24,342.0
    (declared amplitude 24,576 within 1%), |S−| 5,950.3, |S+| 5,944.1,
    depth (|S−|+|S+|)/|C| = **0.48864**, sideband phasors ±1.576 rad (the
    exact quarter-turn AM convention); MIX carrier 6,138.4, |S−| 1,539.1,
    |S+| 1,541.4 (music-inclusive depth 0.502); PLAIN baseline 17.7/1.4/3.4
    — the piano's own 34–46 Hz lines are ~1,000× below the delivered
    overlay lines.
  - Negative controls: (a) the archival decode's lines (above); (b) a
    model-0 render (same carrier, no modulation) whose sideband-bin leak
    64.9/56.0 = **0.26% of the carrier** bound the spur floor.
  - Mix identity, AT PHASOR LEVEL and bit-exact: phasor(mix) −
    phasor(plain) == phasor(scaled overlay) exactly (lock-in linearity +
    the N25 additivity asserted sample-wise); recorded ~1% superlinearity
    of the scaled line vs scale·|C_render| (the amp-scaling floors in the
    frozen eval).
  - **Engine finding (recorded, NOT acted on)**: the frozen renderer's
    `eval_q14` computes its interpolation fraction as exactly the integer
    table index (`frac = ((phase & MASK)·N) >> 48 == idx`, since phase is
    always 48-bit-masked), so the "linear interpolation" degenerates —
    line 34 of `scripts/neuro/aux_reference.py` mirrors it exactly, which
    is why the N24 parity gate is bit-exact. Every published receipt
    (0.13.0 goldens, S1, G24, the measurements above) is consistent with
    this form; the degeneracy leaves the ~1–2% spur floor the controls
    measure. The intended correction (an actual 14-bit between-index
    fraction) changes renderer BITS and therefore requires a new crate
    version + release gate — proposed for a future version, outside the
    G26 constraints (wire/grammar/published-0.13.0 unchanged).
- **G26-4/G26-5 — transport + delivery qualification, CLOSED 2026-12-12**
  (`g26::tests::g26_row5_stream_delivery`, fixture-gated; the received
  fixtures + receipt XML live in gitignored `testdata/g26/streams/`,
  sha-pinned below):
  - Stack: Navidrome **0.65.0 (b2debbb3)**, image `deluan/navidrome:latest`
    (fresh container on :4533; the 12-10 container had been removed, so the
    re-stand is a fresh volume/data dir). First-run admin was created by
    the server itself: username `admin` (the
    ND_DEVAUTOCREATEADMINUSERNAME env was not honored by 0.65) with the
    seeded password. Library = the ISOLATED derivative folder
    `~/navidrome/g26-derived` mounted READ-ONLY, containing ONLY the three
    playback derivatives (`g26_mix_piano.wav`, `g26_plain_piano.wav`,
    `g26_render_piano.wav`, sha-identical to the G26-3 receipts). The
    original Beets/NAS library was never mounted and is sha-verified
    unchanged pre/post (`9661f81d…`/`015a8b9e…` both files).
  - Scan receipts: count 3, folderCount 1. Item IDs
    (`search3_receipt.xml` sha `0027f392…06e717b`): mix
    `1WL1kecVzF06U7LNIAYJPP`, plain `629kbkLoRQ8QmHaRHmTn7N`, render
    `7DFxwdrskTHxcKgX2ceybA` — each 2,822,444 B, audio/x-wav, 16 s,
    1411 kbps, 2 ch @ 44,100 Hz, 16-bit.
  - Streams (verbatim request pattern
    `/rest/stream?id=…&u=admin&t=…&s=g26s2026&v=1.16.1&c=acoustics-g26&format=…`):
    **raw** audio/x-wav, 2,822,444 B — sha-identical to the library files
    on both derivatives; **opus** audio/ogg (mix 319,601 B / plain
    318,763 B) — codec opus, the server RESAMPLES to 48,000 Hz;
    **mp3** audio/mpeg (385,611 B both) — codec mp3 at 44,100 Hz native.
    Transcode pipeline observed via ffprobe inside the container (the
    image's ffmpeg; default transcode settings of this build).
  - Seek: HTTP byte-range works on ALL routes (206 + 100 B receipts with
    `Content-Range`); the raw range is BIT-EXACT (requested segment sha ==
    the byte-extract from the library file); opus/mp3 byte ranges are
    encoded-stream ranges — NOT time-indexed (recorded limitation).
  - Row-5 measurement (delivered depth = baseline-subtracted
    (|S−|+|S+|)/|C| at the received rate, per-codec unmodulated controls
    decoded the same way = the codec-artifact baseline; no bit-exact
    criterion on lossy paths):
    | route | rate | carrier (ratio vs ref) | delivered depth | class |
    |---|---|---|---|---|
    | raw | 44,100 | 6,138.4 (1.0000) | 0.50105 | PASS |
    | opus-48k | 48,000 | 6,117.5 (0.9966) | 0.50055 | PASS |
    | mp3 | 44,100 | 5,939.6 (0.9680) | 0.50103 | PASS |
    Criteria (declared with the instrument, before measurement): PASS
    |depth−0.5| ≤ 0.05; DEGRADED ≤ 0.12; LIMITED ≥ 0.2; FAILED otherwise.
    Codec delay recovered in the recorded mod phases: mp3 2.484/−2.514 rad
    → ~25 ms (the MP3 encoder delay); opus 1.663/−1.513 → ~2.5 ms
    (resampler alignment). Stereo routing survives every codec: L/R
    sideband ratios 1.001 / 1.002 / 1.000. Per-codec artifact baselines at
    the mod bins: 1.4–3.5 PCM units — the delivered overlay lines
    (1,489–1,541) ride ~400× above them.
  - **Closure**: the complete Beets → ACOUSTICS 0.13.0 (+ verified ACAUX)
    → Navidrome → playback-client path is DEMONSTRATED for real PCM on all
    three routes with binding integrity (row 2), a frozen modulation
    reference (row 3, depth 0.489 nominal, sidebands at the exact
    quarter-turn phases), and reproducible digital delivery (row 5, depth
    within 0.001 of nominal on every codec). Row 6 (neurological response)
    is OUTSIDE the gate by design. **G26 CLOSED**; commit chain:
    cd240b5 (charter) → 0ba9dab/82651ef (stack + row-1) → 1a728ed (row-2)
    → 4fe9175 (receipts workspace) → 6ff9eb1 (stereo timeline fix) →
    d038255 (row-3 reference) → this commit (rows 4-5 + closure).
  - Remaining limitations (recorded, none blocking the delivery verdict):
    (a) single transcode per codec at the default settings of this ND
    build — other bitrates unmeasured; (b) time-based seek into transcodes
    unsupported at the HTTP layer (byte ranges only; raw is bit-exact);
    (c) the frozen eval_q14 interpolation degeneracy (see G26-3) leaves
    the ~0.26% spur floor on every measured line — correction proposed for
    a future crate version; (d) the container is the host-local stand-in
    required by the work order's isolation rule; the production Navidrome
    deployment precondition (the gate charter's environment section)
    remains for a future library-scale run on the real stack.
- **2026-12-12 — G26 ACCEPTED by the owner, receipts frozen**: the closure
  commit and transport receipts verified in the public repository; no wire,
  grammar or crate changes (published 0.13.0 stands). The gate's receipts
  (commit chain above) are frozen as the interoperability record, with its
  limitations table as the next development boundary. Continuation opens as
  **G27 (operational music-library qualification)** — docs/g27-library-ops.md.
