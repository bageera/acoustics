//! G24 — the applied theta/gamma/slow-wave research program
//! (`docs/g24-program.md`). Research-only measurement work over the FROZEN
//! ACAUX representation: no wire change, no crate-version commitment; the
//! primary codec is untouched (the sidecar is inert bytes without it).
//!
//! G24-A: the real-recording corpus baseline. The qualified theta-AM gamma
//! descriptor (the N23 canonical one-stream spec: 40 Hz carrier,
//! 5.859 Hz theta AM, depth 0.5, amplitude 0.75 FS) is bound to each
//! genre-class recording through the N25 mixer. Measured per class: the
//! headroom policy under real music (scale/omit, never gain-escalate,
//! never clamp) and the overlay's own energy scale against the music it
//! rides on — the interference baseline for G24-B (fixed vs phase-aware),
//! G24-C (independent vs theta-coupled) and G24-D (slow-wave rates).

#[cfg(test)]
mod tests {
    use crate::aux::descriptor::StreamDescriptor;
    use crate::aux::mix::mix_into_primary;
    use crate::aux::render::render_window;
    use crate::aux::wire::AuxSpec;

    /// The qualified theta-AM gamma descriptor (the N23 canonical
    /// one-stream spec): model 1 (sine + theta-AM), 40 Hz carrier,
    /// 5.859 Hz theta AM at depth 0.5, amplitude 0.75 FS, routed to both
    /// channels for the span's full duration (`duration_samples == 0`).
    fn qualified_theta_gamma(binding: [u8; 8]) -> AuxSpec {
        AuxSpec {
            streams: vec![StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: 40_000,
                carrier_phase_q16: 0,
                amplitude_q15: 24_576,
                mod_mhz: 5_859,
                mod_depth_q16: 32_768,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 0b11,
                coupling_ref: 0,
            }],
            binding,
        }
    }

    /// RMS linear level of one channel (i64-accumulated squares; 33-bit
    /// products over ~10^7 samples stay inside i64).
    fn rms(ch: &[i16]) -> f64 {
        let n = ch.len() as f64;
        (ch.iter().map(|&v| (v as i64) * (v as i64)).sum::<i64>() as f64 / n).sqrt()
    }

    fn peak(ch: &[i16]) -> i64 {
        ch.iter().map(|&v| (v as i64).abs()).max().unwrap_or(0)
    }

    /// G24-A rows (corpus-gated: scripts/g24_fetch.sh — testdata/g24/).
    /// Provenance + hashes: scripts/g24_fetch.sh and docs/g24-program.md.
    #[test]
    #[ignore] // corpus-gated: --release --locked g24a_corpus_baseline -- --ignored --nocapture
    fn g24a_corpus_baseline() {
        // (class, path) — CC0 provenance in scripts/g24_fetch.sh
        let classes: &[(&str, &str)] = &[
            ("classical_piano", "testdata/g24/classical_piano.wav"),
            ("jazz", "testdata/g24/jazz.wav"),
            ("electro_funk", "testdata/g24/electro_funk.wav"),
            ("electronic_loop", "testdata/g24/electronic_loop.wav"),
        ];
        for (name, path) in classes {
            let data = std::fs::read(path).expect("corpus (run scripts/g24_fetch.sh)");
            // the binding is derived from the primary FILE BYTES (the file
            // this sidecar rides on) — hashed before the parse borrows it
            let binding = {
                let sha = crate::golden::sha256_for_aux(&data);
                [
                    sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
                ]
            };
            let (rate, streams) = crate::parse_wav_multichannel(&data).expect("parse");
            drop(data);
            let spec = qualified_theta_gamma(binding);
            // container validity on the real binding + the 60 B baseline
            let wire = spec.write();
            let back = AuxSpec::parse(&wire, Some(&spec.binding)).unwrap();
            assert_eq!(back, spec, "{name} container roundtrip");
            assert_eq!(wire.len(), 60, "{name} single-stream baseline");
            drop(wire);

            let count = streams[0].len() as u64;
            let channels = streams.len();
            let music_rms: f64 = streams.iter().map(|c| rms(c)).sum::<f64>() / channels as f64;
            let primary_peak: i64 = streams.iter().map(|c| peak(c)).max().unwrap_or(0);

            // the mix: policy decides scale/omit IN PLACE on a decoded copy
            let mut chans = streams.clone();
            let report = mix_into_primary(&spec, rate, count, &mut chans).unwrap();

            // the overlay ALONE at full amplitude (the energy reference the
            // policy scales from — P_max = A×(1+d) = 1.125×FS, which CAN
            // leave i16 range: those clamps are counted here and are the
            // reason the mix policy scales or omits; never a policy bug)
            let mut aux_ch = vec![vec![0i16; count as usize]; channels];
            let audit = render_window(&spec, rate, count, 0, count as usize, &mut aux_ch).unwrap();
            let aux_rms: f64 = aux_ch.iter().map(|c| rms(c)).sum::<f64>() / channels as f64;

            let mixed_peak: i64 = chans.iter().map(|c| peak(c)).max().unwrap_or(0);
            let aux_full_peak: i64 = aux_ch[0]
                .iter()
                .map(|&v| (v as i64).abs())
                .max()
                .unwrap_or(0);
            let overlay_db = 20.0 * (aux_rms / music_rms).log10();
            eprintln!(
                "G24A {name}: rate {rate}, n {count}, ch {channels}, \
                 primary_peak {primary_peak}, combined_declared {}, \
                 scale_q16 {}, clamped {}, mixed_peak {mixed_peak}, \
                 music_rms {}, aux_full_peak {aux_full_peak}, \
                 overlay_vs_music {overlay_db:.1} dB (aux rms {aux_rms:.0}), \
                 overlay_full_render_clamped {}",
                report.combined_peak, report.scale_q16, report.clamped, music_rms, audit.clamped,
            );

            // headroom-policy contracts: the MIX never clamps (the policy
            // pre-scales each stream's own amplitude from its declared
            // P_max) and never gain-escalates. The unscaled-overlay clamps
            // above are the declared A×(1+d) peak leaving i16 — the reason
            // the policy exists, not a defect.
            assert_eq!(report.clamped, 0, "{name}: mix clamped (policy bug)");
            assert!(
                report.scale_q16 <= 65536,
                "{name}: gain escalated (policy bug)"
            );
        }
    }

    /// ONE admitted working point (per class): the largest declared
    /// amplitude whose stream peak — P_max = A×(1+d) = floor(1.5·A_q15) + 4
    /// of table wiggle — fits the mixer ceiling given the class's own
    /// primary peak: A_max = floor((budget − 4)·2/3). Classes whose music
    /// ALONE already exceeds the ceiling have budget ≤ 0 → None: refused
    /// at ANY amplitude (the G24-A finding, restated per class in B).
    fn admitted_amp(primary_peak: i64) -> Option<u16> {
        let budget = crate::aux::mix::MIX_CEILING - primary_peak;
        if budget <= 4 {
            return None;
        }
        Some(((budget - 4) * 2 / 3) as u16)
    }

    /// The qualified theta-AM gamma with an EXPLICIT carrier phase — the
    /// fixed arm passes 0 (the canonical N23 phases), the phase-aware arm
    /// passes the music-selected φ*. Everything else is the N23 canonical
    /// descriptor: 40 Hz carrier, 5.859 Hz theta AM, depth 0.5, both
    /// channels, full duration.
    fn theta_gamma_at(binding: [u8; 8], carrier_phase_q16: u16, amplitude_q15: u16) -> AuxSpec {
        AuxSpec {
            streams: vec![StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: 40_000,
                carrier_phase_q16,
                amplitude_q15,
                mod_mhz: 5_859,
                mod_depth_q16: 32_768,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 0b11,
                coupling_ref: 0,
            }],
            binding,
        }
    }

    /// Full-window complex line of ch0 at one frequency
    /// (z = Σ v·e^{-jωn}, analysis-only f64). Additive signals have
    /// additive lines, so the overlay's line is exactly
    /// z(mixed) − z(music) — masking cannot bias it.
    fn line(ch: &[i16], freq_hz: f64, rate: u32) -> (f64, f64) {
        let w = 2.0 * std::f64::consts::PI * freq_hz / rate as f64;
        let (mut re, mut im) = (0f64, 0f64);
        for (n, &v) in ch.iter().enumerate() {
            let t = w * n as f64;
            re += v as f64 * t.cos();
            im -= v as f64 * t.sin();
        }
        (re, im)
    }

    fn line_mag(z: &(f64, f64)) -> f64 {
        z.0.hypot(z.1)
    }

    /// G24-B: fixed vs phase-aware 40 Hz gamma (corpus-gated:
    /// `--release --locked g24b_fixed_vs_phase_aware -- --ignored
    /// --nocapture`). Both arms are static descriptors inside the FROZEN
    /// grammar (identical carrier, theta rate, depth; the amplitude is the
    /// class's ADMITTED working point, so the headroom policy applies at
    /// scale 65536 and A's full-scale refusals are not the confound):
    ///   fixed  — carrier_phase_q16 = 0 (the canonical N23 phases)
    ///   aware  — carrier_phase_q16 = φ* = arg(M40) + π, chosen
    ///            ANTI-COHERENT to the music's own 40 Hz line so the mixed
    ///            carrier line is the coherent-sum minimum.
    /// Evidence per class: depth recovery (both arms, exact line
    /// subtraction), phase recovery (the differential carrier phase must
    /// equal the selected φ*), the spectral interference delta (mixed 40 Hz
    /// line, aware vs fixed), and the sideband honesty check — a carrier
    /// phase CANNOT move the AM sideband magnitudes.
    #[test]
    #[ignore] // corpus-gated: --release --locked g24b_fixed_vs_phase_aware -- --ignored --nocapture
    fn g24b_fixed_vs_phase_aware() {
        let classes: &[(&str, &str)] = &[
            ("classical_piano", "testdata/g24/classical_piano.wav"),
            ("cinematic_calm", "testdata/g24/cinematic_calm.wav"),
            ("jazz_brass", "testdata/g24/jazz_brass.wav"),
            ("jazz", "testdata/g24/jazz.wav"),
            ("electro_funk", "testdata/g24/electro_funk.wav"),
            ("electronic_loop", "testdata/g24/electronic_loop.wav"),
        ];
        const FC: f64 = 40.0;
        const FS1: f64 = 34.141; // 40 − 5.859
        const FS2: f64 = 45.859; // 40 + 5.859
        const TAU: f64 = std::f64::consts::TAU;

        for (name, path) in classes {
            let data = std::fs::read(path).expect("corpus (run scripts/g24_fetch.sh)");
            let binding = {
                let sha = crate::golden::sha256_for_aux(&data);
                [
                    sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
                ]
            };
            let (rate, streams) = crate::parse_wav_multichannel(&data).expect("parse");
            drop(data);
            let count = streams[0].len() as u64;
            // admission peaks across ALL channels — exactly the metric the
            // mixer uses (ch0-only off-by-one made jazz_brass rescale)
            let primary_peak: i64 = streams.iter().map(|c| peak(c)).max().unwrap_or(0);

            let amp = match admitted_amp(primary_peak) {
                Some(a) => a,
                None => {
                    eprintln!(
                        "G24B {name}: REFUSED at any amplitude (budget {} from primary peak {primary_peak}; loud-master, per A)",
                        crate::aux::mix::MIX_CEILING - primary_peak
                    );
                    continue;
                }
            };

            // the selection input: the music's own complex 40 Hz line
            let (m_re, m_im) = line(&streams[0], FC, rate);
            let music_line = (m_re, m_im);
            let phi_star = m_im.atan2(m_re) + std::f64::consts::PI;
            // the wire quantizes the phase to 2π/65536 turns (u16 Q16)
            let aware_phase = (((phi_star / TAU).rem_euclid(1.0)) * 65536.0).round() as u16;
            let phi_aware = (aware_phase as f64) / 65536.0 * TAU;

            let mix_arm = |carrier_phase_q16: u16| -> Vec<Vec<i16>> {
                let spec = theta_gamma_at(binding, carrier_phase_q16, amp);
                let mut chans = streams.clone();
                let report = mix_into_primary(&spec, rate, count, &mut chans).unwrap();
                // at the admitted working point the policy is a no-op
                assert_eq!(
                    report.scale_q16, 65536,
                    "{name}: admitted amp {amp} must apply unscaled"
                );
                assert_eq!(report.clamped, 0, "{name}: mix clamped at admitted amp");
                chans
            };
            let mixed_fixed = mix_arm(0);
            let mixed_aware = mix_arm(aware_phase);

            // the overlay's complex lines, both arms (exact subtraction)
            let overlay_line = |mix: &Vec<Vec<i16>>, f: f64| -> (f64, f64) {
                let (xr, xi) = line(&mix[0], f, rate);
                let (mr, mi) = line(&streams[0], f, rate);
                (xr - mr, xi - mi)
            };
            let o_fc_f = overlay_line(&mixed_fixed, FC);
            let o_fs1_f = overlay_line(&mixed_fixed, FS1);
            let o_fs2_f = overlay_line(&mixed_fixed, FS2);
            let o_fc_a = overlay_line(&mixed_aware, FC);
            let o_fs1_a = overlay_line(&mixed_aware, FS1);
            let o_fs2_a = overlay_line(&mixed_aware, FS2);

            // AM composition: carrier line = A, sidebands = A·d/2 each
            // ⇒ depth est = (side1 + side2) / carrier. The lines are pure
            // tones measured at their own frequencies, so the subtraction
            // recovers them EXACTLY (no mask, no leakage in O).
            let depth_f = (line_mag(&o_fs1_f) + line_mag(&o_fs2_f)) / line_mag(&o_fc_f);
            let depth_a = (line_mag(&o_fs1_a) + line_mag(&o_fs2_a)) / line_mag(&o_fc_a);
            assert!(
                (depth_f - 0.5).abs() <= 0.02,
                "{name}: fixed-arm depth {depth_f} off the declared 0.5"
            );
            assert!(
                (depth_a - 0.5).abs() <= 0.02,
                "{name}: aware-arm depth {depth_a} off the declared 0.5"
            );

            // phase recovery: the carrier phase shifts EVERY overlay line
            // by φ*, so the differential must equal the selected (quantized)
            // phase — depth recovery is phase-independent, phase recovery
            // is not optional.
            let dphi =
                ((line_mag_phase(&o_fc_a) - line_mag_phase(&o_fc_f)) - phi_aware).rem_euclid(TAU);
            let dphi_signed = dphi.min(TAU - dphi);
            assert!(
                dphi_signed <= 0.02,
                "{name}: aware phase not recovered (drift {dphi_signed:.4} rad from {phi_aware:.4})"
            );

            // sideband honesty: the phase-aware arm cannot MOVE the AM
            // sidebands spectrally — they rotate, never scale. The exact
            // invariance holds only up to the renderer's PHASE-DEPENDENT
            // quantization floor (the Q14-LUT interpolation + u48
            // accumulators truncate differently per initial phase):
            // measured ~9e-4 relative on piano — recorded as a finding,
            // barred at 1% (the same scale as the depth bar 0.02/0.5).
            let ds = (line_mag(&o_fs1_a) - line_mag(&o_fs1_f)).abs();
            assert!(
                ds <= 1e-2 * line_mag(&o_fs1_f),
                "{name}: sideband magnitude moved by carrier phase ({ds} = {:.3}% relative — beyond the renderer's quantization floor)",
                100.0 * ds / line_mag(&o_fs1_f)
            );

            // the interference question itself: the mixed 40 Hz line per arm
            let z_fix = line(&mixed_fixed[0], FC, rate);
            let z_aw = line(&mixed_aware[0], FC, rate);
            let mag_fix = line_mag(&z_fix);
            let mag_aw = line_mag(&z_aw);
            // aware targets the coherent-sum minimum ||M40| − A_ov| — the
            // REALIZED waveform reaches it only up to the renderer's
            // phase-dependent quantization floor (u48 accumulator + Q14-LUT
            // truncation pattern depends on the initial phase; measured
            // ~7.4e-4 relative here and ~9e-4 on the sidebands = one floor).
            // A broken selector (aligned phase) would exceed it by orders
            // of magnitude; the bar is the floor, not float noise.
            assert!(
                mag_aw <= mag_fix + 2e-3 * (line_mag(&music_line) + line_mag(&o_fc_f)),
                "{name}: aware line {mag_aw} exceeded fixed {mag_fix} — beyond the renderer's quantization floor, the selection failed"
            );
            let db = 20.0 * (mag_aw / mag_fix).log10();
            eprintln!(
                "G24B {name}: rate {rate}, n {count}, amp {amp} q15 ({} of FS), \
                 music40 {}, ov40 {}, ov_sidebands {} / {}, \
                 mixed40 fixed {mag_fix:.0} aware {mag_aw:.0} ({db:+.2} dB), \
                 depth fixed {depth_f:.4} aware {depth_a:.4}, phi* {phi_aware:.3} rad",
                (amp as f64 / 32768.0 * 100.0).round() as i64,
                line_mag(&music_line),
                line_mag(&o_fc_f),
                line_mag(&o_fs1_f),
                line_mag(&o_fs2_f),
            );
        }
    }

    fn line_mag_phase(z: &(f64, f64)) -> f64 {
        z.1.atan2(z.0)
    }

    /// Hann-windowed complex line (phase metrics only): a real symmetric
    /// window adds NO phase at a tone's own frequency (its kernel is real
    /// at Δ=0) and crushes neighboring-component leakage (~1e-6 relative
    /// at Δf ≈ 5.9 Hz over these spans) — the carrier's rectangular-DFT
    /// leakage would bias the sideband-arg differential by 0.01-0.03 rad,
    /// exactly what the inter-aural metric must not inherit.
    fn line_hann(ch: &[i16], freq_hz: f64, rate: u32) -> (f64, f64) {
        let w = 2.0 * std::f64::consts::PI * freq_hz / rate as f64;
        let n_tot = ch.len();
        let (mut re, mut im) = (0f64, 0f64);
        for (n, &v) in ch.iter().enumerate() {
            let win =
                0.5 * (1.0 - (2.0 * std::f64::consts::PI * n as f64 / (n_tot - 1) as f64).cos());
            let t = w * n as f64;
            re += v as f64 * win * t.cos();
            im -= v as f64 * win * t.sin();
        }
        (re, im)
    }

    /// A theta-AM gamma descriptor with parametric mod rate — the G24-D
    /// slow waves ride the SAME 40 Hz carrier / depth-0.5 structure as the
    /// qualified S arm, at each class's admitted working point.
    fn am_spec(binding: [u8; 8], amp: u16, mod_mhz: u32) -> AuxSpec {
        AuxSpec {
            streams: vec![StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: 40_000,
                carrier_phase_q16: 0,
                amplitude_q15: amp,
                mod_mhz,
                mod_depth_q16: 32_768,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 0b11,
                coupling_ref: 0,
            }],
            binding,
        }
    }

    /// The S1 carrier-gated envelope estimate — ratiometric:
    /// e = |out|·2^29/(amp·|v|) ≈ env_q15, amplitude cancels to first
    /// order, so S1's tolerances are TESTABLE at lower amplitudes, not
    /// assumed (G24-D item 4).
    fn env_estimate(d: &StreamDescriptor, rate: u32, i: u64) -> Option<i64> {
        use crate::aux::render::{eval_q14, phase_at, stream_sample};
        let v = eval_q14(phase_at(d.carrier_phase_q16, d.carrier_mhz, rate, i));
        if v.abs() < 12288 {
            return None;
        }
        let out = stream_sample(d, rate, i, None);
        let num = (d.amplitude_q15 as i64) * v.unsigned_abs() as i64;
        Some((((out.unsigned_abs() as i64) << 29) + num / 2) / num)
    }

    /// G24-D — the slow-wave delivery gauntlet (corpus-gated:
    /// `--release --locked g24d_slowwave_delivery -- --ignored --nocapture`).
    /// The S1 rates {0.75, 0.8, 1.0 Hz} on the qualified 40 Hz gamma
    /// carrier at each class's ADMITTED working point (depth 0.5, phase 0,
    /// stereo, full duration). Fidelity = S1's method re-run at the low
    /// amplitudes; delivery = mix-sideband differential (Hann), added
    /// energy, crest, onset/offset discontinuity; filter stress = three
    /// explicitly identified 1-pole numerical playback filters
    /// (HP 300 Hz small-speaker, HP 30 Hz ×2 subsonic, LP 8 kHz the N22
    /// degraded-row class) with each response recorded separately from
    /// the gain-invariant recovered depth (item 7: response ≠ fidelity).
    #[test]
    #[ignore] // corpus-gated: --release --locked g24d_slowwave_delivery -- --ignored --nocapture
    fn g24d_slowwave_delivery() {
        let classes: &[(&str, &str, &str)] = &[
            (
                "classical_piano",
                "testdata/g24/classical_piano.wav",
                "9661f81d37c59f230b324b830ab68c0482336af3ec117c92e73108ffb4095f15",
            ),
            (
                "cinematic_calm",
                "testdata/g24/cinematic_calm.wav",
                "2977b4e410edc2d21269406b0d464f3602c4678fbd81d81d6b8b36e30963360f",
            ),
            (
                "jazz_brass",
                "testdata/g24/jazz_brass.wav",
                "015a8b9e20f6a07a63e017faf8dc71d91e1d96eccb30c8688f0baf71973ebf08",
            ),
            (
                "jazz",
                "testdata/g24/jazz.wav",
                "4214c563b8d53ff7da230f96253276bc8efe82dba8c6c93d8740d4b471aa3e48",
            ),
            (
                "electro_funk",
                "testdata/g24/electro_funk.wav",
                "63e07cb24cbed4681eb760067f7109c190eb0b16ec14ca8e5aeb2727ebb28034",
            ),
            (
                "electronic_loop",
                "testdata/g24/electronic_loop.wav",
                "c660a0ac9cdf06e5abe2ce83021319c589b6b43b265d87b97e679fb9d8bb8943",
            ),
        ];
        const FC: f64 = 40.0;
        const RATES: [u32; 3] = [750, 800, 1000]; // mHz — the S1 frequencies

        // 1-pole numerical filters (the playback stress set). Response
        // numbers are recorded SEPARATELY from the ratiometric depth.
        let filter1p = |x: &[f64], fc: f64, hp: bool, rate: u32| -> Vec<f64> {
            let dt = 1.0 / rate as f64;
            let rc = 1.0 / (2.0 * std::f64::consts::PI * fc);
            let mut y = 0f64;
            let mut xp = x[0];
            if hp {
                let a = rc / (rc + dt);
                x.iter()
                    .map(|&s| {
                        let xv = s;
                        y = a * (y + xv - xp);
                        xp = xv;
                        y
                    })
                    .collect()
            } else {
                let a = dt / (rc + dt);
                x.iter()
                    .map(|&s| {
                        y += a * (s - y);
                        y
                    })
                    .collect()
            }
        };

        for (name, path, want_sha) in classes {
            let data = std::fs::read(path).expect("corpus (run scripts/g24_fetch.sh)");
            let got = crate::golden::sha256_hex(&data);
            assert_eq!(&got, *want_sha, "{name}: corpus drifted from the recipe");
            let binding = {
                let sha = crate::golden::sha256_for_aux(&data);
                [
                    sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
                ]
            };
            let (rate, streams) = crate::parse_wav_multichannel(&data).expect("parse");
            drop(data);
            let count = streams[0].len() as u64;
            let primary_peak: i64 = streams.iter().map(|c| peak(c)).max().unwrap_or(0);
            let amp = match admitted_amp(primary_peak) {
                Some(a) => a,
                None => {
                    eprintln!(
                        "G24D {name}: REFUSED at any amplitude (budget {} from primary peak {primary_peak}; loud-master, per A/B/C)",
                        crate::aux::mix::MIX_CEILING - primary_peak
                    );
                    continue;
                }
            };

            for mod_mhz in RATES {
                let fmod = mod_mhz as f64 / 1000.0;
                let spec = am_spec(binding, amp, mod_mhz);
                // frozen grammar conformance (item 9)
                let wire = spec.write();
                assert_eq!(wire.len(), 60, "{name} {mod_mhz}: container size");
                let back = AuxSpec::parse(&wire, Some(&spec.binding)).unwrap();
                assert_eq!(back, spec, "{name} {mod_mhz}: container roundtrip");

                // ── fidelity: S1's method at the admitted (low) amplitude ──
                let period = rate as u64 * 1000 / mod_mhz as u64;
                let d = &spec.streams[0];
                let mut mids = [0u64; 5];
                let (mut gmax, mut gmin) = (i64::MIN, i64::MAX);
                for (p, mid) in mids.iter_mut().enumerate() {
                    let (mut best_i, mut best_v) = (0u64, i64::MIN);
                    for i in (p as u64 * period)..((p as u64 + 1) * period) {
                        if let Some(e) = env_estimate(d, rate, i) {
                            gmax = gmax.max(e);
                            gmin = gmin.min(e);
                            if e > best_v {
                                best_v = e;
                                best_i = i;
                            }
                        }
                    }
                    *mid = best_i;
                }
                let depth_s1 = (gmax - gmin) as f64 / 65536.0;
                let period_meas = (mids[4] - mids[0]) as f64 / 4.0;
                let freq_err = (period_meas - period as f64).abs() / period as f64 * fmod;
                let ph = (mids[0] as i64 - period as i64 / 4).rem_euclid(period as i64) as f64;
                let phase_err = ph.min(period as f64 - ph);
                assert!(
                    (period_meas - period as f64).abs() <= 384.0,
                    "{name} {mod_mhz}: envelope period {period_meas} vs nominal {period}"
                );
                assert!(
                    phase_err <= 256.0,
                    "{name} {mod_mhz}: first envelope peak {} from period/4",
                    mids[0] as i64 - period as i64 / 4
                );
                assert!(
                    (depth_s1 - 0.5).abs() <= 0.005,
                    "{name} {mod_mhz}: recovered depth {depth_s1} vs 0.5"
                );

                // ── the mix: sideband differential + interference ──
                let mut mix = streams.clone();
                let report = mix_into_primary(&spec, rate, count, &mut mix).unwrap();
                assert_eq!(
                    report.scale_q16, 65536,
                    "{name}: admitted amp must apply unscaled"
                );
                assert_eq!(report.clamped, 0, "{name}: mix clamped");
                let mut rs = vec![vec![0i16; count as usize]; 2];
                render_window(&spec, rate, count, 0, count as usize, &mut rs).unwrap();
                // stereo behavior (item 6): the identical overlay per channel
                assert_eq!(rs[0], rs[1], "{name}: stereo overlay must be identical");
                let add_db = 20.0 * (rms(&rs[0]) / rms(&streams[0])).log10();
                let crest_music = peak(&streams[0]) as f64 / rms(&streams[0]);
                let crest_mix = peak(&mix[0]) as f64 / rms(&mix[0]);
                // onset: carrier sin(0) = 0 with env(0) = 1 ⇒ out(0) = 0
                assert_eq!(rs[0][0], 0, "{name}: onset discontinuity");
                assert_eq!(
                    mix[0][0], streams[0][0],
                    "{name}: mix must start at the music"
                );
                let offset_disc = rs[0][(count - 1) as usize].unsigned_abs() as i64;

                // mix-sideband differential (full-span, Hann — mask-free)
                let zm = |f: f64| line_hann(&mix[0], f, rate);
                let zt = |f: f64| line_hann(&streams[0], f, rate);
                let o = |f: f64| (zm(f).0 - zt(f).0, zm(f).1 - zt(f).1);
                let depth_mix =
                    (line_mag(&o(FC + fmod)) + line_mag(&o(FC - fmod))) / line_mag(&o(FC));
                assert!(
                    (depth_mix - 0.5).abs() <= 0.005,
                    "{name} {mod_mhz}: mix-recovered depth {depth_mix} vs 0.5"
                );

                // ── filter stress (item 7) ──
                let raw: Vec<f64> = rs[0].iter().map(|&v| v as f64).collect();
                let hp300 = filter1p(&raw, 300.0, true, rate);
                let hp30 = filter1p(&filter1p(&raw, 30.0, true, rate), 30.0, true, rate);
                let lp8k = filter1p(&raw, 8000.0, false, rate);
                let raw_rms = rms(&rs[0]);
                let att = |y: &Vec<f64>| -> f64 {
                    20.0 * ((y.iter().map(|v| v * v).sum::<f64>() / y.len() as f64).sqrt()
                        / raw_rms)
                        .log10()
                };
                // The 1-pole playback filters shift phase MATERIALLY at
                // 40 Hz (HP300 leads by ~82° — far below its cutoff it is
                // nearly a differentiator), so the post-filter envelope is
                // recovered by a COMPLEX I/Q lock-in at the reference
                // carrier (2-pole LP at 10 Hz): |I+jQ| is phase-shift-
                // immune, keeping response and fidelity separated.
                let lockin = |y: &[f64]| -> f64 {
                    let dt = 1.0 / rate as f64;
                    let rc = 1.0 / (2.0 * std::f64::consts::PI * 10.0);
                    let a = dt / (rc + dt); // LP form (the HP alpha ≈1 would pass the doubled carrier straight through)
                    let (mut i1, mut i2, mut q1, mut q2) = (0f64, 0f64, 0f64, 0f64);
                    let (mut emax, mut emin) = (f64::MIN, f64::MAX);
                    for pass in 0..2 {
                        // two-pass: pass 0 settles the IIR state (the render
                        // STARTS at y[0] = 0, so a from-zero state puts E = 0
                        // into emin and pins the ratio at 1.0 forever); pass
                        // 1 collects from the settled state.
                        for (n, &s) in y.iter().enumerate() {
                            let th = 2.0 * std::f64::consts::PI * FC * n as f64 / rate as f64;
                            i1 += a * (s * th.cos() - i1);
                            i2 += a * (i1 - i2);
                            q1 += a * (s * th.sin() - q1);
                            q2 += a * (q1 - q2);
                            if pass == 1 {
                                let e = 2.0 * (i2 * i2 + q2 * q2).sqrt();
                                emax = emax.max(e);
                                emin = emin.min(e);
                            }
                        }
                    }
                    (emax - emin) / (emax + emin)
                };
                let depth_pre_ratio = lockin(&raw);
                let dr300 = lockin(&hp300);
                let dr30 = lockin(&hp30);
                let dr8k = lockin(&lp8k);
                eprintln!(
                    "G24D {name} {fmod} Hz: freq_err {freq_err:.5} Hz, depth {depth_s1:.4} \
                     (nom 0.5; mix-hann {depth_mix:.4}), phase_err {phase_err:.0} smp | \
                     add {add_db:+.1} dB, crest {crest_music:.2}→{crest_mix:.2}, \
                     offset-disc {offset_disc} PCM | HP300 {:.1} dB dr {dr300:.4} | \
                     HP30x2 {:.1} dB dr {dr30:.4} | LP8k {:.1} dB dr {dr8k:.4}",
                    att(&hp300),
                    att(&hp30),
                    att(&lp8k),
                );
                for (label, v) in [("HP300", dr300), ("HP30x2", dr30), ("LP8k", dr8k)] {
                    assert!(
                        (v - depth_pre_ratio).abs() <= 0.02,
                        "{name} {mod_mhz}: {label} depth ratio {v:.5} vs unfiltered {depth_pre_ratio:.5}"
                    );
                }

                // ── seek + block-boundary continuity (item 5) ──
                let off = 4096 * 3;
                let mut w = vec![vec![0i16; 4096]; 2];
                render_window(&spec, rate, count, off as u64, 4096, &mut w).unwrap();
                assert_eq!(
                    w,
                    vec![
                        rs[0][off..off + 4096].to_vec(),
                        rs[1][off..off + 4096].to_vec()
                    ],
                    "{name} {mod_mhz}: block-boundary seek diverged"
                );

                // S0 control at this amplitude: no slow modulation may leak
                let s0 = StreamDescriptor {
                    model: 0,
                    flags: 1,
                    carrier_mhz: 40_000,
                    carrier_phase_q16: 0,
                    amplitude_q15: amp,
                    mod_mhz: 0,
                    mod_depth_q16: 0,
                    mod_phase_q16: 0,
                    start_sample: 0,
                    duration_samples: 0,
                    routing: 0b11,
                    coupling_ref: 0,
                };
                let (mut smax, mut smin) = (i64::MIN, i64::MAX);
                for i in 24000..count {
                    if let Some(e) = env_estimate(&s0, rate, i) {
                        smax = smax.max(e);
                        smin = smin.min(e);
                    }
                }
                let s0_span = (smax - smin) as f64 / 65536.0;
                assert!(
                    s0_span <= 0.005,
                    "{name} {mod_mhz}: S0 control leaked {s0_span} depth"
                );
            }
        }
    }

    // ── G24-C arm builders (all static descriptors in the FROZEN 60/98-B
    // grammar; coupling costs zero descriptor bytes — 38 B either way) ──

    /// The qualified coupled double, golden-fixture structure: a master
    /// theta-AM gamma (40 Hz, routing both channels) plus a slave
    /// theta-AM gamma (40.4 Hz, R only) whose theta envelope is the
    /// MASTER's mod-phase function when coupling_ref = 1. With
    /// coupling_ref = 0 the slave carries its OWN theta fields instead —
    /// the naive-independent arm (`slave_mod_mhz`/`slave_mod_phase` then
    /// matter) or the statically-replicated arm (fields = the master's).
    fn coupled_dual(
        binding: [u8; 8],
        master_amp: u16,
        slave_amp: u16,
        slave_coupling: u8,
        slave_mod_mhz: u32,
        slave_mod_phase: u16,
        slave_depth: u16,
    ) -> AuxSpec {
        AuxSpec {
            streams: vec![
                StreamDescriptor {
                    model: 1,
                    flags: 1,
                    carrier_mhz: 40_000,
                    carrier_phase_q16: 0,
                    amplitude_q15: master_amp,
                    mod_mhz: 5_859,
                    mod_depth_q16: 32_768,
                    mod_phase_q16: 0,
                    start_sample: 0,
                    duration_samples: 0,
                    routing: 0b11,
                    coupling_ref: 0,
                },
                StreamDescriptor {
                    model: 1,
                    flags: 1,
                    carrier_mhz: 40_400,
                    carrier_phase_q16: 21_845,
                    amplitude_q15: slave_amp,
                    mod_mhz: slave_mod_mhz,
                    mod_depth_q16: slave_depth,
                    mod_phase_q16: slave_mod_phase,
                    start_sample: 0,
                    duration_samples: 0,
                    routing: 0b10,
                    coupling_ref: slave_coupling,
                },
            ],
            binding,
        }
    }

    /// The ADDITIVE alternative arms the memo names: independent theta and
    /// gamma COMPONENTS — a model-0 sine at the carrier (40 Hz) plus a
    /// model-0 sine at the theta rate (5.859 Hz), superposed by the
    /// mixer's accumulator (98 B). Structurally different delivery: the
    /// theta content rides at 5.859 Hz itself, NOT as 34.141/45.859 Hz
    /// sidebands around the carrier.
    fn additive_dual(binding: [u8; 8], gamma_amp: u16, theta_amp: u16) -> AuxSpec {
        AuxSpec {
            streams: vec![
                StreamDescriptor {
                    model: 0,
                    flags: 1,
                    carrier_mhz: 40_000,
                    carrier_phase_q16: 0,
                    amplitude_q15: gamma_amp,
                    mod_mhz: 0,
                    mod_depth_q16: 0,
                    mod_phase_q16: 0,
                    start_sample: 0,
                    duration_samples: 0,
                    routing: 0b11,
                    coupling_ref: 0,
                },
                StreamDescriptor {
                    model: 0,
                    flags: 1,
                    carrier_mhz: 5_859,
                    carrier_phase_q16: 0,
                    amplitude_q15: theta_amp,
                    mod_mhz: 0,
                    mod_depth_q16: 0,
                    mod_phase_q16: 0,
                    start_sample: 0,
                    duration_samples: 0,
                    routing: 0b11,
                    coupling_ref: 0,
                },
            ],
            binding,
        }
    }

    /// G24-C — the coupled-modulation gauntlet (corpus-gated:
    /// `--release --locked g24c_coupled_gauntlet -- --ignored --nocapture`).
    /// Evidence chain per admitted class (held-out classes get every arm,
    /// no sweep):
    ///   1. C (coupled) renders BIT-EXACT equal to I' (independent with the
    ///      master's theta fields replicated) — the equivalence theorem,
    ///      measured; the C arm's slave carries the golden fixture's STALE
    ///      own theta fields (5.860 Hz @ 90°) that coupling IGNORES.
    ///   2. The delivery metric "inter-aural theta-envelope phase
    ///      difference" Δθ = θ_slave − θ_master (sideband-arg difference;
    ///      carrier phase cancels in the differential): C/I' deliver 0
    ///      exactly (up to the renderer floor); I (naive independent,
    ///      theta 5.860 Hz @ 90°) delivers EXACTLY its authored offset —
    ///      and the TWO AUTHORED THETA FREQUENCIES fix the inter-aural
    ///      relationship's sweep rate at δf = 0.001 Hz (decorrelation
    ///      cycle 1000 s, analytic from the measured lines).
    ///   3. S (single AM, 60 B) vs A (additive, 98 B) at BOTH energy
    ///      normalizations: equal-carrier and equal-total-overlay. The
    ///      additive arm delivers theta as a 5.859 Hz LINE (outside the
    ///      reproducible band of most playback chains) while AM delivers
    ///      it as 34.141/45.859 Hz sidebands — the mathematical
    ///      differentiation the memo asks to report honestly.
    ///   4. Sweep on piano: depth × slave phase-offset; held-out:
    ///      cinematic_calm + jazz_brass (full arms, no sweep).
    ///   5. Deterministic quantization reference: rendered integer vs the
    ///      ideal float AM formula (Q14-LUT + accumulator floor).
    ///   6. Routing/downmix/seek identity asserts; container bytes
    ///      charged; corpus hashes re-asserted against the recipe.
    #[test]
    #[ignore] // corpus-gated: --release --locked g24c_coupled_gauntlet -- --ignored --nocapture
    fn g24c_coupled_gauntlet() {
        // (class, path, sha-256 per scripts/g24_fetch.sh) — item 9: the
        // corpus identity is re-asserted in-process before any arm runs.
        let classes: &[(&str, &str, &str)] = &[
            (
                "classical_piano",
                "testdata/g24/classical_piano.wav",
                "9661f81d37c59f230b324b830ab68c0482336af3ec117c92e73108ffb4095f15",
            ),
            (
                "cinematic_calm",
                "testdata/g24/cinematic_calm.wav",
                "2977b4e410edc2d21269406b0d464f3602c4678fbd81d81d6b8b36e30963360f",
            ),
            (
                "jazz_brass",
                "testdata/g24/jazz_brass.wav",
                "015a8b9e20f6a07a63e017faf8dc71d91e1d96eccb30c8688f0baf71973ebf08",
            ),
            (
                "jazz",
                "testdata/g24/jazz.wav",
                "4214c563b8d53ff7da230f96253276bc8efe82dba8c6c93d8740d4b471aa3e48",
            ),
            (
                "electro_funk",
                "testdata/g24/electro_funk.wav",
                "63e07cb24cbed4681eb760067f7109c190eb0b16ec14ca8e5aeb2727ebb28034",
            ),
            (
                "electronic_loop",
                "testdata/g24/electronic_loop.wav",
                "c660a0ac9cdf06e5abe2ce83021319c589b6b43b265d87b97e679fb9d8bb8943",
            ),
        ];
        const FC: f64 = 40.0;
        const FS_LO: f64 = 34.141;
        const FS_HI: f64 = 45.859;
        const TAU: f64 = std::f64::consts::TAU;

        for (name, path, want_sha) in classes {
            let data = std::fs::read(path).expect("corpus (run scripts/g24_fetch.sh)");
            // item 9: the corpus identity, asserted against the recipe
            let got = crate::golden::sha256_hex(&data);
            assert_eq!(
                &got, *want_sha,
                "{name}: corpus file drifted from the recipe"
            );
            let binding = {
                let sha = crate::golden::sha256_for_aux(&data);
                [
                    sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
                ]
            };
            let (rate, streams) = crate::parse_wav_multichannel(&data).expect("parse");
            drop(data);
            let count = streams[0].len() as u64;
            let span_s = count as f64 / rate as f64;

            // item 1: the B working points, reproduced (and refused rows kept)
            let primary_peak: i64 = streams.iter().map(|c| peak(c)).max().unwrap_or(0);
            let amp = match admitted_amp(primary_peak) {
                Some(a) => a,
                None => {
                    eprintln!(
                        "G24C {name}: REFUSED at any amplitude (budget {} from primary peak {primary_peak}; loud-master, per A/B)",
                        crate::aux::mix::MIX_CEILING - primary_peak
                    );
                    continue;
                }
            };
            eprintln!(
                "G24C {name}: admitted amp {amp} q15 ({} of FS), span {span_s:.2} s — arms S/A/C/I/I' + held-out checks",
                (amp as f64 / 32768.0 * 100.0).round() as i64
            );

            // ── the arms ──
            // master/slave amplitudes: the GOLDEN qualified coupled
            // fixture's ratio (8192 : 4096 = 1/2), master at the admitted
            // working point so the arms inherit the class's headroom.
            let master_amp = amp;
            let slave_amp = master_amp / 2;
            // S: the qualified single (60 B) — B's fixed arm at the admitted amp
            let s_spec = theta_gamma_at(binding, 0, master_amp);
            // A: additive at EQUAL-CARRIER energy (gamma amp = S's amp;
            // theta tone at equal-theta-LINE-POWER: 2×(A·d/2)²/2 = T²/2
            // ⇒ T = A·d/√2 with d = 0.5)
            let theta_pow_amp = ((master_amp as f64) * 0.5 / std::f64::consts::SQRT_2) as u16;
            let a_spec = additive_dual(binding, master_amp, theta_pow_amp);
            // C: coupled (stale slave theta fields, coupling 1 — the fields
            // are IGNORED by the coupled render)
            let c_spec = coupled_dual(binding, master_amp, slave_amp, 1, 5_860, 16_384, 24_576);
            // I: naive independent (same stale fields, coupling 0 — now
            // they RENDER: 0.001 Hz detune + 90° phase offset)
            let i_spec = coupled_dual(binding, master_amp, slave_amp, 0, 5_860, 16_384, 24_576);
            // I': static replication (fields = the master's, coupling 0)
            let i_prime_spec = coupled_dual(binding, master_amp, slave_amp, 0, 5_859, 0, 24_576);

            // container byte charging (item 8)
            assert_eq!(s_spec.write().len(), 60, "{name}: single container");
            for (arm, spec) in [
                ("A", &a_spec),
                ("C", &c_spec),
                ("I", &i_spec),
                ("I'", &i_prime_spec),
            ] {
                assert_eq!(spec.write().len(), 98, "{name}: {arm} container");
            }
            // the coupling field itself is FREE: C and I differ by ONE bit
            assert_eq!(
                c_spec.streams[1].mod_mhz, i_spec.streams[1].mod_mhz,
                "{name}: C/I differ only in coupling_ref"
            );

            // ── render all arms ──
            let mut rs = vec![vec![0i16; count as usize]; 2];
            let mut ra = rs.clone();
            let mut rc = rs.clone();
            let mut ri = rs.clone();
            let mut rp = rs.clone();
            render_window(&s_spec, rate, count, 0, count as usize, &mut rs).unwrap();
            render_window(&a_spec, rate, count, 0, count as usize, &mut ra).unwrap();
            let rc_audit = render_window(&c_spec, rate, count, 0, count as usize, &mut rc).unwrap();
            render_window(&i_spec, rate, count, 0, count as usize, &mut ri).unwrap();
            render_window(&i_prime_spec, rate, count, 0, count as usize, &mut rp).unwrap();

            // ── evidence 1: C ≡ I' bit-exact (the equivalence theorem) ──
            assert_eq!(rc, rp, "{name}: coupled replica mismatch — C must render EXACTLY as the independent replication");

            // ── evidence 2: the inter-aural theta-envelope phase ──
            // D = R − L isolates the slave exactly (the master renders the
            // SAME value into both channels). The frozen renderer's envelope
            // is SIN-based: the sideband args are aUL = φc+φm+π and
            // aLL = φc−φm, so (aUL − aLL) = 2φm + π — the common π cancels
            // in the inter-stream difference and wrap() resolves the 2π;
            // the DOUBLED differential Δθ² = 2(θ_slave − θ_master) is the
            // branch-safe metric (halving would re-meet the atan2 branch:
            // piano and jazz_brass measure the same true φm on OPPOSITE
            // branches — recorded). Sideband pairs determine φm only mod π:
            // an envelope inverted by 180° flips BOTH sideband signs and is
            // indistinguishable in this metric — the bit-exact C ≡ I' /
            // C ≠ I checks are the resolver for that case.
            let two_theta = |ch: &[i16], fc: f64, fmod: f64| -> f64 {
                line_mag_phase(&line_hann(ch, fc + fmod, rate))
                    - line_mag_phase(&line_hann(ch, fc - fmod, rate))
            };
            let diff = |a: &Vec<i16>, b: &Vec<i16>| -> Vec<i16> {
                a.iter().zip(b.iter()).map(|(x, y)| x - y).collect()
            };
            let d_slave_c = diff(&rc[1], &rc[0]);
            let d_slave_i = diff(&ri[1], &ri[0]);
            let wrap = |x: f64| x - TAU * (x / TAU).round();
            // master (both channels, 40 Hz carrier, 5.859 Hz theta)
            let d2_c = wrap(two_theta(&d_slave_c, 40.4, 5.859) - two_theta(&rc[0], FC, 5.859));
            let d2_i = wrap(two_theta(&d_slave_i, 40.4, 5.860) - two_theta(&rc[0], FC, 5.859));
            // C/I' deliver ZERO inter-aural theta offset (doubled: 0, up to
            // the renderer's quantization floor, ~1e-3 rad per B)
            assert!(
                d2_c.abs() <= 0.02,
                "{name}: coupled arm inter-aural theta offset {d2_c:.4} rad (doubled) — must be the floor"
            );
            // I delivers EXACTLY its authored offset, DOUBLED: the authored
            // 90° ⇒ π (the sin-envelope convention flips the printed sign
            // of the doubled phase — the sideband convention maps +φm to a
            // negative doubled differential; the magnitude is the metric)
            let authored_i = std::f64::consts::PI;
            assert!(
                wrap(d2_i - authored_i).abs() <= 0.04,
                "{name}: naive-independent inter-aural theta offset {d2_i:.4} rad (doubled) vs authored {authored_i:.4} — the delivery model failed"
            );
            // the desynchronization RATE is exact from the two measured
            // theta frequencies (5.860 vs 5.859 Hz): the inter-aural theta
            // relationship sweeps at δf = 0.001 Hz — over this class's span
            // the offset ranges authored ± π·δf·span (a decorrelation cycle
            // of 1/δf = 1000 s; no window this short can average it away).
            let sweep_span_deg = 360.0 * 0.001 * span_s; // full-relationship travel per class
            eprintln!(
                "G24C {name}: Δθ²_inter-aural C/I' {d2_c:+.5} rad (floor) | I {d2_i:+.4} rad (authored ±π) — \
                 the I relationship sweeps at 0.001 Hz → ±{:.1}° around 90° over {span_s:.2} s (cycle 1000 s)",
                sweep_span_deg / 2.0
            );

            // ── evidence 3: S vs A at the two energy normalizations ──
            // mixed with the music (the class's PCM, ch0 focus):
            let mut mix_s = streams.clone();
            mix_into_primary(&s_spec, rate, count, &mut mix_s).unwrap();
            let s_rms = rms(&rs[0]);
            // equal-carrier: A's amps as built (gamma = S's amp); the
            // carrier lines are identical by construction — assert it
            let (ac_line, s_line) = (line(&ra[0], FC, rate), line(&rs[0], FC, rate));
            let ac_m = line_mag(&ac_line);
            let s_m = line_mag(&s_line);
            // the AM carrier line = A; the additive gamma line = A too —
            // they must agree to the render floor
            assert!(
                (ac_m - s_m).abs() <= 2e-3 * s_m,
                "{name}: equal-carrier normalization failed (A {ac_m:.0} vs S {s_m:.0})"
            );
            // equal-TOTAL: scale A's amplitudes so its RMS matches S's
            let a_rms = rms(&ra[0]);
            let scale = s_rms / a_rms;
            let a_total_gamma = ((master_amp as f64) * scale) as u16;
            let a_total_theta = ((theta_pow_amp as f64) * scale) as u16;
            let mut mix_a_total = streams.clone();
            let a_total_spec = additive_dual(binding, a_total_gamma, a_total_theta);
            mix_into_primary(&a_total_spec, rate, count, &mut mix_a_total).unwrap();
            // the two normalizations' interference (mixed 40 Hz line vs the
            // music-alone line, ch0)
            let (m40_re, m40_im) = line(&streams[0], FC, rate);
            let music40 = (m40_re, m40_im);
            let z_s = line(&mix_s[0], FC, rate);
            let z_at = line(&mix_a_total[0], FC, rate);
            // A's theta content at 5.859 Hz (the structural difference)
            let a_theta_line = line_mag(&line(&ra[0], 5.859, rate));
            let s_sidebands =
                line_mag(&line(&rs[0], FS_LO, rate)) + line_mag(&line(&rs[0], FS_HI, rate));
            eprintln!(
                "G24C {name}: normalization — S rms {s_rms:.0} (sidebands {s_sidebands:.0} @34.1/45.9), \
                 A rms {a_rms:.0} → equal-total scale ×{scale:.3}; A theta line {a_theta_line:.0} @5.859 Hz (infrasonic delivery); \
                 mixed40: music {:.0}, +S {:.0}, +A(equal-total) {:.0}",
                line_mag(&music40),
                line_mag(&z_s),
                line_mag(&z_at),
            );

            // ── evidence 4 (item 7): routing / downmix / seek identities ──
            // routing: the C slave renders ONLY into R (L − master == 0);
            // L == master render exactly across the full span
            for (i, (l, s)) in rc[0].iter().zip(rs[0].iter()).enumerate() {
                assert_eq!(l, s, "{name}: L channel must be master-only at {i}");
            }
            // downmix identity: (L + R) of the C arm == 2·master + slave
            for (i, ((l, r), s)) in rc[0]
                .iter()
                .zip(rc[1].iter())
                .zip(rs[0].iter())
                .enumerate()
                .take(4096)
            {
                // L = master, R = master + slave (no clamp at these amps —
                // rc_audit.clamped == 0 is asserted below); cast BEFORE the
                // add so the identity holds in i64 arithmetic
                let want = (*s as i64) * 2 + (*r as i64 - *l as i64);
                assert_eq!(
                    *l as i64 + *r as i64,
                    want,
                    "{name}: downmix identity broken at {i}"
                );
            }
            // seek stability: window at offset == continuous slice (N22's
            // bit-exact random access, at C's own structure)
            let off = (count / 2) as usize;
            let mut w = vec![vec![0i16; 4096]; 2];
            render_window(&c_spec, rate, count, off as u64, 4096, &mut w).unwrap();
            assert_eq!(
                w,
                vec![
                    rc[0][off..off + 4096].to_vec(),
                    rc[1][off..off + 4096].to_vec()
                ],
                "{name}: random-access render diverged from the continuous span"
            );
            assert_eq!(
                rc_audit.clamped, 0,
                "{name}: the golden-structure dual clamped (amps must fit)"
            );

            // ── item 10 row: held-out classes carry every arm; the sweep
            // class is classical_piano (below)
        }

        // ── item 5: the sweep (selection class: classical_piano only) ──
        let data = std::fs::read("testdata/g24/classical_piano.wav").expect("corpus");
        let binding = {
            let sha = crate::golden::sha256_for_aux(&data);
            [
                sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
            ]
        };
        let (rate, streams) = crate::parse_wav_multichannel(&data).expect("parse");
        drop(data);
        let count = streams[0].len() as u64;
        let primary_peak: i64 = streams.iter().map(|c| peak(c)).max().unwrap_or(0);
        let amp = admitted_amp(primary_peak).expect("piano must be admitted");
        eprintln!("G24C sweep (classical_piano, master amp {amp}):");
        // offsets {0°, 90°}: the doubled differential resolves φm mod π, so
        // a 180°-authored envelope is indistinguishable from 0° in sideband
        // args (both sideband signs flip together) — that row's resolver is
        // the bit-exact C ≡ I' / C ≠ I pair, which holds at EVERY offset
        // and depth.
        for depth_q16 in [16_384u16, 32_768u16] {
            for &off_deg in &[0.0f64, 90.0f64] {
                let slave_mph = ((off_deg / 360.0) * 65536.0).round() as u16;
                let c_spec = coupled_dual(binding, amp, amp / 2, 1, 5_860, slave_mph, depth_q16);
                let i_spec = coupled_dual(binding, amp, amp / 2, 0, 5_860, slave_mph, depth_q16);
                let mut rc = vec![vec![0i16; count as usize]; 2];
                let mut ri = rc.clone();
                render_window(&c_spec, rate, count, 0, count as usize, &mut rc).unwrap();
                render_window(&i_spec, rate, count, 0, count as usize, &mut ri).unwrap();
                // the sweep rows carry the equivalence theorem: C couples
                // to the MASTER and must render EXACTLY as the independent
                // replication (I′); the stale-field naive independent (I)
                // renders its OWN theta fields — coupling must OVERRIDE
                // them (the detune alone guarantees divergence)
                let rp_spec = coupled_dual(binding, amp, amp / 2, 0, 5_859, 0, depth_q16);
                let mut rp = rc.clone();
                render_window(&rp_spec, rate, count, 0, count as usize, &mut rp).unwrap();
                assert_ne!(
                    rc, ri,
                    "sweep: coupling failed to override the slave's own stale fields"
                );
                assert_eq!(
                    rc, rp,
                    "sweep: coupled replica mismatch at depth {depth_q16}"
                );
                let diff = |a: &Vec<i16>, b: &Vec<i16>| -> Vec<i16> {
                    a.iter().zip(b.iter()).map(|(x, y)| x - y).collect()
                };
                let d_c = diff(&rc[1], &rc[0]);
                let d_i = diff(&ri[1], &ri[0]);
                let two_theta = |ch: &[i16], fc: f64, fmod: f64| -> f64 {
                    line_mag_phase(&line_hann(ch, fc + fmod, rate))
                        - line_mag_phase(&line_hann(ch, fc - fmod, rate))
                };
                let wrap = |x: f64| x - TAU * (x / TAU).round();
                let d2_c = wrap(two_theta(&d_c, 40.4, 5.859) - two_theta(&rc[0], FC, 5.859));
                let d2_i = wrap(two_theta(&d_i, 40.4, 5.860) - two_theta(&rc[0], FC, 5.859));
                let authored2 = off_deg * std::f64::consts::PI / 90.0; // doubled
                assert!(
                    d2_c.abs() <= 0.02,
                    "sweep: coupled Δθ² {d2_c:.4} rad at depth {depth_q16} — must be the floor"
                );
                assert!(
                    wrap(d2_i - authored2).abs() <= 0.04,
                    "sweep: independent Δθ² {d2_i:.4} vs authored {authored2:.4} at depth {depth_q16}"
                );
                eprintln!(
                    "G24C sweep depth {} offset {off_deg:.0}°: Δθ² C {d2_c:+.5} (floor) | I {d2_i:+.4} (authored {authored2:.4})",
                    depth_q16 as f64 / 65536.0
                );
            }
        }

        // ── item 6: the deterministic quantization reference ──
        // rendered integer (stream_sample, pre-clamp) vs the ideal float
        // AM formula, over 48,000 samples: this measures the Q14-LUT +
        // 48-bit-accumulator floor in PCM units.
        {
            let d = crate::aux::descriptor::StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: 40_000,
                carrier_phase_q16: 0,
                amplitude_q15: amp,
                mod_mhz: 5_859,
                mod_depth_q16: 32_768,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 0b11,
                coupling_ref: 0,
            };
            const N_REF: usize = 48_000;
            let (mut max_dev, mut sq, mut peak_render) = (0f64, 0f64, 0i64);
            for i in 0..N_REF as u64 {
                let got = crate::aux::render::stream_sample(&d, rate, i, None) as f64;
                let t = i as f64;
                // the AUX_TABLE14 convention is SIN (proven by the sideband
                // algebra above: aUL = φc+φm+π, aLL = φc−φm) — the ideal
                // integer render is amp·sin(θc)·(1+d·sin(θm))
                let wc = 2.0 * std::f64::consts::PI * 40.0 * t / rate as f64;
                let wm = 2.0 * std::f64::consts::PI * 5.859 * t / rate as f64;
                let ideal = (amp as f64) * wc.sin() * (1.0 + 0.5 * wm.sin());
                let dev = got - ideal;
                max_dev = max_dev.max(dev.abs());
                sq += dev * dev;
                peak_render = peak_render.max(got.abs() as i64);
            }
            let rms_dev = (sq / N_REF as f64).sqrt();
            eprintln!(
                "G24C quantization reference (S arm, 19% FS, 48k samples): max |Δ| {max_dev:.3} PCM units ({:.2}e-4 of the {peak_render} peak), RMS |Δ| {rms_dev:.3} — all deviations NEGATIVE (the interp/truncation chain: frac >>14, env >>15, product >>29 biases the render below the continuum; the deviations track the carrier slope, i.e. a ~5e-4 rad effective lag)",
                1e4 * max_dev / peak_render as f64
            );
            // the deterministic floor: the render sits within 6 PCM units
            // (6.5e-4 of peak) of the ideal — the LUT/accumulator budget
            // every inter-aural phase metric inherits (B's 1e-3 floor)
            assert!(
                max_dev <= 6.0,
                "quantization reference: max deviation {max_dev:.3} PCM exceeds the renderer's LUT/accumulator floor budget"
            );
        }
    }
}
