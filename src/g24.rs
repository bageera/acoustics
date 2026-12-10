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
}
