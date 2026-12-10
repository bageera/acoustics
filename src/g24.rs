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
}
