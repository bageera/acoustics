# G24 — the applied theta/gamma/slow-wave research program

**Disposition (2026-12-08):** the v8.1 release is CLOSED — ACAUX published as
manifold-acoustics 0.13.0 (tag `v0.13.0`, commit `3ade8bb`); the qualified
ACAUX representation is FROZEN. Development splits into two independent
tracks:

| track | objective | release impact |
|---|---|---|
| Maintenance | decoder-side resource budgets | future patch/minor release |
| Applied acoustics | measure musical modulation and playback delivery | research-only initially |

**The next phase is not another wire format or oscillator implementation.**
G24 is a controlled comparison of the already-available modulation modes,
measured through the EXISTING ACAUX renderer: no primary-codec change, no
crate-version commitment, no new modulation families in the grammar.

## The central research question

**Can ACOUSTICS select modulation parameters that remain acoustically
measurable while interfering as little as possible with the original
music?**

Scope statement (binding): the 0.75–1 Hz slow-wave work establishes the
DIGITAL REPRODUCTION of 0.75–1 Hz modulation (the S1 battery is the
evidence: period error ≤ 1 sample, depth ≤ 7e-5, phase ≤ 124 samples
carrier-gated demodulated from rendered PCM). It does NOT establish any
effect on sleep physiology. Neurological effectiveness is not claimed and
not measured in this program; every result is signal-processing
measurement on recordings.

## The gates

| gate | experiment | evidence required |
|---|---|---|
| G24-A | real musical recordings across genres | reproducible corpus + provenance; baseline modulation verification |
| G24-B | fixed vs phase-aware 40 Hz gamma | depth, phase and spectral measurements |
| G24-C | independent vs theta-coupled gamma | modulation fingerprints and interference |
| G24-D | 0.75/0.8/1 Hz slow-wave modulation | fidelity, acoustic delivery, disturbance |
| G24-E | playback robustness | measured output across transcodes, EQ and devices |
| G24-F | adaptive musical integration | held-out improvements against fixed modulation |
| G24-G | scientific closure | positive AND negative results; no unsupported efficacy claims |

Gates run sequentially; each ships its own honest record (wins and
refusals) before the next starts. G24-B/C/F compare parameters the frozen
grammar already expresses as static descriptors (the "phase-aware" arm is
a music-analysis-selected static carrier phase, not a new streaming
mechanism); anything needing stream-adaptive phase is G24-F territory and
stays OUT of the grammar until its measurement says otherwise.

## G24-A — the corpus (done) and provenance

Recipe: `scripts/g24_fetch.sh` (hash-locked, CC0/PD; large files stay
gitignored under `testdata/g24/`). Provenance per class:

| class | source | license | sha-256 (locked) |
|---|---|---|---|
| classical_piano | Wikimedia `Special:FilePath/Emotional_piano.wav` (the g12 acquisition, re-fetched under the g24 tree) | CC0 | `9661f81d37c59f230b324b830ab68c0482336af3ec117c92e73108ffb4095f15` |
| jazz | OpenGameArt `Jazz.wav` (Pro Sensory) | CC0 (attribution appreciated) | `4214c563b8d53ff7da230f96253276bc8efe82dba8c6c93d8740d4b471aa3e48` |
| electro_funk | OpenGameArt `Of Far Different Nature - Funky House (CC0).wav` | CC0 | `63e07cb24cbed4681eb760067f7109c190eb0b16ec14ca8e5aeb2727ebb28034` |
| electronic_loop | OpenGameArt `160bpm_electronic_loop.wav` (RUOK), 16-bit stereo **96 kHz** | CC0 | `c660a0ac9cdf06e5abe2ce83021319c589b6b43b265d87b97e679fb9d8bb8943` |

**G24-A format finding (recorded):** most OpenGameArt/Commons music "WAV"
masters are IEEE-float (format 3) — `synth_3.wav`, `void_estate.wav`, and
the 64 MB Boston Pops 1954 recording all probed float. The engine is
16-bit PCM only and acquired originals are NEVER converted (the g12
preservation rule). 16-bit-PCM masters are the scarce corpus resource:
each find is hash-locked into the recipe; a vocal class and more genres
are still missing and get added by recipe extension.

## G24-A — the baseline measurement (the qualified theta-AM gamma on each class)

Instrument: `src/g24.rs::g24a_corpus_baseline` (corpus-gated,
`cargo test --release --locked g24a_corpus_baseline -- --ignored
--nocapture`). The N23 canonical one-stream descriptor (40 Hz carrier,
5.859 Hz theta AM, depth 0.5, amplitude 0.75 FS, both channels, full
duration) is bound to each class file and applied through the N25 mixer.
Receipts (2026-12-08, release build):

| class | rate / n | primary peak | policy | mixed peak | clamp | overlay RMS vs music |
|---|---|---|---|---|---|---|
| classical_piano | 44.1k / 705,600 | 22,936 | scale 16311/65536 (×0.249) | 30,438 | 0 | ≈ 0.0 dB applied (12.1 dB declared) |
| jazz | 44.1k / 4,725,020 | 32,767 | OMIT (scale 0) | 32,767 | 0 | — refused |
| electro_funk | 44.1k / 3,030,391 | 32,763 | OMIT (scale 0) | 32,763 | 0 | — refused |
| electronic_loop | 96k / 5,760,000 | 32,768 | OMIT (scale 0) | 32,768 | 0 | — refused |

The finding G24-B/C must carry forward: the qualified descriptor's
declared peak A×(1+d) = 1.125 × full scale, so the N25 headroom policy
REFUSES the overlay on any master whose own peaks reach full scale —
**3 of the 4 corpus classes** here (and the policy is rate-independent:
the refusal held at 96 kHz too, confirming the N22 block-size
independence). Only the piano class carries headroom, where the applied
scale lands the overlay at ≈ 0 dB relative RMS — the interference
baseline the next gates must beat, by measuring what a quieter or
slower-modulated overlay costs against musical interference. No
sleep-physiology claim attaches to any of this.

## Handoff

G24-B starts from these rows: fixed vs phase-aware gamma on the classes
the policy admits (or at reduced declared amplitude), with depth/phase and
spectral receipts. Long-duration streaming (the earlier G24-H sketch)
folds into G24-E's playback matrix.
