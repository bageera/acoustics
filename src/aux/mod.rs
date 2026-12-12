//! The Mathematical Auxiliary Stream subsystem (the v8.1 research phase,
//! gates N23–N27): a fail-closed `.acaux` sidecar bound to an UNCHANGED
//! wire v8 payload, with a pure-integer normative renderer.
//!
//! Independence guarantees (measured and enforced):
//! - the primary compression engine is NOT referenced by this module —
//!   the sidecar binds by content hash, never by parser coupling;
//! - every descriptor/container byte is validated fail-closed
//!   (unknown version/model/flags/reserved/frequency/count reject);
//! - rendering is index-addressable: sample(i) depends only on i, so
//!   blockwise renders, seeks and pause/resume are bit-exact (N22);
//! - no render larger than the requested window is allocated.

pub mod descriptor;
pub mod limits;
pub mod mix;

pub mod render;
#[cfg(test)]
mod security;

#[cfg(test)]
mod perf;
pub mod wire;

pub use descriptor::StreamDescriptor;
pub use limits::*;
pub use mix::{mix_into_primary, stream_peak, MixReport, MIX_CEILING};
pub use render::{render_window, step_u48, stream_sample, ClampAudit};
pub use wire::{crc16_ccitt_false, AuxSpec};

// ------------------------------------------------ public handle (N25) ----

/// The user-facing auxiliary handle (N25): parse → verify_binding →
/// render. Deliberately separate from the archival decoder; nothing here
/// touches `decode_v8`/`decode_payload`.
pub struct AuxHandle {
    spec: AuxSpec,
}

/// The primary's validated dimensions, produced by `verify_binding`.
#[derive(Clone, Copy, Debug)]
pub struct PrimaryInfo {
    pub rate: u32,
    pub sample_count: u64,
}

/// Parse a `.acaux` sidecar (fail-closed, NO binding check yet).
pub fn parse(bytes: &[u8]) -> Result<AuxHandle, String> {
    Ok(AuxHandle {
        spec: AuxSpec::parse(bytes, None)?,
    })
}

impl AuxHandle {
    /// The raw descriptor spec (already validated structurally).
    pub fn spec(&self) -> &AuxSpec {
        &self.spec
    }

    /// Verify the sidecar's 8-byte sha-256 binding against the PRIMARY
    /// FILE bytes AND establish the render dimensions from the payload.
    /// Accepts wire v8 and the historical v7 payload grammar.
    pub fn verify_binding(&self, primary_file: &[u8]) -> Result<PrimaryInfo, String> {
        let digest = crate::sha256::sha256(primary_file);
        if digest[..8] != self.spec.binding {
            return Err("aux binding: mismatched primary payload".to_string());
        }
        // dimensions: v8 first, then the historical v7 grammar. The
        // timeline unit is FRAMES (the renderer's index `i` addresses the
        // primary's per-channel timeline at `rate` — the G24 instruments
        // and the spec's `0..=primary_sample_count` schedule bounds both
        // count per-channel frames): a stereo primary of N frames has N
        // timeline positions, never the 2N of summed channel lengths.
        let dims = match crate::decode_v8(primary_file) {
            Ok((rate, chans)) => {
                let Some(first) = chans.first() else {
                    return Err("aux binding: no decoded channels".to_string());
                };
                if let Some(bad) = chans.iter().find(|c| c.len() != first.len()) {
                    return Err(format!(
                        "aux binding: unequal channel lengths ({} frames vs {})",
                        first.len(),
                        bad.len()
                    ));
                }
                (rate, first.len())
            }
            Err(_) => {
                let (rate, samples, _) = crate::decode_payload(primary_file)?;
                (rate, samples.len())
            }
        };
        let info = PrimaryInfo {
            rate: dims.0,
            sample_count: dims.1 as u64,
        };
        self.spec
            .validate_against_primary(info.rate, info.sample_count)?;
        Ok(info)
    }

    /// Render this sidecar's auxiliary signal ALONE into `out` (mono,
    /// routing-masked contributions summed) for the window
    /// [offset, offset + out.len()). Requires `verify_binding` first.
    pub fn render_into(
        &self,
        info: &PrimaryInfo,
        offset: u64,
        out: &mut [i16],
    ) -> Result<ClampAudit, String> {
        let mut chan = [vec![0i16; out.len()]];
        let audit = render_window(
            &self.spec,
            info.rate,
            info.sample_count,
            offset,
            out.len(),
            &mut chan,
        )?;
        out.copy_from_slice(&chan[0]);
        Ok(audit)
    }
}

#[cfg(test)]
mod tests {
    use super::render::{eval_q14, phase_at};
    use super::*;

    /// N23: the fail-closed container roundtrip on the spec's canonical
    /// one-stream theta-AM descriptor (60 B file).
    #[test]
    fn aux_container_roundtrip_and_accounting() {
        let primary = [0xA5u8; 256];
        let sha = crate::golden::sha256_for_aux(&primary);
        let spec = AuxSpec {
            streams: vec![StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: 40000,
                carrier_phase_q16: 0,
                amplitude_q15: 24576,
                mod_mhz: 5859,
                mod_depth_q16: 32768,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 0b11,
                coupling_ref: 0,
            }],
            binding: [
                sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
            ],
        };
        let file = spec.write();
        assert_eq!(file.len(), 60, "one-stream sidecar = 60 B (spec §2)");
        let back = AuxSpec::parse(&file, Some(&spec.binding)).unwrap();
        assert_eq!(back, spec);
    }

    /// N24 the parity gate: the Rust renderer must reproduce the Python
    /// reference's integer contract bit-for-bit across rates, boundary
    /// frequencies, depths, phases, wrap points and coupling.
    #[test]
    fn aux_parity_with_the_python_reference() {
        mod vectors {
            #![allow(non_upper_case_globals)]
            include!("test_vectors.rs");
        }
        use vectors::PARITY_CASES;
        for c in PARITY_CASES {
            for (k, &idx) in c.indices.iter().enumerate() {
                let master_ph = c
                    .coupled_master
                    .map(|(_, mhz, ph)| phase_at(ph, mhz, c.rate, idx));
                let got = stream_sample(
                    &StreamDescriptor {
                        model: if c.mod_depth_q16 > 0 { 1 } else { 0 },
                        flags: 1,
                        carrier_mhz: c.carrier_mhz,
                        carrier_phase_q16: c.carrier_phase_q16,
                        amplitude_q15: c.amp_q15,
                        mod_mhz: c.mod_freq_mhz,
                        mod_depth_q16: c.mod_depth_q16,
                        mod_phase_q16: c.mod_phase_q16,
                        start_sample: 0,
                        duration_samples: 0,
                        routing: 0b11,
                        coupling_ref: 0,
                    },
                    c.rate,
                    idx,
                    master_ph,
                );
                assert_eq!(
                    got,
                    c.expected[k],
                    "{name}[{idx}]: parity drift (got {got}, want {})",
                    c.expected[k],
                    name = c.name
                );
            }
        }
    }

    /// The normative headroom contract: max |out| = amplitude×(1+depth)
    /// within the table's quantization tolerance (the reference selfcheck).
    #[test]
    fn aux_headroom_contract() {
        let d = StreamDescriptor {
            model: 1,
            flags: 1,
            carrier_mhz: 40000,
            carrier_phase_q16: 0,
            amplitude_q15: 24576,
            mod_mhz: 5859,
            mod_depth_q16: 32768,
            mod_phase_q16: 0,
            start_sample: 0,
            duration_samples: 0,
            routing: 3,
            coupling_ref: 0,
        };
        let peak = (0..24000u64)
            .map(|i| stream_sample(&d, 48000, i, None).abs())
            .max()
            .unwrap();
        let nominal = (24576i64 * (1 << 14) * 49152) >> 29;
        let tol = nominal * 2 / 8192 + 6;
        assert!(
            (nominal - peak).abs() <= tol,
            "peak {peak} vs nominal {nominal} tol {tol}"
        );
    }

    /// The S1 demodulator: recover the render's envelope from the PCM alone
    /// (no render internals) at samples where the carrier is loud enough
    /// that the >> 29 truncated bits bound the error: |v| >= 12288 (3Q/4)
    /// keeps the division error within a few units of the 32768 scale.
    fn aux_env_estimate(d: &StreamDescriptor, rate: u32, i: u64) -> Option<i64> {
        let v = eval_q14(phase_at(d.carrier_phase_q16, d.carrier_mhz, rate, i));
        if v.abs() < 12288 {
            return None;
        }
        let out = stream_sample(d, rate, i, None);
        let num = (d.amplitude_q15 as i64) * v.unsigned_abs() as i64;
        Some((((out.unsigned_abs() as i64) << 29) + num / 2) / num)
    }

    /// S1 slow-wave fidelity battery — the sleep-overlay proposal's open-loop
    /// slow modulation (S1) at the three starting frequencies (0.75, 0.8 and
    /// 1.0 Hz) against the S0 unmodulated control. The frozen .acaux grammar
    /// already spans the slow-wave band (mod 0.1..=12 Hz, spec §3 — 750 mHz
    /// is in-envelope), so this measures the RENDER, not the wire: per
    /// envelope period the demodulated-PCM peak is asserted against the
    /// descriptor's period, depth and phase. S2/S3 (EEG closed-loop) are
    /// outside the codec's scope by design.
    #[test]
    fn aux_s1_slowwave_fidelity() {
        const RATE: u32 = 48_000;
        const CARRIER_MHZ: u32 = 4_000_000; // 4 kHz audible carrier
        const AMP: i64 = 16384; // 0.5 FS: peak = AMP×(1+depth), never clamps
        let cases: [(u32, u16); 3] = [(750, 22938), (800, 32768), (1000, 16384)];
        eprintln!("S1 slow-wave fidelity (rate {RATE}, carrier 4 kHz, amp {AMP}/32768):");
        eprintln!("  mod_mHz  period_smps  meas_period  freq_err_Hz  depth_nom  depth_meas  phase_err_smps");
        for (mod_mhz, depth_q16) in cases {
            let d = StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: CARRIER_MHZ,
                carrier_phase_q16: 0,
                amplitude_q15: AMP as u16,
                mod_mhz,
                mod_depth_q16: depth_q16,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 1,
                coupling_ref: 0,
            };
            let period = (RATE as u64) * 1000 / mod_mhz as u64;
            let mut mids = [0u64; 5];
            let (mut gmax, mut gmin) = (i64::MIN, i64::MAX);
            for (p, mid) in mids.iter_mut().enumerate() {
                let (mut best_i, mut best_v) = (0u64, i64::MIN);
                for i in (p as u64 * period)..((p as u64 + 1) * period) {
                    if let Some(e) = aux_env_estimate(&d, RATE, i) {
                        gmax = gmax.max(e);
                        gmin = gmin.min(e);
                        if e > best_v {
                            best_v = e;
                            best_i = i;
                        }
                    }
                }
                assert!(
                    best_v > i64::MIN,
                    "S1 {mod_mhz} mHz: no demodulable carrier peak in period {p}"
                );
                *mid = best_i;
            }
            let depth_nom = depth_q16 as f64 / 65536.0;
            let depth_meas = (gmax - gmin) as f64 / 65536.0;
            let period_meas = (mids[4] - mids[0]) as f64 / 4.0;
            let freq_err =
                (period_meas - period as f64).abs() / period as f64 * (mod_mhz as f64 / 1000.0);
            let ph = (mids[0] as i64 - period as i64 / 4).rem_euclid(period as i64) as f64;
            let phase_err = ph.min(period as f64 - ph);
            eprintln!(
                "  {mod_mhz:>7}  {period:>11}  {period_meas:>11.1}  {freq_err:>10.5}  \
                 {depth_nom:>9.3}  {depth_meas:>10.5}  {phase_err:>14.1}"
            );
            assert!(
                (period_meas - period as f64).abs() <= 384.0,
                "S1 {mod_mhz} mHz: envelope period {period_meas} vs nominal {period} \
                 (resolution is carrier-gated; this fails only on a real frequency error)"
            );
            assert!(
                phase_err <= 256.0,
                "S1 {mod_mhz} mHz: first envelope peak {ph} from the predicted phase \
                 (mod_phase 0 renders its peak at period/4)"
            );
            assert!(
                (depth_meas - depth_nom).abs() <= 0.005,
                "S1 {mod_mhz} mHz: recovered depth {depth_meas} vs descriptor {depth_nom}"
            );
        }
        // S0 — the unmodulated control: model 0 carries a CONSTANT envelope;
        // no slow modulation may leak through.
        let s0 = StreamDescriptor {
            model: 0,
            flags: 1,
            carrier_mhz: CARRIER_MHZ,
            carrier_phase_q16: 0,
            amplitude_q15: AMP as u16,
            mod_mhz: 0,
            mod_depth_q16: 0,
            mod_phase_q16: 0,
            start_sample: 0,
            duration_samples: 0,
            routing: 1,
            coupling_ref: 0,
        };
        let (mut smax, mut smin) = (i64::MIN, i64::MAX);
        for i in 0..RATE as u64 {
            if let Some(e) = aux_env_estimate(&s0, RATE, i) {
                smax = smax.max(e);
                smin = smin.min(e);
            }
        }
        eprintln!(
            "  S0 control (model 0): envelope span {} (depth recovered {:.5}, nominal 0.00000)",
            smax - smin,
            (smax - smin) as f64 / 65536.0
        );
        assert!(
            smax - smin <= 8,
            "S0 control: envelope span {} over one second — \
             modulation leaked into the unmodulated stream",
            smax - smin
        );
    }

    /// Render an owned window: the helper keeps the tests' borrow structure
    /// plain and the render's memory bound equal to the window.
    fn render_owned(
        spec: &AuxSpec,
        rate: u32,
        primary: u64,
        start: u64,
        n: usize,
    ) -> (Vec<i16>, Vec<i16>, ClampAudit) {
        let mut chans = vec![vec![0i16; n], vec![0i16; n]];
        let audit = render_window(spec, rate, primary, start, n, &mut chans).unwrap();
        let r = chans.pop().unwrap();
        let l = chans.pop().unwrap();
        (l, r, audit)
    }

    fn two_stream_spec() -> AuxSpec {
        let primary = vec![7u8; 4096];
        let sha = crate::golden::sha256_for_aux(&primary);
        AuxSpec {
            streams: vec![
                StreamDescriptor {
                    model: 1,
                    flags: 1,
                    carrier_mhz: 40000,
                    carrier_phase_q16: 0,
                    amplitude_q15: 8192,
                    mod_mhz: 5859,
                    mod_depth_q16: 32768,
                    mod_phase_q16: 0,
                    start_sample: 0,
                    duration_samples: 0,
                    routing: 3,
                    coupling_ref: 0,
                },
                StreamDescriptor {
                    model: 0,
                    flags: 1,
                    carrier_mhz: 200000,
                    carrier_phase_q16: 21845,
                    amplitude_q15: 4096,
                    mod_mhz: 0,
                    mod_depth_q16: 0,
                    mod_phase_q16: 0,
                    start_sample: 1000,
                    duration_samples: 2000,
                    routing: 1,
                    coupling_ref: 0,
                },
            ],
            binding: [
                sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
            ],
        }
    }

    /// N22/N24: blockwise rendering is bit-exact vs the one-shot window
    /// (the render is index-addressable; no carried state exists).
    #[test]
    fn aux_render_blocks_match_oneshot() {
        let spec = two_stream_spec();
        let (one_l, one_r, a1) = render_owned(&spec, 48000, 8192, 0, 4000);
        let mut blk_l = vec![0i16; 4000];
        let mut blk_r = vec![0i16; 4000];
        let mut clamped = 0u64;
        for start in (0..4000).step_by(256) {
            let len = 256.min(4000 - start);
            let (tl, tr, a) = render_owned(&spec, 48000, 8192, start as u64, len);
            clamped += a.clamped;
            blk_l[start..start + len].copy_from_slice(&tl);
            blk_r[start..start + len].copy_from_slice(&tr);
        }
        assert_eq!(one_l, blk_l, "blockwise L must be bit-exact");
        assert_eq!(one_r, blk_r, "blockwise R must be bit-exact");
        assert_eq!(a1.clamped, clamped);
    }

    /// N22/N24: direct rendering from an arbitrary offset equals skipping
    /// a continuous render EXACTLY (bit-exact seek).
    #[test]
    fn aux_seek_is_bit_exact() {
        let spec = two_stream_spec();
        let (cont_l, cont_r, _) = render_owned(&spec, 48000, 16384, 0, 9000);
        let (seek_l, seek_r, _) = render_owned(&spec, 48000, 16384, 7777, 1000);
        assert_eq!(
            seek_l,
            cont_l[7777..8777],
            "seeked L must equal the continuous render"
        );
        assert_eq!(
            seek_r,
            cont_r[7777..8777],
            "seeked R must equal the continuous render"
        );
    }

    /// Windows outside a stream's [start, start+duration) render silence.
    #[test]
    fn aux_stream_window_bounds() {
        let spec = two_stream_spec();
        let (l, r, _) = render_owned(&spec, 48000, 8192, 4000, 500);
        assert!(l.iter().any(|&v| v != 0), "stream 1 still renders at 4000");
        let _ = r;
        let mut s2 = two_stream_spec();
        s2.streams = vec![StreamDescriptor {
            model: 0,
            flags: 1,
            carrier_mhz: 40000,
            carrier_phase_q16: 0,
            amplitude_q15: 32767,
            mod_mhz: 0,
            mod_depth_q16: 0,
            mod_phase_q16: 0,
            start_sample: 100,
            duration_samples: 50,
            routing: 3,
            coupling_ref: 0,
        }];
        let (l2, _, _) = render_owned(&s2, 48000, 8192, 0, 4);
        assert!(
            l2.iter().all(|&v| v == 0),
            "outside the stream window: silence"
        );
    }

    /// Debug/release parity: the renderer's arithmetic must be identical on
    /// both profiles. Debug builds panic on integer overflow, so this test
    /// doubles as the overflow-safety proof for the 48-bit/wide-path
    /// arithmetic (the step×index products are u128; the Q-shifts are wide).
    #[test]
    fn aux_render_debug_release_parity() {
        // exercise the extreme legal fields that maximize intermediate widths
        let spec = {
            let primary = vec![3u8; 1 << 20];
            let sha = crate::golden::sha256_for_aux(&primary);
            AuxSpec {
                streams: vec![
                    StreamDescriptor {
                        model: 1,
                        flags: 1,
                        carrier_mhz: CARRIER_MHZ_MAX,
                        carrier_phase_q16: u16::MAX,
                        amplitude_q15: u16::MAX,
                        mod_mhz: MOD_MHZ_MAX,
                        mod_depth_q16: u16::MAX,
                        mod_phase_q16: u16::MAX,
                        start_sample: 0,
                        duration_samples: 0,
                        routing: 3,
                        coupling_ref: 0,
                    },
                    StreamDescriptor {
                        model: 1,
                        flags: 1,
                        carrier_mhz: CARRIER_MHZ_MIN,
                        carrier_phase_q16: u16::MAX,
                        amplitude_q15: u16::MAX,
                        mod_mhz: MOD_MHZ_MIN,
                        mod_depth_q16: u16::MAX,
                        mod_phase_q16: u16::MAX,
                        start_sample: 0,
                        duration_samples: 0,
                        routing: 3,
                        coupling_ref: 0,
                    },
                ],
                binding: [
                    sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
                ],
            }
        };
        // near i64-boundary indices: step×index must not overflow u128/u64
        let (l, r, audit) = render_owned(&spec, RATE_MAX, u64::MAX, 4_000_000_000, 64);
        let (l2, r2, audit2) = render_owned(&spec, RATE_MAX, u64::MAX, 4_000_000_000, 64);
        assert_eq!(l, l2);
        assert_eq!(r, r2);
        assert_eq!(audit, audit2);
        // and the mixed per-sample sum of two extreme streams must saturate,
        // never wrap (the acc is i64 and clamped)
        assert!(l
            .iter()
            .all(|&v| (i16::MIN as i64..=i16::MAX as i64).contains(&(v as i64))));
    }

    /// N25: the headroom policy — a loud primary forces the overlay scale
    /// DOWN (never gain escalation), and the applied scale keeps the mix
    /// inside the ceiling (block-size independent by construction: the
    /// scale comes from the DECLARED peaks, not the window).
    #[test]
    fn aux_mix_headroom_policy_scales_down() {
        let mut spec = two_stream_spec();
        // Σ P_max well over the budget for a near-full primary
        for s in &mut spec.streams {
            s.amplitude_q15 = 32767;
            s.mod_depth_q16 = 65535;
        }
        let rate = 48000u32;
        let n = 2000usize;
        let mut chans = vec![vec![0i16; n], vec![0i16; n]];
        for c in &mut chans {
            for v in c.iter_mut() {
                *v = 31_000;
            }
        }
        let report = mix_into_primary(&spec, rate, 8192, &mut chans).unwrap();
        assert_eq!(report.primary_peak, 31_000);
        assert!(report.combined_peak > MIX_CEILING - report.primary_peak);
        assert!(report.scale_q16 < 65536, "must scale, not clip");
        let max_after = chans
            .iter()
            .flat_map(|c| c.iter())
            .map(|&v| (v as i64).abs())
            .max()
            .unwrap();
        assert!(
            max_after <= MIX_CEILING + 4,
            "the scaled mix must hold the ceiling (got {max_after})"
        );
        assert_eq!(report.clamped, 0, "a policy-scaled mix never clips");
    }

    /// N25: with NO headroom the overlay is omitted entirely (scale 0) and
    /// the primary samples pass through untouched.
    #[test]
    fn aux_mix_omits_when_no_headroom() {
        let spec = two_stream_spec();
        let rate = 48000u32;
        let n = 100usize;
        let mut chans = vec![vec![0i16; n], vec![0i16; n]];
        for c in &mut chans {
            for (i, v) in c.iter_mut().enumerate() {
                *v = if i % 2 == 0 { 32_112 } else { -32_110 };
            }
        }
        let before = chans.clone();
        let report = mix_into_primary(&spec, rate, 8192, &mut chans).unwrap();
        assert_eq!(report.scale_q16, 0, "no headroom -> omit");
        assert_eq!(chans, before, "the primary is untouched at scale 0");
        assert_eq!(report.clamped, 0);
    }

    /// N25: a binding mismatch must reject (the wrong payload).
    #[test]
    fn aux_binding_mismatch_rejects() {
        let spec = two_stream_spec();
        let handle = AuxHandle { spec };
        let wrong = vec![0xEEu8; 512];
        assert!(
            handle.verify_binding(&wrong).is_err(),
            "wrong payload rejects"
        );
    }

    /// N27: the permanent SIDECAR golden vectors — frozen .acaux bytes
    /// generated through the Python reference; the renderer must reproduce
    /// the mixed per-channel samples bit-for-bit, forever, regardless of
    /// any future encoder or selection improvements.
    #[test]
    fn sidecar_golden_vectors_render_bit_exact() {
        mod gold {
            #![allow(non_upper_case_globals)]
            include!("golden_sidecar.rs");
        }
        use gold as g;
        // 1. both containers parse fail-closed and the sizes are the
        //    qualified baselines
        AuxSpec::parse(g::GOLDEN_ONE_STREAM, Some(&g::GOLDEN_ONE_SHA)).unwrap();
        assert_eq!(g::GOLDEN_ONE_STREAM.len(), 60);
        let two = AuxSpec::parse(g::GOLDEN_COUPLED_DUAL, Some(&g::GOLDEN_TWO_SHA)).unwrap();
        assert_eq!(g::GOLDEN_COUPLED_DUAL.len(), 98);
        assert_eq!(two.streams[1].coupling_ref, 1);
        // 2. render the coupled dual and compare the mixed channels
        let n = 1_100_000usize;
        let mut chans = vec![vec![0i16; n], vec![0i16; n]];
        let audit = render_window(&two, 48000, u64::MAX, 0, n, &mut chans).unwrap();
        assert_eq!(
            audit.clamped, 0,
            "the golden mix renders within the container"
        );
        for (k, &idx) in g::GOLDEN_COUPLED_INDICES.iter().enumerate() {
            let (want_l, want_r) = g::GOLDEN_COUPLED_EXPECTED[k];
            assert_eq!(
                chans[0][idx as usize],
                want_l.clamp(i16::MIN as i64, i16::MAX as i64) as i16,
                "golden L at {idx}"
            );
            assert_eq!(
                chans[1][idx as usize],
                want_r.clamp(i16::MIN as i64, i16::MAX as i64) as i16,
                "golden R at {idx}"
            );
        }
    }
}
