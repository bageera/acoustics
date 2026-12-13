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
- **Gate B — STORAGE ECONOMICS, receipted 2026-12-12** (batch driver:
  resumable, 4-way parallel, `gateb_receipts.jsonl` + `gateb_mix_receipts.jsonl`
  as the receipt workspace; every row carries sizes, an EXACT
  reversibility flag and the wall-clock; the gated sidecar-authoring test
  is `g27::tests::g27_batch_sidecars`):
  - 24 payloads (12 tracks × both decode variants), encoded
    Balanced@96 kHz through the shipped 0.13.0 CLI, **24/24 decode
    byte-EXACT against the source 16-bit WAV**.
  - Album totals (12 tracks, 6,448,321 frames total): FLAC 24/96
    originals **581,015,123 B**; 16/96 WAV derivatives **801,208,844 B**
    (per variant); truncated-encode payloads **199,041,963 B** =
    **24.84% of the WAV** and **34.3% of the 24-bit FLAC master**;
    dither-encode payloads 204,632,023 B (25.54% of WAV) — the dither
    premium is **+5,590,060 B (+2.8%)**: triangular dither noise is
    real entropy the codec must carry.
  - **The archive variant is decided by measurement: truncate**
    (the exact `s24>>8` rule of gate A; strictly smaller payloads; the
    dither tree stays receipted for comparison). Mixed-derivative sizes
    are WAV-framed either way (801,208,844 B = the WAV size; the
    overlay does not change the frame count — a FLAC-wrapped
    mixed-derivative library would be ~35% of that, the derivative
    format question belongs to gate D receipts).
  - Batch wall-clock honesty: 96 kHz Balanced encodes ran 232.9–1,552.3 s
    per track (4-way parallel ≈ 47 min album wall) — the operational
    cost row for gate G.
  - Per-track headroom policy receipts on the mixed derivatives: the
    qualified 0.75-FS overlay is ADMITTED on **12/12 tracks, both
    variants — 0 refusals, 0 clamped samples**, applied scales 0.025
    (Variatio 1, peaks 31,182 — the near-omission edge) … 0.673
    (Aria da Capo). Album scale therefore exercises the policy's
    scale-down branch everywhere and the omit branch nowhere.
  - Gate B conclusion (the owner's economics question): the ACOUSTICS
    payload (199 MB) is ~34% of the 24-bit FLAC originals, but the
    **derivative trees are the dominant consumers**: an album costs
    originals + payload + sidecars (≈ 690 MB, 24 × 60 B) + mixed
    derivatives (801 MB as WAV) — the storage win only materializes if
    mixed derivatives ship in a compressed container (gate D) or the
    archive serves in place of duplicated originals (the pipeline's
    premise: NAS-protected originals are NOT duplicated; they are the
    one source of truth), which the economics row now carries as
    measured numbers instead of promises.
  - **The conventional-lossless baseline (the owner's qualification,
    measured): an equivalent 16-bit FLAC of the SAME decoded PCM —
    177,239,409 B = 22.12% of the WAV — BEATS the ACOUSTICS payload
    (112.3% of the baseline; per-track 21.08–24.72% vs 22.94–27.91%).**
    The closure therefore states exactly this: ACOUSTICS is a compact,
    self-verifiable representation OF the derived 16-bit PCM, but on
    this piano album it is NOT more economical than conventional
    lossless compression. Its gate-B justification is the binding +
    modulation grammar + byte-exact self-verification, not bytes.
  - Qualification (1): the shipped variant is the plain low-8-bit-drop
    decode — an exact `s24>>8` rewrite of the 24-bit value, but NOT a
    lossless substitute for the original 24-bit masters: the dropped
    bits are real signal on some tracks (Variatio 4 receipted) and the
    rule's floor shift can add signal-dependent quantization error;
    dither would trade that bias for +2.8% payload entropy.
  - Qualification (2): net storage savings depend on derivative
    retention policy — 801 MB of WAV derivatives vs on-demand
    regeneration from the archive (≈1 s/track measured above) and vs
    FLAC-wrapped derivatives (gate D) are the open rows.
- **Gate C — METADATA PRESERVATION, receipted 2026-12-12** (Beets remains
  the metadata authority; ACOUSTICS/ACAUX gained NO metadata grammar —
  the derivatives carry STANDARD ID3-in-WAV text frames and a provenance
  frame; the gate library is the isolated `~/navidrome/g27` BEETSDIR):
  - **Authoritative metadata source**: the masters' own FLAC Vorbis
    comments (TITLE/ARTIST/ALBUM/ALBUMARTIST/TRACKNUMBER/DATE/ISRC),
    parsed and receipted (`/tmp/g27c_vorbis.json` in the session
    workspace; per-track values carried in the tag builds). The masters
    themselves are the gate-A beets catalog (items 1–12) — the
    original-playback record IS the masters' catalog, so the
    library/original WAV tree was NOT imported again (beets correctly
    dedupes identical album identities; the tagged WAV copies stand on
    disk as the derivative artifacts awaiting gate D's format choice).
  - **Derived playback library**: the 12 overlay-mixed WAVs re-wrapped
    with the masters' exact text + the `[G27 overlay-mixed]` album
    suffix + `G27_PROVENANCE` frames (payload sha256 chain + the 60 B
    sidecar + the source master sha), added through beets' own library
    API (`beets 2.15` at DB `g27.blb`): **24 items, 2 albums** — 12
    masters + 12 overlay-mixed; **track numbers preserved exactly**
    (01/02/05/07/10/11/17/19/21/26/30/31), **titles NFC-identical to
    the catalogued masters 12/12** (the da-Capo accent is the masters'
    own combining-mark form; the derived tree normalizes NFC and the
    receipt compares NFC-equal), durations receipted (4:59 … 1:08).
  - **Original vs modulated distinguishable**: distinct album identities
    (the `[G27 overlay-mixed]` suffix), SAME track numbers/titles —
    plus per-item provenance frames naming the exact payload+sidecar
    (item IDs 13–24 over the pinned master item IDs 1–12).
  - **Album artwork**: the item's `cover.jpg` (287,069 B,
    sha256 f3934fbc5ce7d2a3…, fetched and pinned from
    `OpenGoldbergVariations/cover.jpg`) is placed in both album
    folders (`g27-library/{original,mixed}/cover.jpg`) and verified
    unchanged. Limitation recorded: gate-library beets runs WITHOUT
    fetchart/embedart, so artwork association is folder-level; the
    production beets config policy belongs to gate G.
  - **Importer edge receipted**: beets' import-pipeline duplicate check
    breaks on an album title containing double quotes (`"Open"` — the
    interpolated query shatters), so the mixed items were added through
    beets' own `beets.library` API; one UTF-16 text-frame glitch was
    found (mojibake'd `Aria da Capo`) and fixed by NFC-normalizing the
    text into a latin-1-encodable frame (re-add receipts: item 24).
    The final catalog is the verification target:
    `beet ls 'album::overlay'` lists 12 items,
    `beet ls -a` the two album identities.
  - **Masters unchanged**: 12/12 FLAC sha256s byte-identical to the
    gate-A fetch pins; cover.jpg unchanged; the G26 library DB
    (`beets.blb 8bcb37df…`) still UNCHANGED after gate C.
- **Gates D1–D3 — PLAYBACK DERIVATIVES (FLAC), receipted 2026-12-12**
  (batch driver: `g27d_build.py` receipt workspace; 24 FLACs in
  `~/navidrome/g27-library/{plain,mixed}` + the pinned cover in both):
  - 12 plain-FLAC (from the shipped truncate-PCM) **177,243,853 B**
    and 12 mixed-FLAC (from the qualified mixes) **187,121,295 B** —
    the mixed premium over plain is **+9,877,442 B (+5.6%)**, the real
    cost-of-modulation at FLAC framing. Every encode: no resample, no
    renormalize, no requant (the input was the already-quantized 16-bit
    PCM; FLAC is lossless).
  - **24/24 byte-EXACT**: decoding each derivative reproduces its WAV
    reference PCM byte-for-byte (sample rate 96,000 / 16-bit / 2 ch
    receipted via ffprobe; sample counts carried by the PCM lengths).
    No clipping or amplitude changes are possible at byte-exactness —
    the modulation-depth/carrier receipts of the qualified mixes carry
    over BY identity (mixed WAV = D2-qualified reference, derivative
    PCM == it).
  - **Determinism**: the aria encode run twice produced byte-identical
    output (the configuration permits it).
  - **Metadata**: FLAC-native Vorbis comments carry TITLE/ARTIST/
    ALBUM/ALBUMARTIST/TRACKNUMBER/DATE/ISRC + `G27PROVENANCE`
    (payload sha256 + 60 B sidecar + source master sha) — read back
    from the written files, 12/12 both trees; Unicode titles via NFC
    ('è' precomposed; UTF-8-native in Vorbis, no ID3 survival assumed);
    albums stay distinguishable by the `[G27 overlay-mixed]` suffix.
    Tag cost vs the untagged baseline: **+4,444 B over 12 tracks.**
- **Gate D4 — Navidrome end-to-end, receipted 2026-12-12** (fresh
  container `navidrome-g27`, ND 0.65.0, library mounted READ-ONLY on
  :4534, isolated from the G26 instance; admin = a unique random
  0600-stored credential, never printed or committed):
  - Scan: **24 tracks across 2 folders**; getAlbumList2 = **2 albums**
    (masters-tagged plain + the `[G27 overlay-mixed]` identity),
    12 tracks each, **positions 01/02/05/…/31 exact**, **12/12 titles
    NFC-identical to the masters' authoritative metadata on BOTH
    albums**, suffix receipted flac.
  - Routes: **raw FLAC streams are byte-IDENTICAL to the library files**
    (var-09 both trees: sha 0ee2b856… / 10558764 B; Content-Type
    audio/flac) — byte-exact passthrough proves delivery; the Opus
    transcoded route receipted (audio/ogg, opus codec, 48 kHz, 2ch);
    **independently playable** on each album (distinct item ids).
  - **Cover artwork presentation**: getCoverArt returns 287,069 B,
    **byte-identical to the pinned hash-locked cover.jpg**
    (sha f3934fbc…) — ND serves the folder art unmodified.
  - **Modulation survives playback**: raw = byte identity (strongest
    form); the Opus route sampled receipt = the qualified 5.859 Hz
    envelope line on the decoded mixed var-09 measures **2,213× its
    plain-route control** (Goertzel line over the squared signal,
    identical-route alignment) — SURVIVES.
  - **Credential finding (ND 0.65)**: Subsonic updateUser = HTTP 501;
    native `PUT /api/user` = HTTP 400 even with ND's own object; ND
    encrypts passwords at rest — a manually seeded bcrypt row makes
    ND's decryptor PANIC ("decryption panicked"), so DB seeding is
    impossible without ND's crypto key. Disposition: unique random
    per-creation credential (0600, never committed); the
    production-seeding path = a gate G item.
  - **Masters unchanged**: 12/12 + g26 `beets.blb` sha-verified after D4.
- **Gate D5 — STORAGE ACCOUNTING, receipted 2026-12-12** (retained
  artifacts only; the WAV intermediates — ~1.6 GB of reference/receipt
  trees — are temporary caches, NOT counted):
  | Design | Bytes | MiB |
  |---|---|---|
  | 1. Masters alone | 581,015,123 | 554.1 |
  | 2. Masters + ACOUSTICS archive + sidecars | 780,057,806 | 743.9 |
  | 3. Masters + plain & mixed FLAC derivatives | 945,954,409 | 902.1 |
  | 4. Masters + archive + both FLAC variants | 1,144,997,092 | 1,092.0 |
  | 5. Cache-on-demand (design 2 == 5, no retained derivatives) | 780,057,806 | 743.9 |
  - Derivative-generation cost receipts: ACOUSTICS encode 233–1,552 s/
    track (one-time, per archive version); per-request regeneration =
    decode+mix **0.6–5.7 s/track** + FLAC-encode **0.8–6.0 s/track**
    (both measured batches) — matching the owner's design note:
    encoding during a playback request is OFF the table; on-demand is
    the fast decode/render path.
  - Retaining the two FLAC variant trees costs **364,939,286 B** over
    on-demand (design 5) — the honest cache-vs-retain row: keep both
    variant folders (instant playback, ~348 MiB) or generate on demand
    (~12 s/track) and free them.
- **Gate E — CLIENT EXPERIENCE, receipted 2026-12-12** (the Navidrome web
  player in a real browser session against the isolated :4534 instance;
  receipts read from the player's own media element / queue / document
  title, never from HTTP alone; audio muted during automated receipts):
  - Full-album playback: the trusted Play action loads the 12-track
    queue (badge 12) and plays; the media element advances in real
    time (5.883 → 7.599 over a 4 s wall window, `paused=false`),
    readyState 4. The player's default `getTranscodeStream` route
    served the **byte-exact mixed-aria FLAC (26,203,640 B — identical
    to the D2-qualified derivative**, ffprobe: flac/96000/2ch) — the
    "transcode" endpoint smart-serves the raw file here.
  - Seeking: `currentTime=120` honored (120.85 s, still playing); a
    second seek to 297.0 s executed.
  - **Track boundaries: at 297 s of the 299.5 s Aria the player
    auto-advanced to track 2** (document title became "Variatio 1 a 1
    Clav. …", element restarted at 0.8→2.38 s, still playing).
  - **Original/mixed selection with independence**: playing the plain
    album served the **plain-aria FLAC (24,546,401 B — the plain
    tree's byte-exact file**, document title "Aria …"); both trees
    are independently selectable, and the served-file fingerprints
    (24.55 vs 26.20 MB) prove the player consumed the distinct
    derivatives, not a substitution. The album pages themselves show
    the sizes (178.45 vs 169.03 MB) and the cover art rendered
    (screenshot receipted).
  - Track ordering receipted in the client (table order
    01/02/05/07/10/11/17/19/21/26/30/31 + the è title in the queue).
  - Limitation: the web player exposes NO client-side transcription
    setting in-app; the Opus/transcode routes remain API-level
    receipts (D4). Autoplay receipts required trusted (CDP) input
    events — synthetic JS clicks are NotAllowedError'd by Chromium.
- **Gate F — DERIVATIVE CACHE PROTOTYPE, receipted 2026-12-12**
  (`scripts/g27_cache.sh` = the whole tool; ONLY existing ACOUSTICS
  commands; key = sha256(payload)⊕sha256(sidecar)⊕renderer-0.13.0⊕
  outputcfg; atomic publish via `mv`; `ponytail:` prototype outputs
  are untagged — production wraps D1's tag pass unchanged):
  - Cold generation vs warm hit: var-01 **3.1 s → 0.07 s**; the key
    binds payload+sidecar+renderer+config, so a warm hit can only be
    the requested (payload, modulation, toolchain, format) tuple.
  - Duplicate concurrent requests of one key: both return, **one
    published copy** (atomic mv makes writers idempotent; no locks).
  - Incorrect binding (var-01 payload + var-04 sidecar): **REFUSED,
    rc 3** — the CLI's own `aux verify` is the guard; zero artifacts
    published. Cross-substitution verify of a published wrong file:
    REFUSED rc 6.
  - Interrupted write (SIGKILL mid-generate): **no published partial**
    (0 files), tmp sweep cleans leftovers; the re-run regenerates
    (restart recovery).
  - Insufficient storage (32 MB volume vs a 32.5 MB requirement):
    **REFUSED rc 4 BEFORE any write**, no derivative artifacts.
  - Never-substitutes: the published name starts WITH the cache key;
    `verify` re-checks the payload/sidecar binding.
  - Bounded concurrency: the full 12-track sweep at `xargs -P 4`
    publishes 12/12 keys; warm re-run of the whole album 0 s wall
    (all hits).
  - **Production-hardening follow-up (post-52a89d3 review): the two
    cautions were receipted and closed in the same prototype** —
    per-job pid-unique staging directories now live INSIDE the cache
    filesystem (the final `mv` is always same-fs, so publish-atomicity
    holds; no `/tmp` exposure); every publish writes a `.sha256`
    sidecar and **warm hits re-verify it** (tampered artifact → purge +
    regenerate: COLD receipt, 0.125 s verified-warm vs 3.07 s cold;
    missing sidecar → regenerate too). Concurrency receipt under the
    new staging: 8 simultaneous writers (6× one key + 2 others) →
    exactly one published copy each, staging swept clean, checksums
    roundtrip. Insufficient-storage receipts on a 32 MB volume: var-04
    and var-25 both REFUSED rc 4 with zero artifacts. Verdict stands:
    the prototype is measured as a PROTOTYPE; a general production
    service still needs the operational wrap (daemon, retention policy,
    monitoring), not this script's contract.
- **Gate F — THREE DEPLOYMENT MODELS (measured)** (retained bytes):
  | Model | Bytes | MiB |
  |---|---|---|
  | A: masters + pre-rendered mixed FLAC (always both trees) | 768,423,487 | 732.9 |
  | A′: masters + plain+mixed (D5 row 3) | 945,954,409 | 902.1 |
  | B: masters + archive + populated cache (12 untagged mixed) | 973,298,894 | 928.1 |
  | C: masters + archive, cache-on-demand (cache emptied) | 780,057,806 | 743.9 |
  - Regeneration receipts: every cache-miss = decode+mix 0.6–5.7 s +
    flac 0.8–6.0 s (measured batches) — seconds-scale per request;
    the 233–1,552 s ACOUSTICS encoding is never on the request path
    (it is paid once per archive version).
  - On-demand Navidrome integration stays UNQUALIFIED until a live
    loop demonstrates discovery+playback through a cache server
    (gate F limitation; the shipped model A/B instances here have the
    derivatives pre-rendered and statically mounted).
- **Gate G — HOMELAB DEPLOYMENT, receipted 2026-12-12** (after E/F
  acceptance; deployed on Gamma 192.168.15.230, the homelab's Docker
  Compose host — NOT the K3s cluster, matching the existing
  compose-service pattern; wire v8 / grammar / 0.13.0 untouched):
  - Artifacts: `/home/bageera/navidrome-g27/docker-compose.yml` (ND
    0.65.0, `4534:4533`, restart: unless-stopped) with
    `/music:ro` — **source and derived libraries isolated and
    read-only** (library `a-w` + `:ro` mount; writability test on every
    library file FAILS as intended). Transferred 563,981,969 B in
    5.06 s @ 111 MB/s: library **364,939,286 B** (24 tagged FLACs +
    2 covers), archive **199,042,683 B** (12 payloads + 12 sidecars).
    The NAS originals never enter the deployment.
  - **Admin provisioning via ND's own first-run signup UI** (supported
    op): CREATE ADMIN form → admin created, logged in, library served;
    no dev-autocreate env, no DB seeding (the 0.65 encrypted-at-rest
    finding makes DB seeding impossible — operator limitation).
    Per-deployment random secret, `0600` on the server, never printed
    or committed.
  - Operational: boot scan imported **24 tracks, 2 folders** in
    ~1.9 s; server-ready **3.23 s cold / 57.2 ms warm-restart**;
    post-restart ping HTTP 200. Idle **0.17% CPU / 49.8 MiB**
    (before admin) → **0.02% / 15.8 MiB** (after restart). Under a
    raw-FLAC serve (var-01, plain tree): **1.85% CPU / 16.18 MiB**
    mid-serve, 0.12% at the tail — memory flat across idle/serve;
    `docker stats` sampled mid-transfer (the overlap was verified by
    the in-flight size; passthrough is fast, so the honest reading is
    a sub-2% burst).
  - **End-to-end fingerprint**: the deployed instance served
    `Variatio 1 a 1 Clav.` (plain tree, id `4w1KMGwj6iGkcgrUax29f8`)
    — **10,961,869 B, sha256 `9ef3a40f6aad6aad…` = BYTE-IDENTICAL to
    the D2-qualified local derivative** — the deployment serves the
    exact qualified files, not regenerations.
  - Backups: the library and archive are read-only from the container
    and re-derivable from the gate originals + ACOUSTICS receipts (the
    deployment's own mutable state = 868,696 B of ND config DB);
    rollback = stop + compose revert; credentials = per-deployment
    random secrets, 0600, never in the repo.
- **G27 CLOSURE (E/F/G) — 2026-12-12: E PASS, F PASS, G PASS**, with
  four retained limitations, none touching the codec:
  1. The ND web player exposes no client-side transcode-format setting
     in-app — the web client smart-serves raw FLAC (the Opus/mp3 routes
     remain D4's API-level receipts).
  2. On-demand Navidrome integration (live cache-serve through ND) is
     UNQUALIFIED until a live loop demonstrates discovery + playback
     through a regeneration server; both shipped instances mount
     pre-rendered derivatives.
  3. ND 0.65 credentials: API rotation unavailable (501/400) and DB
     seeding impossible (encrypted at rest) — per-instance random
     secrets are the operational answer; the production provisioning
     path remains a gate G+ item (now partially closed by the
     first-run signup receipt above).
  4. F's prototype outputs are untagged (production wraps D1's
     tag-transfer pass unchanged — the `ponytail:` note in the script).
  The codec is untouched end to end: wire v8, ACAUX grammar, crate
  0.13.0, masters, and the G26/G27 catalogs all sha-verified unchanged
  through gates A–G.
