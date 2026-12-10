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
   coincide to ×1.000-1.001 by construction: the additive theta tone was
   authored at power EQUAL TO THE TWO AM SIDEBANDS' COMBINED POWER —
   T = A·d/√2, i.e. d²/2 = 12.5% of carrier power at depth 0.5 — so
   RMS² matches analytically on both sides: A²/2 + (A·d/2)² on each), the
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
   class/rate/filter cell (0.5064…0.5087 across all 27 cells) — within
   the TESTED transfer functions, whose gains vary slowly across the
   ±1 Hz sideband span; the ratio-invariance is NOT a property of
   arbitrary linear filters (a notch or shelf on one sideband would
   rescale the recovered depth). The HP filters shift the carrier's
   phase by up to ~82° (an HP far below its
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

## G24-E — playback robustness (closed 2026-12-09, carrier placements measured)

Instrument: `src/g24.rs::g24e_playback_robustness` (corpus-gated). The 40 Hz
control at D's three rates plus the additional existing-grammar carriers
{396, 528, 852} Hz (the mnemonic preset names are authoring metadata only —
the descriptor sees carrier/mod fields), each measured before
transformations, through REAL lossy codecs (AAC-LC 128 kbps and MP3 128
kbps round-trips on the overlay alone AND on the realistic
music+overlay mix), and through D's numerical EQ set. Estimators: the
validated complex I/Q lock-in for transformed audio; the direct
signal-difference estimator on the untransformed path asserts
mix − music == render bit-exact over the FULL span; the pre-codec mix
lock-in values are the controlled reference for the lossy comparisons.
All fidelity asserts (S1 instrument per carrier: depth/frequency/phase)
pass on every row before any robustness number is recorded.

Per-carrier classifications (every class: piano grid + held-outs at rate
1 Hz; the full receipts are the test's G24E lines):

| placement | fidelity (S1) | EQ HP300 | EQ HP30×2 / LP8k | AAC-LC 128k | MP3 128k | verdict |
|---|---|---|---|---|---|---|
| 40 Hz (control, {0.75/0.8/1 Hz}) | depth ≤3e-4 off, freq ≤1.3e-4 Hz | −17.6 dB energy, depth ratio 1.0000 | −0…−3.9 dB, ratio 1.0000 | ratio ≥0.991, phΔ ≤0.6°, artifact −47…−50 dB | ratio 1.000, artifact −26 dB | DIGITAL PASS / DELIVERY LIMITED |
| 396 Hz | depth ≤3e-4 off (phase_err 38-72 smp) | −2.1 dB, ratio 1.0000 | −0/−0.1 dB | ratio ≥0.987, phΔ ≤0.5°, artifact −45…−47 dB | ratio 1.000, −26 dB | DIGITAL PASS / DELIVERY PASS |
| 528 Hz | depth ≤3e-4 off (phase_err 27-54 smp) | −1.4 dB, ratio 1.0000 | −0/−0.1 dB | ratio ≥0.988, phΔ ≤0.5° | ratio 1.000 | DIGITAL PASS / DELIVERY PASS |
| 852 Hz | depth ≤3e-4 off (phase_err 8-33 smp) | −0.7 dB, ratio 1.0000 | −0/−0.1 dB | ratio ≥0.988, phΔ ≤0.4° | ratio 1.000 | DIGITAL PASS / DELIVERY PASS |
| jazz/electro_funk/electronic_loop | — | — | — | — | — | NOT ADMISSIBLE (refused at any amplitude, budgets −655/−651/−656) |

Findings:

1. **Lossy codecs leave the modulation intact on EVERY tested placement**:
   post/pre depth ratio ≥ 0.991 across all 30 codec cells, carrier-phase
   shift ≤ 0.6°, stereo center preserved bit-exactly (L/R max Δ = 0 —
   joint-stereo coding does not split a mono overlay), codec artifacts
   −44…−50 dB (AAC) / −26 dB (MP3, its usual tone SNR). The realistic
   mixed-path ratios (music riding along) are ×0.991–1.012 of the pre-codec
   reference — the differentiation survives the real playback path, not
   only the sterile one.
2. **The placement gradient is in the EQ, exactly as D predicted**: the
   300 Hz highpass costs −17.6 dB of energy at 40 Hz vs −2.1/−1.4/−0.7 dB
   at 396/528/852 Hz — while the MODULATION DEPTH stays ratio-1.0000
   through every filter (AM's sidebands live WITH the carrier; any linear
   filter moves them together). The limiter on 40 Hz is energy placement,
   not modulation integrity.
3. **Envelope-fidelity margin IMPROVES with carrier frequency**: the S1
   phase-error of the recovered 1 Hz envelope falls 155→8 samples from
   40→852 Hz (the gate resolves the envelope better at faster carriers);
   depth and frequency fidelity are identical everywhere. Higher-carrier
   AM delivers the SAME slow envelope with MORE measurement precision.
4. **Interference context (the music's own line at each carrier — the
   amplitude lever's mask)** measured per class: 528 Hz on piano carries
   10.4M music line (the worst context of the grid), 852 Hz on cinematic
   the best (255k); 396 Hz is consistently low across classes. These are
   signal measurements, not annoyance claims.
5. **Termination receipt (item 10)**: a stream ending off the carrier's
   own zero-crossing ends at 6,202 PCM (the no-fade worst case); a
   duration quantized to the 2205-sample carrier-period grid ends at
   34 PCM — a 181× click reduction achieved PURELY by authoring
   (duration_samples), no grammar change. The frozen grammar already
   carries the mitigation.
6. Seek/random access at a 1-hour offset matches the render internals
   bit-exactly; decoded length is exact for AAC (priming-compensated);
   the S0 control and refusals are preserved.

**Measured carrier-placement recommendation (no efficacy claim):** on
tested playback transformations, the 396–852 Hz placements are
DELIVERY PASS end-to-end (lossy codecs + all EQ), while 40 Hz is
DELIVERY LIMITED specifically by small-speaker highpasses (its modulation
integrity itself survives at ratio 1.0). Among the robust placements,
396 Hz combines full-pass robustness with the lowest music-line context
across most of the corpus — the measured best compromise — with 852 Hz
preferred where the host music is quietest there (per-class table above).
40 Hz remains the canonical sleep-qualified carrier of the frozen
grammar; promoting ANY carrier as better suited to listening or to sleep
requires evidence beyond these signal measurements and is explicitly NOT
granted by this gauntlet.

**Handoff to G24-F (adaptive musical integration):** the per-class
music-line table at candidate carriers IS the selection signal F should
adapt on (mask-aware amplitude/carrier choice against the held-out
classes), with E's transform-survival table as the fixed robustness
floor. The instruments to reuse: `lockin_depth` (phase-immune depth),
`am_spec` (parametric descriptors), `align` (sample-accurate
post-codec alignment), and the direct-difference identity as the
untransformed-path oracle.

Host note: the local ffmpeg binary is presently unusable (dyld: missing
libx265.216.dylib), so the codec battery ran entirely on afconvert (AAC-LC,
macOS system encoder) and lame (MP3); the recorded receipts are encoder-faithful
both ways.

### Codec-provenance receipts (per the close-out memo: tested IMPLEMENTATIONS, hashes, argv)

The E claim is scoped to the tested implementations, not to codec
families generally: **slow-wave modulation survived the tested AAC-LC and
MP3 playback transformations.** FFmpeg-based transcoding was NOT tested
(missing libx265) and is neither validated nor invalidated by this record.

| codec | tested implementation | status |
|---|---|---|
| AAC-LC 128 kbps | macOS `afconvert` 2.0 (CoreAudio; `/usr/bin/afconvert`) | PASS |
| MP3 128 kbps | `lame` 3.100 64bits (`/opt/homebrew/bin/lame`) | PASS |
| FFmpeg-based transcoding | unavailable on this host (dyld: libx265.216.dylib missing) | NOT TESTED |

Host: macOS 27.2.1 build 26B131, arm64. Verbatim arguments (as wired in
`src/g24.rs`): AAC encode `afconvert -f m4af -d aac -b 128000 in.wav
out.m4a`; AAC decode `afconvert -f WAVE -d LEI16 in.m4a out.wav`; MP3
encode `lame --quiet -b 128 in.wav out.mp3`; MP3 decode `lame --quiet
--decode in.mp3 out.wav`. Input format for every row: classic PCM WAV,
16-bit, stereo, 44.1 kHz (piano 705,600 frames / cinematic 3,277,429 /
jazz_brass 1,210,109). afconvert's decode emits WAVE_FORMAT_EXTENSIBLE
(40-byte fmt + an FLLR filler chunk) and is chunk-walked and rewrapped to
the classic 16-byte fmt in-test before parsing; `lame --decode` emits the
classic fmt with the input's exact frame count. Output artifact sizes
(piano 40 Hz canonical row): .m4a 181,999 B; .mp3 257,043 B; decodes match
the input length (MP3 exactly; AAC priming-compensated).

Reproducibility: `lame` encode is byte-deterministic (a fresh re-encode
reproduces the recorded artifact exactly). `afconvert` produces a
deterministic AAC bitstream whose DECODED PCM payload is bit-identical
across runs, but the .m4a container bytes carry run metadata — so the
reproducibility object for AAC is the decoded payload, not the container.
Canonical-row SHA-256 (piano 40 Hz, the 16.0 s row; inputs from the
locked corpus): overlay render input `d2e743c3…f3da03`; AAC decoded
PCM payload `1d2e64f1` (16-hex; bit-identical across fresh re-encodes);
M4A container of record `8c7ac85b…2c720e` (timestamp-dependent);
`classical_piano_40_aac_out.wav` (rewrapped) `5ae1cf80…188a40`; MP3
`e5d356ce…73f76`; MP3 decode `6b078e8c…6bd40aa`; mixed-path AAC decode
`c560e847…af69ea`. Full artifacts remain under $TMPDIR/g24e_codec until
pruned; the battery regenerates all of them from the hash-locked corpus
plus the argv above.

### G24-F implication (executed)

Adaptive musical integration proceeded WITHOUT repairing FFmpeg — per the
close-out memo — reusing the qualified `afconvert`/`lame` paths as the
playback-transform baseline (see the G24-F section below: closed PASS the
same day at commit `b0fb49e`, using afconvert for its codec receipt on
the chosen arm). All boundaries preserved: wire v8 and the ACAUX grammar
unchanged, published 0.13.0 unchanged, no neurological/sleep-efficacy
claims.

## G24-F — adaptive musical integration (closed 2026-12-09, PASS with conditional findings)

Instrument: `src/g24f_adaptive_integration` in `src/g24.rs` (corpus-gated).
**Pre-registration (item 2, committed before any holdout number):** dev
recording = classical_piano only; features from full-span ch0 music Hann
lines: A(fc) = the music line AT the carrier (the direct mask), B(fc) =
the mean music line at fc±2/±5 Hz (the local band), C(fc) = E's
pre-registered EQ-loss table {396: 2.1, 528: 1.4, 852: 0.7} dB (constants,
not fitted). Arms: F0/F1/F2 fixed {396, 528, 852}; F3 = argmin A; F4 =
argmin B; F5 = argmin 0.5·Â+0.3·B̂+0.2·Ĉ; F6 = post-hoc LI oracle
(diagnostic only). **Pre-registered objective: LI = 10·log10(music_line /
overlay_line) at the chosen carrier on the mid-120 s window (lower =
better integration); PASS = LI(F0) − LI(arm) ≥ 0.5 dB on BOTH independent
holdouts with no clipping/drift/seek regressions.** The margin (0.5 dB)
sits far above the line-estimator's measurement floor (≪0.1 dB).

Independent holdouts (item 3, ACQUIRED): two CC0 full albums from
Wikimedia Commons (uploader Daniel William Lawrence), genuine independent
recordings never used in A–E — "A Land of Corn and Wine" (53.1 min) and
"Blessed is the Wood" (44.7 min), 16-bit PCM stereo **48 kHz**, hash-locked
in `scripts/g24_fetch.sh` (39512f9f…5b99, 56292c2e…2f15) with their
Commons provenance pages. Provenance is verifiable; the transfer claim is
real, not assumed.

Receipts (ΔLI vs the fixed-396 baseline F0):

| recording | lines A {396, 528, 852} | F3 / F4 / F5 pick | ΔLI vs F0 | F6 oracle |
|---|---|---|---|---|
| classical_piano (DEV, 44.1k) | {676k, 10.4M, 1.86M} | 396 / 852 / 852 | +0.00 (TIE) / −4.39 / −4.39 | 396 Hz |
| holdout A (CC0 album, 48k) | {83.7M, 67.5M, 5.63M} | 852 / 852 / 852 | **+2.79** / +2.79 / +2.79 | 528 Hz (gap +2.31) |
| holdout B (CC0 album, 48k) | {129M, 135M, 12.3M} | 852 / 852 / 852 | **+11.56** / +11.56 / +11.56 | 852 Hz (gap 0.00) |

Findings:

1. **PASS on the pre-registered gates**: every adaptive arm beats fixed
   396 Hz on BOTH independent holdouts, by +2.79 dB (holdout A) and
   +11.56 dB (holdout B) — 5.6× and 23× the pre-registered 0.5 dB margin,
   far above the estimator floor — with zero regressions: no clipping
   (asserted per sample), HP300 transform depth intact (ratio ≤ 0.02 dev
   from pre), AAC round-trip drift ≤ 0.006, 1-hour-offset random access
   bit-exact, stereo identity, onsets zero, 60 B containers per arm.
2. **Conditional finding (per class, as the memo anticipates)**: there is
   NO universal optimal carrier. On the DEV piano recording, fixed-396 IS
   the optimum (the selector correctly defers — F3 ties the baseline) and
   the F4/F5 band-blended weights LOSE 4.39 dB there; on both holdout
   albums 852 Hz wins decisively. The adaptive selection adapts BECAUSE
   the music spectra differ; any fixed carrier loses somewhere.
3. **Oracle gaps quantify the selection headroom**: F3's full-span mask
   misses window-level spectral movement — on holdout A the mid-window LI
   says 528 Hz is 2.31 dB better than the full-span-selected 852. A
   windowed (per-segment) selector could recover that gap; out of scope
   here (the pre-registered selector is whole-file, per the memo's
   no-real-time-switching boundary).
4. **Endpoint quantization must be computed per (rate, carrier) — item 8**
   produced the sharpest cross-gate finding: the minimal integer-period
   block is gcd-derived — 44.1 kHz: 396→1225, 528→7350, 852→3675,
   40→2205 samples; **48 kHz: 396→4000, 528→1000, 852→4000, 40→1200**. The
   D-era 2205-sample grid applied off-grid ends a 396 Hz stream at
   6.8k PCM (≈ half of peak) instead of the on-grid 375 PCM — and on 48 kHz
   files even the 40 Hz carrier is off-grid (6.2k PCM vs 33 on-grid!). The
   D receipt was 44.1 kHz-specific; authoring tools must derive the grid
   from gcd(rate, carrier) at write time.
5. Equal overlay-energy budgets asserted across arms (same admitted
   amplitude; carrier-independent RMS); the E transform battery
   (per-cell drift asserts), the direct-difference identity, and the codec
   receipt all pass on every measured cell. Wire v8 untouched (no encode
   in the gate); every sidecar 60 B, parse-back exact (item 10).

**Verdict: PASS — music-aware carrier selection improves the
pre-registered integration objective on genuinely independent recordings
(+2.79/+11.56 dB vs fixed 396 Hz, both above the pre-registered 0.5 dB
margin, zero regressions), with conditional findings**: the improvement
is inherently per-recording (no universal carrier — the fixed default
396 Hz remains correct for piano-like spectra and ties the selector
there); F5's combined weights are NOT yet better than plain mask-aware
selection (F3 achieves the same wins with one feature); and whole-file
selection leaves up to 2.31 dB on the table vs windowed selection (a
pre-registerable F-track refinement, not a format change). These are
authoring-layer findings: NO grammar, wire, renderer, or crate change.

**Handoff to G24-G (scientific closure)**: the G24 record now spans
corpus baseline (A), two negative gates (B, C), a digital-positive /
delivery-limited gate (D), a placement-robustness gate (E), and an
adaptive-authoring PASS (F) — with conditional per-class findings and the
no-universal-carrier statement. G24-G should close the program across
exactly those positive/negative/conditional results, restate the
S1/physiology boundary, and freeze the authoring guidance: default 396 Hz
for music-adjacent placement, mask-aware selection where the music line
table justifies it, duration grids derived per (rate, carrier), and the
amplitude lever bound by headroom admission.

## G24-G — final scientific closure (2026-12-09, verdict: PASS WITH LIMITATIONS)

### Gate-by-gate verdict matrix (all closed; lineage `d568ad1 → 6bafc56 → 11d8a8c → efb9138 → b0fb49e → d88af52`)

| gate | verdict | commit |
|---|---|---|
| G24-A real-recording acquisition | recorded: 8-class hash-locked corpus (6 original + 2 F holdouts); float/24-bit sources REJECTED, never converted; headroom admission policy established (loud masters refused at any amplitude) | program record + `d568ad1` chain |
| G24-B fixed vs phase-aware 40 Hz | NEGATIVE — phase-aware delta within the renderer's quantization floor (≤2e-3 relative) | `d568ad1` |
| G24-C coupled vs independent | NO PROMOTION — C ≡ I′ bit-exact (equivalence theorem); coupling = 0-byte authoring safety, statically replicable | `6bafc56` |
| G24-D slow-wave delivery | DIGITAL PASS (fidelity within floors) / ACOUSTIC DELIVERY LIMITED (−17.6 dB through a plausible 300 Hz highpass) | `11d8a8c` |
| G24-E carrier placement | 396/528/852 Hz DELIVERY PASS through the tested codecs and EQ; 40 Hz DELIVERY LIMITED; codec provenance receipts added | `efb9138` + `d88af52` |
| G24-F adaptive selection | PASS on the preregistered LI objective (+2.79/+11.56 dB vs fixed 396 Hz on both independent holdouts), conditional findings recorded | `b0fb49e` |

No conditional finding is promoted to a universal rule anywhere in this
record: the 852 Hz holdout wins do not make 852 Hz universal (396 Hz is
the optimum for piano-like spectra), and the piano tie does not disable
adaptation (it demonstrates correct deferral).

### Quantitative scientific audit

**The LI metric (G24-F), exact definition**: LI = 10·log10(|music Hann
line at fc| / |overlay Hann line at fc|), both lines measured with the
identical estimator over the identical mid-120 s window; LOWER = better
integration; ΔLI = LI(F0) − LI(Farm), POSITIVE = improvement — verified
against the raw receipts (piano: LI {−32.03, −20.16, −27.64}; holdout A:
{−31.65, −36.75, −34.43}; holdout B: {−32.34, −32.08, −43.91}; the
reported ΔLI +2.79 = −31.65 − (−34.43), +11.56 = −32.34 − (−43.91)). The
preregistered threshold (0.5 dB) and measured margins are retained
UNROUNDED. Explicit boundaries: the metric is a spectral signal ratio,
NOT a psychoacoustic listening score; two independent albums do not
establish universal genre transfer; whole-file feature analysis is
offline authoring selection, NOT causal real-time prediction (no
switching is implemented or claimed); the F6 oracle is a post-hoc
diagnostic, NOT a deployable selector (it measured the evaluation window
the arms were scored on); and NO clinical, cognitive, spiritual or
sleep-efficacy conclusion follows from any G24 measurement.

**AM sideband amplitude vs power**: for sinusoidal AM at depth d, each
sideband has amplitude d/2 of the carrier (0.25 at d = 0.5), each
sideband POWER is (d/2)² = 6.25% of carrier power, and the two sidebands
TOGETHER carry 12.5% of carrier power — NOT 50% of carrier energy. The
committed receipts are consistent with this: the F receipts recover
mix-Hann depth (|s1|+|s2|)/|carrier| = 0.5000 (in the amplitude domain,
= d); the C receipt `sidebands 1086037159` is the SUM of sideband
amplitudes (predicted d×carrier amplitude = 1.078e9, +0.7% = the
B-recorded rectangular bin-leakage floor). The C additive normalization
was authored in the POWER domain: theta tone amplitude T = A·d/√2
equates the tone's power to the sideband PAIR's power (d²/2 = 12.5% of
carrier power), which is exactly why both arms' RMS evaluate to
√(A²/2 + (A·d/2)²) analytically (measured 4586 vs 4589 — the recorded
×1.001 scale). No record claims 50% of carrier energy from the
sidebands.

**Filtering claims are restricted to the tested transfer functions**
(HP 300 Hz slow-gain, HP 30 Hz ×2, LP 8 kHz, plus the tested codec
implementations afconvert/Lame). The measured depth-ratio invariance
depends on the filter's gain varying slowly across the ±1 Hz sideband
span; arbitrary linear filters (a notch or shelf on one sideband) would
rescale the recovered depth ratio and are not covered by this record.

### Conservative authoring guidance (research policy, not a format feature)

1. **Fixed 396 Hz remains the tested baseline** carrier for
   music-adjacent placement (DELIVERY PASS in E, the F0 comparison point
   in F).
2. **Music-line-aware selection (F3) is the leading optional OFFLINE
   selector** where recordings permit whole-file analysis: one feature
   (the music's Hann line at each candidate carrier), argmin, no weights
   to tune — F achieved every win with it.
3. **528 and 852 Hz remain supported alternatives** (each DELIVERY PASS
   in E; 852 Hz won both F holdouts, 528 Hz won holdout A's mid-window).
4. **The existing peak-headroom refusal policy stays in force** (admitted
   amplitude from MIX_CEILING-derived budgets; loud masters refused at
   any amplitude — never gain-escalated).
5. **Endpoint grids are derived per (rate, carrier)** — the minimal
   integer-period block N = rate_millihertz / gcd(carrier_mhz,
   rate_millihertz): 44.1 kHz {396→1225, 528→7350, 852→3675, 40→2205};
   48 kHz {396→4000, 528→1000, 852→4000, 40→1200}. Apply with the
   carrier-phase (sloped residual ≈ one sample of carrier) and envelope
   caveats from the D/E sections.
6. **Endpoint quantization reduces but does not eliminate end-of-stream
   clicks** (measured on-grid ends of 33–925 PCM, bounded by the
   carrier's own sample-slope; the envelope phase at the boundary is
   uncontrolled; the off-grid worst case approaches half of peak).
7. **No new renderer field, CLI selector or ACAUX grammar change** is
   adopted on the basis of G24: selection is authoring-side (whole-file
   features over frozen descriptor fields).

### Reproducibility inventory

- **Corpus**: 8 classes, CC0/OGA/Commons provenance with per-file
  SHA-256 in `scripts/g24_fetch.sh` — re-verified hash-exact at closure
  (all 8 "have (verified)"; originals never converted: 16-bit PCM stereo
  at 44.1 kHz {piano, jazz, electro_funk, jazz_brass, cinematic_calm},
  96 kHz {electronic_loop}, 48 kHz {the two F holdout albums}).
- **Wire/grammar identity**: wire v8 golden vectors and the ACAUX grammar
  (60 B single / 98 B double, coupling field free) re-asserted inside
  every G24 gate run; no wire encode occurs in any gate.
- **Published release**: crates.io `manifold-acoustics 0.13.0` —
  re-checked at closure: `yanked = false`, created
  2026-12-08T23:44:43.587779Z, checksum `a22d153421d453e4…` matching the
  publication record. UNCHANGED.
- **Commit lineage**: `0e953ac` (S1) → publication chain (`3ade8bb`,
  `23712dd`) → `d568ad1` (B) → `6bafc56` (C) → `11d8a8c` (D) →
  `efb9138` (E) → `b0fb49e` (F) → `d88af52` (E provenance).
- **Estimator inventory** (all validated in-record): the S1 ratiometric
  carrier-gated demodulator (amplitude-independent); the complex I/Q
  lock-in (phase-shift-immune; two-pass state settling); Hann
  differential lines (mask-free); sample-accurate post-codec alignment;
  the direct signal-difference identity for untransformed paths.
- **Numerical floors recorded in-record, not summarized**: renderer
  quantization max 4.39 PCM / RMS 1.10 (4.79e-4 of a 19%-FS peak,
  all-negative through the truncation chain); rectangular-line depth
  leakage ~0.6-0.7%; Hann-line depth floor ≤3e-4; S1 bounds (384 smp
  period / 256 smp phase / 0.005 depth); codec drift ≤0.009; the LI
  margin floor ≪0.1 dB.
- **Test inventory**: 174 tests — 133 always-run + 41 corpus-gated, green
  at closure (133/0/41); fmt and clippy clean.

### Supported claims (and their receipts)

1. ACAUX overlays never change the primary wire v8 bytes (every gate's
   in-process corpus-hash and golden asserts).
2. The qualified AM representation recovers envelope
   frequency/depth/phase within the recorded floors on real recordings
   at admitted amplitudes (D).
3. The modulation envelope survives the tested linear EQ transforms at
   depth-ratio 1.0 and the tested lossy codec round-trips at ratio
   ≥0.991 (D/E).
4. Slow-wave fidelity at 0.75/0.8/1 Hz is digitally qualified (D).
5. Music-aware offline carrier selection improves the preregistered
   local-interference objective on the tested independent recordings
   (F).
6. Coupling is authoring safety only (C).

### Explicitly unsupported claims

NO audible-difference, listening-comfort, masking-perception,
device-or-brand playback, genre-universal placement, real-time
adaptation, or neurological/clinical/cognitive/spiritual/sleep-efficacy
claim is made or authorized by G24. Signal measurements are signal
measurements.

### Remaining measurement limitations

Two-album independent-holdout coverage; whole-file (not windowed)
selection (the identified ≤2.31 dB headroom); the tested transform set
(three numerical filters, two codec implementations); 40 Hz acoustic
delivery limited to chains that reproduce low-frequency energy; the
host's FFmpeg unavailable (an environmental gap, not an evidence gap).
Psychoacoustic listening, device measurement and physiological studies
are SEPARATELY PREREGISTERED research programs, not G24 gates.

### Frozen production-format confirmation

Wire v8, the ACAUX v1 grammar (60/98 B descriptors, the coupling field),
the CLI surface, and the published `manifold-acoustics 0.13.0` are
unchanged by the entire G24 program. The applied research record is
FROZEN at this state; future work in those directions opens the next
preregistered program rather than reopening G24.

**Final G24 verdict: PASS WITH LIMITATIONS** — every gate closed with
committed receipts; the evidence reconciles; the limitations above are
recorded, not hidden. G24 is FROZEN.
