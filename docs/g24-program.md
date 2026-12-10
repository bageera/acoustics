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
| jazz_brass | OpenGameArt `jazznbrass loop.wav` (Emma_MA, 90s-console-style), 16-bit stereo 44.1k — added for G24-B | CC0 | `015a8b9e20f6a07a63e017faf8dc71d91e1d96eccb30c8688f0baf71973ebf08` |
| cinematic_calm | OpenGameArt `cinematic-calm.wav` (Wolfgang_, "At Home - Orchestral"), 16-bit stereo 44.1k — added for G24-B | CC0 | `2977b4e410edc2d21269406b0d464f3602c4678fbd81d81d6b8b36e30963360f` |

**G24-A format finding (recorded):** most OpenGameArt/Commons music "WAV"
masters are IEEE-float (format 3) — `synth_3.wav`, `void_estate.wav`, and
the 64 MB Boston Pops 1954 recording all probed float — or 24-bit
(`ruins_of_an_ancient_culture_.wav`, `singularity_calm.wav`). The engine is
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

## G24-B — fixed vs phase-aware 40 Hz gamma (closed 2026-12-09)

Instrument: `src/g24.rs::g24b_fixed_vs_phase_aware`. Both arms are static
descriptors in the FROZEN grammar — identical carrier, theta rate, depth;
the amplitude is each class's **admitted working point** (the largest
amplitude whose stream peak `floor(1.5·A) + 4` fits the ceiling minus the
class's own dual-channel peak), so the headroom policy applies at scale
65536 and A's full-scale refusals are not the confound. The aware arm
selects `carrier_phase_q16 = φ* = arg(M40) + π` — anti-coherent to the
music's own 40 Hz line, the coherent-sum minimum. Measurements come from
EXACT line subtraction (`z(mixed) − z(music)`: additive signals have
additive lines, so masking cannot bias the overlay's recovered lines).

Receipts (line magnitudes are DFT units; d = recovered depth; ΔdB = the
mixed 40 Hz line, aware vs fixed):

| class | amp (of FS) | music40 vs ov40 | mixed40 fixed / aware | ΔdB | d fixed / aware | φ* |
|---|---|---|---|---|---|---|
| classical_piano | 19% | 6.26e6 / 2.159e9 (0.29%) | 2.165e9 / 2.159e9 | −0.02 | 0.5031 / 0.5031 | 1.379 rad |
| cinematic_calm | 42% | 4.62e4 / 2.231e10 (0.0002%) | 2.231e10 / 2.231e10 | +0.00 | 0.5013 / 0.5013 | 4.113 rad |
| jazz_brass | 13% | 1.74e6 / 2.543e9 (0.07%) | 2.541e9 / 2.543e9 | +0.01 | 0.5017 / 0.5015 | 4.787 rad |
| jazz | — | REFUSED at any amplitude (budget −655) | — | — | — | — |
| electro_funk | — | REFUSED at any amplitude (budget −651) | — | — | — | — |
| electronic_loop | — | REFUSED at any amplitude (budget −656) | — | — | — | — |

Findings (all three evidence classes):

1. **The honest negative, and it is decisive:** the music's own 40 Hz
   lines are 0.0002–0.29% of the overlay's carrier line on this corpus, so
   best-case carrier-phase cancellation is bounded by those fractions —
   the measured interference deltas are −0.02…+0.01 dB. Static carrier
   phase is measurement-equivalent to fixed phase for interference: there
   is nothing at exactly 40 Hz for the phase to hide from.
2. **Depth recovery is exact and phase-independent**: 0.5013–0.5031 across
   arms and working points (the drift from declared 0.5 grows at small
   amplitudes — the Q14-LUT quantization scales with the amplitude floor;
   0.6% at 19% FS vs S1's 7e-5 at 50% FS). The representation's fidelity
   does not depend on the phase choice.
3. **The selected phase IS recoverable from the delivered mix**: the
   differential carrier phase equals φ* within tolerance on every measured
   class — a static phase written into the descriptor is delivered exactly.
4. **New recorded renderer property**: the frozen renderer's realized
   waveform wobbles ~7e-4…9e-4 relative per initial phase (u48 accumulator
   + Q14-LUT truncation patterns are phase-dependent). Sideband magnitudes
   therefore move at that floor when the phase changes — barred at 1%.
5. **The carrier line is the WRONG lever**: the AM sidebands (±5.859 Hz at
   0.25×carrier each — half the overlay's delivered line energy, and the
   part that carries the modulation) are untouched by any carrier-phase
   choice by construction. The interference levers are
   amplitude/depth/carrier-frequency (static) and envelope structure
   (G24-C coupling, G24-F adaptive).

**Verdict: CLOSED — no phase selector is worth a knob in the CLI on this
evidence.** G24-C (independent vs theta-coupled gamma) starts from finding
5: coupling changes the envelope structure, which is where measurable
interference difference can actually exist.

## G24-C — coupled vs independent (closed 2026-12-09, verdict: NO PROMOTION)

Instrument: `src/g24.rs::g24c_coupled_gauntlet`. Four arms on every
admitted class (S = the qualified single, 60 B; A = the additive
gamma+theta dual, 98 B; C = the qualified COUPLED dual — golden-fixture
structure, master 40 Hz both channels + slave 40.4 Hz R-only with
`coupling_ref = 1`; I = the SAME descriptor with coupling 0 — the naive
independent whose stale own-theta fields now render; I' = independent with
the master's theta fields REPLICATED). The renderer's coupling semantics
read from code + spec: a coupled slave's theta envelope is the MASTER's
mod-phase function; the slave's own mod fields are IGNORED. Items 1-10 of
the memo executed; the B working points and all three refusal cases are
reproduced first, corpus hashes re-asserted in-process against the recipe
(item 9), container bytes charged (60/98; coupling costs ZERO — item 8).

**The decisive result: C renders BIT-EXACT equal to I' on every class**
(the equivalence theorem, measured over full spans). A coupled descriptor
delivers exactly what an independent descriptor with the master's theta
fields copied in delivers — same bytes (38/stream), same waveform. There
is NO acoustic-delivery capability available to coupling that static
authoring cannot reach. The promotion criterion terminates here.

What the gauntlet additionally measured (all in-support of the verdict):

1. **The naive-independent hazard is real and exactly characterized**: I
   delivers EXACTLY its authored inter-aural theta offset (90° in the
   golden-style arm) — and the two authored theta frequencies fix the
   inter-aural relationship's sweep rate: δf = 5.860 − 5.859 = 0.001 Hz,
   a decorrelation cycle of 1000 s (over the held-out 74.3 s recording,
   the 90° error wanders ±13.4°; over an 8-hour sleep track it cycles
   fully). Coupling makes this mis-authoring IMPOSSIBLE (one source of
   theta truth) — an authoring-safety property, not an acoustic one.
2. **The additive alternative fails on delivery band, measurably**: at
   BOTH energy normalizations (equal-carrier and equal-total — which
   coincide to ×1.000-1.001 by construction: with the theta tone at
   equal-theta-LINE-POWER the total energies match analytically), the
   additive arm delivers theta as a pure 5.859 Hz LINE — infrasonic,
   outside the reproducible band of real playback chains — while the AM
   representation delivers it as 34.141/45.859 Hz sidebands riding an
   audible carrier. Mixed-40 Hz interference is equivalent between the
   structures (the differentiation is spectral placement, exactly as the
   memo's "if coupling merely changes the spectrum as predicted" clause
   anticipated).
3. **The renderer's deterministic quantization floor is quantified**
   (item 6): rendered integer vs the ideal float AM formula
   (AUX_TABLE14 is SIN-based, proven by the measured sideband-arg
   algebra aUL = φc+φm+π, aLL = φc−φm): max |Δ| = 4.39 PCM units
   (4.79e-4 of the 19%-FS peak), RMS |Δ| = 1.10, ALL deviations negative,
   tracking the carrier slope (~5e-4 rad effective lag from the
   frac>>14 / env>>15 / product>>29 truncation chain). Every phase metric
   inherits this floor (B's 1e-3 bar).
4. **A metric lesson recorded**: sideband args determine the modulation
   phase only mod π — an envelope inverted by 180° flips BOTH sideband
   signs and is invisible to any sideband-arg metric; the branch-safe
   form is the DOUBLED differential (Δθ² = 2(θ_slave − θ_master), exact
   0 for C/I', exact ±π for the 90° I arm). Panning the sweep to {0°,
   90°} reflects this; the bit-exact C ≡ I' / C ≠ I pair resolves every
   case including 180°.
5. **Routing/downmix/seek identities verified exact** (item 7): the R-only
   slave renders zero into L (full-span integer identity), the downmix
   (L+R) = 2×master + slave per sample, and random-access rendering at
   mid-file equals the continuous span bit-exact. Real transcode/EQ
   stability belongs to G24-E's playback matrix and is recorded there as
   the outstanding playback-delivery evidence.

Held-out classes (cinematic_calm, jazz_brass): every arm + every assert,
no sweep — the verdict reproduces. Sweep (classical_piano): depth
{0.25, 0.5} × slave offset {0°, 90°}: C/I' bit-exact and floor-exact at
every cell; I authored-exact at every cell.

**Verdict: CLOSED — NO PROMOTION.** Coupling is mathematical
differentiation, not an acoustic-quality improvement: it is a 0-byte
authoring-safety mechanism (impossible theta mis-authoring) whose
delivered waveform is statically replicable bit-for-bit. The qualified
coupled fixtures remain valid (they are what the golden containers
encode); no CLI selector, no grammar change, no crate version. The
interference levers stay with amplitude/depth/carrier placement, and the
only measured delivery discriminators are in G24-E's playback matrix.

## G24-D — slow-wave delivery (closed 2026-12-09, verdict: DIGITAL PASS / ACOUSTIC DELIVERY LIMITED)

Instrument: `src/g24.rs::g24d_slowwave_delivery`. The S1 rates {0.75, 0.8,
1.0 Hz} on the qualified 40 Hz gamma carrier, depth 0.5, phase 0, stereo,
full duration, at each class's ADMITTED working point (identical headroom
rules to A/B/C; the three loud-master refusals are preserved verbatim).
Fidelity = S1's carrier-gated ratiometric demodulator re-run at the low
amplitudes — its tolerances HELD verbatim without being assumed (the demod
cancels amplitude; the depth error at 13-42% FS stays ≤ 3e-4).
Interference measurements are signal measurements (added energy, crest
factor, onset/offset discontinuity); none of them is audibility, comfort,
or efficacy.

Per-class × per-rate receipts (freq_err in Hz vs the declared rate; depth
recovered from the rendered PCM; phase_err in samples of the envelope peak
from period/4; `add` = overlay RMS vs music RMS at the admitted amplitude;
mix-depth via the exact Hann differential on the delivered mix):

| class | rate | freq_err | depth (PCM) | phase_err | add | crest | offset-disc | mix-depth |
|---|---|---|---|---|---|---|---|---|
| classical_piano | 0.75 | 0.00013 | 0.5002 | 71 | +0.3 dB | 5.19→4.56 | 34 | 0.5000 |
| classical_piano | 0.8 | 0.00000 | 0.5001 | 162 | +0.3 dB | 5.19→4.49 | 18 | 0.4999 |
| classical_piano | 1.0 | 0.00000 | 0.5001 | 155 | +0.3 dB | 5.19→4.61 | 34 | 0.5000 |
| cinematic_calm (held-out) | 0.75 | 0.00013 | 0.5001 | 64 | **+15.6 dB** | 6.88→2.86 | 6730 | 0.5000 |
| cinematic_calm (held-out) | 0.8 | 0.00000 | 0.5000 | 151 | **+15.6 dB** | 6.88→2.84 | 15318 | 0.5000 |
| cinematic_calm (held-out) | 1.0 | 0.00000 | 0.5000 | 153 | **+15.6 dB** | 6.88→2.90 | 19532 | 0.5000 |
| jazz_brass (held-out) | 0.75 | 0.00012 | 0.5003 | 69 | −3.5 dB | 5.44→5.62 | 1933 | 0.4999 |
| jazz_brass (held-out) | 0.8 | 0.00000 | 0.5002 | 157 | −3.6 dB | 5.44→5.62 | 2169 | 0.5000 |
| jazz_brass (held-out) | 1.0 | 0.00000 | 0.5002 | 161 | −3.5 dB | 5.44→5.52 | 3015 | 0.5000 |
| jazz / electro_funk / electronic_loop | — | REFUSED at any amplitude (budgets −655/−651/−656, per A/B/C) | | | | | | |

Findings:

1. **DIGITAL PASS — the fidelity criterion is met everywhere**: envelope
   frequency recovered to ≤ 1.3e-4 Hz, depth to ≤ 3e-4 of the declared
   0.5 (S1's ±0.005 bar holds verbatim at 13-42% FS — the ratiometric
   demodulator was built amplitude-independent), phase within 162
   samples (≤ 0.9% of the slow period, floor-scaled), seek and
   block-boundary rendering bit-exact, onset exactly zero, S0 control
   leaked ≤ 0.005 depth nowhere.
2. **The AM envelope SURVIVES linear playback exactly** (the delivery
   mechanism's key property, measured): through three explicitly
   identified numerical playback filters — HP 300 Hz (small speaker,
   −17.6 dB on the overlay), HP 30 Hz ×2 (subsonic, −3.9 dB), LP 8 kHz
   (the N22 degraded-row class, −0.0 dB) — the recovered depth ratio
   stays within 0.0003 of the unfiltered value on every
   class/rate/filter cell (0.5064…0.5087 across all 27 cells). The HP
   filters shift the carrier's phase by up to ~82° (an HP far below its
   cutoff is nearly a differentiator), which is EXACTLY why the
   post-filter demodulator is a complex I/Q lock-in: a |y|-at-gate
   demod breaks on the phase shift (measured: the ratio pinned at 1.0);
   the lock-in is phase-immune by construction.
3. **ACOUSTIC DELIVERY LIMITED — the honest half of the verdict**: the
   fidelity survives the filters, the ENERGY does not. A plausible
   small-speaker highpass removes 98% of the overlay's absolute power
   (−17.6 dB around 40 Hz). Whether the modulation is audible through a
   given playback chain depends on that chain's 40 Hz behavior — a
   transfer-function characterization, recorded per filter, NOT an
   audibility claim (the memo's boundary, kept).
4. **The disturbance proxies are recorded as measured signals**: on the
   quiet cinematic class the admitted-amplitude overlay adds +15.6 dB
   over the music and the mix's crest factor drops 6.88→2.86-2.90 (the
   overlay dominates the recording's dynamics — the headroom policy
   admits it because the MASTER's peaks leave budget, while its quiet
   RMS makes the overlay proportionally loud; this is the amplitude
   lever C identified, now with numbers). The offset discontinuity (the
   no-fade end-of-stream, up to 19,532 PCM ≈ 60% FS at cinematic's file
   end) is a real end-of-playback click potential under the frozen
   grammar — recorded; authoring-side mitigation (shorter durations,
   quieter tails) is available, a new fade field is not.
5. **Item 5's quantization error**: inherited from G24-C's deterministic
   reference (max 4.39 PCM ≈ 4.79e-4 of a 19%-FS peak) — the slow rates
   add no new error mechanism; the S1-method depth errors here (≤ 3e-4)
   ARE that floor expressed in envelope units.

**Disposition: DIGITAL PASS / ACOUSTIC DELIVERY LIMITED.** The slow-wave
arms are faithfully generated (fidelity within tolerance everywhere,
continuity exact, controls clean); the delivery characterization shows
the modulation envelope is invariant under linear playback processing
while its absolute level is band-placement-dependent (materially
attenuated by a plausible 300 Hz highpass). No comfort or sleep-quality
claim is made or authorized. Transcode/EQ field characterizations remain
G24-E. No renderer change, no grammar change, no crate version.

## Handoff

G24-E (playback robustness) inherits the D filter-response measurements
and C's outstanding transcode/EQ items; the demodulation instruments here
(S1 ratiometric + I/Q lock-in) are its reference tools. The G24-A..D
records leave the qualified representation unchanged; no G24 gate so far
produced a promotion that touches the frozen grammar or the published
0.13.0.
