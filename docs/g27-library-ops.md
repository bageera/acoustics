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
  The 24→16-bit decode step (the CLI's input contract is 16-bit PCM WAV)
  is a gate-A deliverable with its receipts: the decode command, the
  dither/truncate choice and both measurements recorded, never hidden.
