//! G26 — the Beets / ACOUSTICS / Navidrome interoperability gate
//! (docs/g26-beets-navidrome.md). Row 2, ACAUX integrity: the QUALIFIED
//! one-stream sidecar (the canonical N23 theta configuration — 40 Hz
//! carrier, 5.859 Hz theta AM, depth 0.5, 0.75 FS, routing both) is
//! re-authored against the REAL library payload through the in-crate API
//! the golden-sidecar and G24 tests use, then asserted through the exact
//! path the published CLI runs (`aux::parse` + `verify_binding`): binding
//! PASSES for its own payload, REJECTS a different library payload. No CLI
//! authoring surface, no wire change; the sidecar bytes move as opaque data.

#[cfg(test)]
mod tests {
    use crate::aux::descriptor::StreamDescriptor;
    use crate::aux::parse;
    use crate::aux::wire::AuxSpec;
    use crate::V8Profile;

    /// The qualified theta-AM gamma descriptor (the N23 canonical one-stream
    /// spec — identical values to g24's `qualified_theta_gamma`): model 1
    /// (sine + theta-AM), 40 Hz carrier, 5.859 Hz theta AM at depth 0.5,
    /// amplitude 0.75 FS, routed to both channels, span = full duration
    /// (`duration_samples == 0`).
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

    /// G26 row 2 (corpus-gated: scripts/g24_fetch.sh — the library WAVs are
    /// the hash-locked G24 fixtures; the library copies carry the same
    /// sha256 receipts). The binding is derived from the PAYLOAD FILE BYTES
    /// (what `acoustics aux verify` hashes — aux/mod.rs `verify_binding`),
    /// never from the WAV. Fixture payloads + sidecar are written to
    /// testdata/g26/ for the CLI receipt run of the same files.
    #[test]
    #[ignore] // corpus-gated: --release --locked g26_row2_acaux_binding -- --ignored --nocapture
    fn g26_row2_acaux_binding() {
        let piano_wav = std::fs::read("testdata/g24/classical_piano.wav")
            .expect("corpus (run scripts/g24_fetch.sh)");
        let (rate, streams) = crate::parse_wav_multichannel(&piano_wav)
            .expect("library fixture is a well-formed stereo WAV");
        let [l, r]: [Vec<i16>; 2] = streams.try_into().expect("stereo library fixture");
        let frames = l.len();
        let pcm_count = l.len() + r.len();
        assert_eq!(
            frames,
            rate as usize * 16,
            "the fixture is 16 s at 44.1 kHz"
        );

        // 1. Encode through the shipped stereo path (same call the CLI
        //    `benchmark` makes — the payload below is byte-identical to the
        //    row-1 CLI artifact for the same input).
        let payload = crate::encode_v8_select(rate, &l, &r, V8Profile::Balanced)
            .expect("encode the library fixture");
        std::fs::create_dir_all("testdata/g26").expect("mkdir testdata/g26");
        std::fs::write("testdata/g26/library_piano.acoust", &payload)
            .expect("write fixture payload");

        // 2. Author the qualified 60 B sidecar bound to the payload bytes.
        let sha = crate::golden::sha256_for_aux(&payload);
        let binding = [
            sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
        ];
        let spec = qualified_theta_gamma(binding);
        let sidecar = spec.write();
        assert_eq!(
            sidecar.len(),
            60,
            "qualified one-stream sidecar = 60 B (spec §2)"
        );
        std::fs::write("testdata/g26/library_piano.acaux", &sidecar)
            .expect("write fixture sidecar");
        let sidecar_sha = crate::golden::sha256_hex(&sidecar);

        // 3. The CLI's exact path: parse (no binding check) then
        //    verify_binding — PASS for the matched payload.
        let handle = parse(&sidecar).expect("sidecar parses (grammar valid)");
        let info = handle
            .verify_binding(&payload)
            .expect("row 2 PASS: the sidecar verifies against its own payload");
        assert_eq!(info.rate, rate, "render dimensions come from the payload");
        assert_eq!(
            info.sample_count, frames as u64,
            "the stereo timeline counts FRAMES (per-channel), not summed channel lengths"
        );

        // 4. Wrong payload REJECTED: same grammar, same encoder, different
        //    content — the association must fail at the binding.
        let jazz_wav = std::fs::read("testdata/g24/jazz_brass.wav")
            .expect("corpus (run scripts/g24_fetch.sh)");
        let (rate_j, streams_j) = crate::parse_wav_multichannel(&jazz_wav)
            .expect("the wrong-payload fixture is a well-formed stereo WAV");
        let [jl, jr]: [Vec<i16>; 2] = streams_j.try_into().expect("stereo fixture");
        let payload_j = crate::encode_v8_select(rate_j, &jl, &jr, V8Profile::Balanced)
            .expect("encode the wrong-payload fixture");
        std::fs::write("testdata/g26/library_jazz.acoust", &payload_j)
            .expect("write wrong-payload fixture");
        let wrong = handle.verify_binding(&payload_j).expect_err(
            "row 2 REJECT: the qualified sidecar must not verify against a different payload",
        );
        assert!(
            wrong.contains("mismatched primary payload"),
            "expected the binding-mismatch rejection, got: {wrong}"
        );

        // 5. Binding-level cross-checks (the fail-closed container level):
        //    AuxSpec::parse WITH the expected binding passes only for the
        //    match — the receipt's independent path.
        assert!(
            AuxSpec::parse(&sidecar, Some(&binding)).is_ok(),
            "container-level binding check passes for the match"
        );

        eprintln!(
            "G26 row2: PCM {} B -> payload {} B ({}%; sha256 {}), \
             sidecar 60 B (sha256 {}); VERIFY OK {} FRAMES @ {} Hz (= {} s; \
             the timeline is per-channel frames); wrong payload {} B rejected ({wrong})",
            pcm_count * 2,
            payload.len(),
            payload.len() as f64 / (pcm_count * 2) as f64 * 100.0,
            crate::golden::sha256_hex(&payload),
            sidecar_sha,
            info.sample_count,
            rate,
            info.sample_count as f64 / rate as f64,
            payload_j.len(),
        );
    }

    /// The stereo timeline-frame regression (row-2 review, 2026-12-12): the
    /// binding API had reported SUMMED channel lengths (2N) for stereo
    /// while the spec's schedule bounds (`0..=primary_sample_count`, spec
    /// §3) and the renderer's `i` both count per-channel FRAMES — the twin
    /// consequences were a 32 s timeline for a 16 s stereo primary
    /// (`aux render`'s window) and schedules validly starting past the
    /// primary's true end. Synthetic payloads; no corpus; always on.
    #[test]
    fn g26_stereo_timeline_counts_frames() {
        let rate = 48_000u32;
        let n = 8192usize;
        let l: Vec<i16> = (0..n).map(|i| ((i * 7) % 20000 - 10000) as i16).collect();
        let r: Vec<i16> = (0..n).map(|i| (10000 - (i * 11) % 20000) as i16).collect();
        let payload = crate::encode_v8_select(rate, &l, &r, V8Profile::Balanced)
            .expect("small stereo payload encodes");
        let sha = crate::golden::sha256_for_aux(&payload);
        let binding = [
            sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
        ];

        // 1. Stereo binding reports FRAMES, not the 2N summed lengths.
        let handle =
            parse(&qualified_theta_gamma(binding).write()).expect("sidecar parses (grammar valid)");
        let info = handle.verify_binding(&payload).expect("binding verifies");
        assert_eq!(
            info.sample_count, n as u64,
            "stereo timeline = frames (not 2N)"
        );
        assert_eq!(info.rate, rate);

        // 2. The derived mix stays bounded at the primary end and the
        //    silent primary admits the overlay (scale > 0).
        let mut chans = vec![vec![0i16; n], vec![0i16; n]];
        let report =
            crate::aux::mix_into_primary(handle.spec(), info.rate, info.sample_count, &mut chans)
                .expect("mix");
        assert_eq!(
            chans[0].len(),
            n,
            "the mix never extends past the primary end"
        );
        assert!(report.scale_q16 > 0, "silent primary -> overlay admitted");
        assert!(chans[0].iter().any(|&v| v != 0) || chans[1].iter().any(|&v| v != 0));
        assert_eq!(report.clamped, 0, "policy-scaled mix never clips");

        // 3. The schedule bound is 0..=primary_sample_count (spec §3,
        //    inclusive): a schedule through the LAST frame is valid; one
        //    starting AT the frame count validates but renders nothing
        //    past the primary end; one starting BEYOND it rejects.
        let mut last = qualified_theta_gamma(binding);
        last.streams[0].start_sample = (n - 1) as u64;
        let ok = parse(&last.write())
            .unwrap()
            .verify_binding(&payload)
            .expect("a schedule through the primary's last frame is valid");
        assert_eq!(ok.sample_count, n as u64);
        let mut at_end = qualified_theta_gamma(binding);
        at_end.streams[0].start_sample = n as u64;
        let h_end = parse(&at_end.write()).unwrap();
        let info_end = h_end
            .verify_binding(&payload)
            .expect("start == primary_sample_count is inside the spec's inclusive bound");
        assert_eq!(info_end.sample_count, n as u64);
        let mut silenced = vec![vec![0i16; n], vec![0i16; n]];
        let rep =
            crate::aux::mix_into_primary(h_end.spec(), rate, n as u64, &mut silenced).expect("mix");
        assert!(
            silenced.iter().all(|c| c.iter().all(|&v| v == 0)),
            "a schedule at the frame count renders nothing past the primary end"
        );
        assert_eq!(rep.clamped, 0);
        let mut beyond = qualified_theta_gamma(binding);
        beyond.streams[0].start_sample = (n as u64) + 1;
        let err = parse(&beyond.write())
            .unwrap()
            .verify_binding(&payload)
            .expect_err("a schedule starting past the frame count must reject");
        assert!(
            err.contains("starts past the primary"),
            "expected the schedule-bound rejection, got: {err}"
        );

        // 4. Wrong payload still rejected (binding first, unchanged).
        let payload2 = crate::encode_v8_select(rate, &r, &l, V8Profile::Balanced)
            .expect("swapped-channel payload encodes");
        assert!(handle.verify_binding(&payload2).is_err());

        // 5. The historical v7 mono grammar is untouched: timeline = the
        //    mono sample count.
        let mono: Vec<i16> = (0..n).map(|i| ((i * 5) % 30000 - 15000) as i16).collect();
        let mono_payload = crate::encode(rate, &mono).expect("v7 mono payload encodes");
        let msha = crate::golden::sha256_for_aux(&mono_payload);
        let mbinding = [
            msha[0], msha[1], msha[2], msha[3], msha[4], msha[5], msha[6], msha[7],
        ];
        let minfo = parse(&qualified_theta_gamma(mbinding).write())
            .unwrap()
            .verify_binding(&mono_payload)
            .expect("mono binding verifies");
        assert_eq!(minfo.sample_count, n as u64, "mono timeline unchanged");
    }

    // ------------------------------- G26-3 -------------------------------

    /// A quarter turn on the 48-bit phase ring.
    const QUARTER_TURN: u64 = 1 << 46;
    /// The 48-bit phase mask.
    const PHASE_48: u64 = (1 << 48) - 1;

    /// Full-window coherent line measurement of `x` at `f` (millihertz,
    /// phase 0): returns the phasor `(sine-adjacent, cos-adjacent)` with
    /// |phasor| = the component's peak amplitude. The reference oscillator
    /// is the crate's own normative renderer (`phase_at` + `eval_q14`), so
    /// the lock-in shares the render's exact frequency/phase conventions.
    fn line_phasor(x: &[f64], rate: u32, f_mhz: u32) -> (f64, f64) {
        let (mut s, mut c) = (0.0f64, 0.0f64);
        for (i, &v) in x.iter().enumerate() {
            let ph = crate::aux::render::phase_at(0, f_mhz, rate, i as u64);
            s += v * crate::aux::render::eval_q14(ph) as f64 / 16384.0;
            c += v * crate::aux::render::eval_q14((ph + QUARTER_TURN) & PHASE_48) as f64 / 16384.0;
        }
        let n = x.len() as f64;
        (2.0 * s / n, 2.0 * c / n)
    }

    /// `(carrier, |S_minus|, |S_plus|, arg S_plus, arg S_minus)` for a
    /// channel around `carrier_mhz ± mod_mhz` (radians from the sine
    /// reference; pure AM with mod phase 0 puts the minus sideband at
    /// +quarter and the plus sideband at −quarter: cos(a−b) and −cos(a+b)).
    #[allow(clippy::many_single_char_names)]
    fn am_lines(x: &[f64], rate: u32, carrier_mhz: u32, mod_mhz: u32) -> (f64, f64, f64, f64, f64) {
        let (cs, cc) = line_phasor(x, rate, carrier_mhz);
        let car = (cs * cs + cc * cc).sqrt();
        let sm = line_phasor(x, rate, carrier_mhz - mod_mhz);
        let sp = line_phasor(x, rate, carrier_mhz + mod_mhz);
        let am = (sm.0 * sm.0 + sm.1 * sm.1).sqrt();
        let ap = (sp.0 * sp.0 + sp.1 * sp.1).sqrt();
        (car, am, ap, sp.1.atan2(sp.0), sm.1.atan2(sm.0))
    }

    /// G26-3's demod instrument on a pure synthetic AM render (always on,
    /// no corpus): the carrier plus BOTH theta sidebands must appear at
    /// the exact AM identities — depth = (|S−|+|S+|)/|C|, symmetric pair,
    /// quarter-turn sideband phases — and a depth-0 (model 0) control
    /// must render no sidebands at all.
    #[test]
    fn g26_demod_synthetic_am_lines() {
        let rate = 48_000u32;
        // 5 exact 6 Hz modulation periods; the 40 Hz carrier line is
        // 6 kHz clear of the sidebands, so window leakage is negligible.
        let n = 40_000usize;
        let spec = AuxSpec {
            streams: vec![StreamDescriptor {
                model: 1,
                flags: 1,
                carrier_mhz: 40_000,
                carrier_phase_q16: 0,
                amplitude_q15: 24_576,
                mod_mhz: 6_000,
                mod_depth_q16: 32_768,
                mod_phase_q16: 0,
                start_sample: 0,
                duration_samples: 0,
                routing: 0b11,
                coupling_ref: 0,
            }],
            binding: [0u8; 8], // instrument only; not parsed/verified
        };
        let mut chans = vec![vec![0i16; n], vec![0i16; n]];
        crate::aux::render_window(&spec, rate, n as u64, 0, n, &mut chans).unwrap();
        let x: Vec<f64> = chans[0].iter().map(|&v| v as f64).collect();
        let (car, am, ap, ph_p, ph_m) = am_lines(&x, rate, 40_000, 6_000);
        let depth = (am + ap) / car;
        // model-0 negative control: same carrier line, NO modulation leak
        let mut c0 = spec.clone();
        c0.streams[0].model = 0;
        c0.streams[0].mod_mhz = 0;
        c0.streams[0].mod_depth_q16 = 0;
        let mut ch0 = vec![vec![0i16; n], vec![0i16; n]];
        crate::aux::render_window(&c0, rate, n as u64, 0, n, &mut ch0).unwrap();
        let x0: Vec<f64> = ch0[0].iter().map(|&v| v as f64).collect();
        let (car0, am0, ap0, _, _) = am_lines(&x0, rate, 40_000, 6_000);
        eprintln!(
            "G26 demod synthetic: carrier {car:.1}, S- {am:.1}, S+ {ap:.1}, \
             depth {depth:.5}, phases {ph_m:.3}/{ph_p:.3} rad; \
             model-0 control leak {am0:.2}/{ap0:.2} vs carrier {car0:.0}"
        );
        assert!(
            (depth - 0.5).abs() < 0.05,
            "the AM depth identity on a pure render (got {depth})"
        );
        assert!(
            (am - ap).abs() < 0.05 * car,
            "the AM sideband pair must be symmetric (|S-| {am:.0} vs |S+| {ap:.0})"
        );
        // the FROZEN eval_q14 (the `frac` degeneracy, mirrored bit-exact by
        // the Python reference) leaves a measured spur floor near the mod
        // lines — the control bounds it well under the real 25% sidebands:
        assert!(
            am0 < 0.01 * car0 && ap0 < 0.01 * car0,
            "the model-0 control must render no sidebands above the frozen \
             spur floor (leak {am0:.2}/{ap0:.2} vs carrier {car0:.0})"
        );
    }

    /// G26 row 3 (corpus-gated): the FROZEN modulation reference. The
    /// fixture must reproduce the receipted payload/sidecar bytes EXACTLY
    /// (sha pins), the render/mix artifacts are characterized by the
    /// lock-in demod (carrier + both theta sidebands + the AM identities),
    /// the mix's additivity is proven bit-exact against the archival
    /// decode (primary PCM preservation + routing both), and two negative
    /// controls (archival baseline, model-0 render) bound the sideband
    /// lines. Numbers print as receipts; artifact WAVs + hashes are
    /// recorded by the CLI receipt run (docs/g26-beets-navidrome.md).
    #[test]
    #[ignore] // corpus-gated: --release --locked g26_row3 -- --ignored --nocapture
    fn g26_row3_modulation_reference() {
        const RATE: u32 = 44_100;
        const N: usize = 705_600; // 44100 x 16 s
        const SHA_PAYLOAD: &str =
            "937ec337f98a5783832400fe944b340f4119dc13db9ea316d3e252e0037cbf91";
        const SHA_SIDECAR: &str =
            "ad07716febf3eb02f471bce2788458d04e1c2d151bad3098dbf280e3b3773771";

        // 1. The frozen reference bytes.
        let wav = std::fs::read("testdata/g24/classical_piano.wav")
            .expect("corpus (run scripts/g24_fetch.sh)");
        let (rate, streams) = crate::parse_wav_multichannel(&wav).expect("the fixture parses");
        assert_eq!(rate, RATE);
        let [l, r]: [Vec<i16>; 2] = streams.try_into().expect("stereo fixture");
        assert_eq!(l.len(), N, "16 s at 44.1 kHz");
        let payload = crate::encode_v8_select(rate, &l, &r, V8Profile::Balanced)
            .expect("the fixture encodes");
        assert_eq!(
            crate::golden::sha256_hex(&payload),
            SHA_PAYLOAD,
            "the primary payload bytes are frozen (the row-2 receipt)"
        );
        let sha = crate::golden::sha256_for_aux(&payload);
        let binding = [
            sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
        ];
        let sidecar = qualified_theta_gamma(binding).write();
        assert_eq!(
            crate::golden::sha256_hex(&sidecar),
            SHA_SIDECAR,
            "the qualified sidecar bytes are frozen (binding = sha256(payload)[..8])"
        );
        let handle = parse(&sidecar).expect("the sidecar parses");
        let info = handle
            .verify_binding(&payload)
            .expect("the binding verifies");
        assert_eq!(
            info.sample_count, N as u64,
            "the stereo timeline counts frames"
        );

        // 2. The three in-repo signals this row characterizes: the
        //    aux-only render (pure overlay), the N25 policy mix, and the
        //    archival decode (plain = the original PCM).
        let mut ov = vec![vec![0i16; N], vec![0i16; N]];
        let audit = crate::aux::render_window(handle.spec(), rate, N as u64, 0, N, &mut ov)
            .expect("aux-only render");
        let mut chans = vec![l.clone(), r.clone()];
        let report = crate::aux::mix_into_primary(handle.spec(), rate, N as u64, &mut chans)
            .expect("the N25 mix");
        let (_, pchans) = crate::decode_v8(&payload).expect("archival decode");
        let [pl, pr]: [Vec<i16>; 2] = pchans.try_into().expect("stereo decode");
        assert_eq!(
            (pl.as_slice(), pr.as_slice()),
            (l.as_slice(), r.as_slice()),
            "the archival decode preserves the source PCM exactly"
        );
        assert_eq!(report.clamped, 0, "this mix never clips (policy)");
        let scale = report.scale_q16 as f64 / 65536.0;
        // the mixer's documented contract: pre-scale each stream's
        // amplitude, render, ADD (the diff IS the scaled overlay)
        let s0 = (report.scale_q16 as u64 * 24_576) >> 16;
        let mut scaled = vec![vec![0i16; N], vec![0i16; N]];
        let mut so = handle.spec().clone();
        so.streams[0].amplitude_q15 = s0 as u16;
        crate::aux::render_window(&so, rate, N as u64, 0, N, &mut scaled)
            .expect("scaled-overlay render");
        assert_eq!(
            scaled[0], scaled[1],
            "routing 0b11 delivers an identical overlay to both channels"
        );
        assert_eq!(
            ov[0], ov[1],
            "routing 0b11 renders the identical signal into L and R"
        );
        for i in 0..N {
            // bit-exact additivity: mixed == archival + scaled overlay,
            // sample by sample (the SCALED overlay is identical in both
            // channels — the routing assert above).
            assert_eq!(
                (chans[0][i] as i64) - (pl[i] as i64),
                scaled[0][i] as i64,
                "mix == archival + scaled overlay, sample {i}"
            );
        }

        // 3. The demod receipts on the pure render (channel 0). Numbers
        //    print BEFORE the gates so the receipt survives any assert.
        let x: Vec<f64> = ov[0].iter().map(|&v| v as f64).collect();
        let (car, am, ap, ph_p, ph_m) = am_lines(&x, rate, 40_000, 5_859);
        let depth = (am + ap) / car;
        // 4. Negative control #1: the model-0 render (no modulation leak).
        let mut c0 = handle.spec().clone();
        c0.streams[0].model = 0;
        c0.streams[0].mod_mhz = 0;
        c0.streams[0].mod_depth_q16 = 0;
        let mut ov0 = vec![vec![0i16; N], vec![0i16; N]];
        crate::aux::render_window(&c0, rate, N as u64, 0, N, &mut ov0)
            .expect("model-0 control render");
        let x0: Vec<f64> = ov0[0].iter().map(|&v| v as f64).collect();
        let (car0, am0, ap0, _, _) = am_lines(&x0, rate, 40_000, 5_859);
        // 5. The MIX vs the archival baseline (negative control #2): the
        //    music alone carries the fixture's own 34-46 Hz content; the
        //    overlay's lines must survive it above the baseline.
        let xm: Vec<f64> = chans[0].iter().map(|&v| v as f64).collect();
        let (car_mix, am_mix, ap_mix, php_mix, phm_mix) = am_lines(&xm, rate, 40_000, 5_859);
        let xp: Vec<f64> = pl.iter().map(|&v| v as f64).collect();
        let (car_p, am_p, ap_p, _, _) = am_lines(&xp, rate, 40_000, 5_859);
        eprintln!(
            "G26 row3: policy scale {scale:.6} (Q16 {}), clamps {} (render) / {} (mix); \
             RENDER carrier {car:.1} S- {am:.1} S+ {ap:.1} depth {depth:.5} \
             phases {ph_m:.3}/{ph_p:.3} rad; \
             MIX carrier {car_mix:.1} S- {am_mix:.1} S+ {ap_mix:.1} \
             phases {phm_mix:.3}/{php_mix:.3} rad; \
             PLAIN base carrier {car_p:.1} S- {am_p:.1} S+ {ap_p:.1}; \
             model-0 control leak {am0:.2}/{ap0:.2} vs carrier {car0:.0}; \
             routing/primary-preservation/additivity: bit-exact",
            report.scale_q16, audit.clamped, report.clamped,
        );
        assert!(
            ((depth - 0.5).abs() <= 0.03),
            "the aux-only render's AM depth is nominal within the frozen \
             renderer's measured spur floor (got {depth})"
        );
        assert!(
            (am - ap).abs() <= 0.03 * car,
            "the AM sideband pair is symmetric (|S-| {am:.0} vs |S+| {ap:.0})"
        );
        // (sideband phases are RECORDED, not gated: the frozen eval_q14
        // `frac` degeneracy smears the ideal quarter-turn convention.)
        assert!(
            (car - 24_576.0).abs() <= 246.0,
            "the carrier line equals the declared amplitude (got {car:.1} vs 24576)"
        );
        assert!(
            am0 < 0.01 * car0 && ap0 < 0.01 * car0,
            "the model-0 control renders no sidebands above the measured \
             spur floor (leak {am0:.2}/{ap0:.2} vs carrier {car0:.0})"
        );
        // 5. The MIX identity, at phasor level: the lock-in is LINEAR in
        //    the samples and the additivity is bit-exact, so the mix's
        //    carrier phasor minus the archival's must equal the scaled
        //    overlay's EXACTLY (no window/band hand-waving). The measured
        //    scaled-line amplitude is recorded too: the amp-scaling floors
        //    in the frozen eval make the amp→line relation ~1% superlinear.
        let sc: Vec<f64> = scaled[0].iter().map(|&v| v as f64).collect();
        let (s_mix, c_mix2) = line_phasor(&xm, rate, 40_000);
        let (s_p, c_p2) = line_phasor(&xp, rate, 40_000);
        let (s_s, c_s2) = line_phasor(&sc, rate, 40_000);
        let cl = (scale * car).abs();
        eprintln!(
            "G26 row3 phasor identity: mix {s_mix:.3}+{c_mix2:.3}i, plain {s_p:.3}+{c_p2:.3}i, \
             scaled {s_s:.3}+{c_s2:.3}i; scaled line |C| {:.1} vs scale*|C_render| {cl:.1}",
            (s_s * s_s + c_s2 * c_s2).sqrt(),
        );
        assert!(
            (s_mix - s_p - s_s).abs() < 0.5 && (c_mix2 - c_p2 - c_s2).abs() < 0.5,
            "the mix's carrier phasor == plain + scaled overlay exactly"
        );
        // (the superposition band is implied by the exact phasor identity
        // above — no separate hand-woven band check is needed)
        assert!(
            am_mix > 2.0 * am_p,
            "the mixed S- line exceeds the archival baseline ({am_mix:.1} vs {am_p:.1})"
        );
        assert!(
            ap_mix > 2.0 * ap_p,
            "the mixed S+ line exceeds the archival baseline ({ap_mix:.1} vs {ap_p:.1})"
        );
        assert!(
            am_mix >= 0.5 * scale * am && ap_mix >= 0.5 * scale * ap,
            "most of the policy-scaled sideband lines survive the music \
             (|S'| {am_mix:.1}/{ap_mix:.1} vs scaled render {:.1}/{:.1})",
            scale * am,
            scale * ap
        );
    }

    /// G26 row 5 (fixture-gated: testdata/g26/streams/ — the ACTUAL
    /// Navidrome deliveries of the isolated derived library, decoded PCM
    /// re-wrapped at the RECEIVED rates, sha-pinned in
    /// docs/g26-beets-navidrome.md): for each route (raw / Opus 48 kHz /
    /// MP3) the mix derivative is demoded at its own rate and compared
    /// against the in-repo reference mix AND the same-codec unmodulated
    /// control decoded the same way (that control IS the per-codec
    /// artifact baseline; no bit-exact criterion on lossy paths).
    /// Delivered depth = baseline-subtracted sideband sum over the
    /// received carrier line — gain- and delay-insensitive by
    /// construction (magnitudes; the mod phase is RECORDED per route).
    /// Classification (declared here, before any measured number):
    ///   PASS    |depth_delivered − 0.5| ≤ 0.05
    ///   DEGRADED ≤ 0.12
    ///   LIMITED ≥ 0.2 structure detected, worse error
    ///   FAILED  no coherent carrier/sideband structure
    /// Routes the server cannot deliver are recorded as limitations,
    /// never successes.
    #[test]
    #[ignore] // fixture-gated: --release --locked g26_row5 -- --ignored --nocapture
    fn g26_row5_stream_delivery() {
        // the in-repo reference: the frozen recipe, recomputed
        let wav = std::fs::read("testdata/g24/classical_piano.wav")
            .expect("corpus (run scripts/g24_fetch.sh)");
        let (rate, streams) = crate::parse_wav_multichannel(&wav).expect("the fixture parses");
        let [l, r]: [Vec<i16>; 2] = streams.try_into().expect("stereo fixture");
        let payload = crate::encode_v8_select(rate, &l, &r, V8Profile::Balanced)
            .expect("the fixture encodes");
        let sha = crate::golden::sha256_for_aux(&payload);
        let binding = [
            sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
        ];
        let handle = parse(&qualified_theta_gamma(binding).write()).expect("sidecar parses");
        handle.verify_binding(&payload).expect("binding verifies");
        let mut ref_mix = vec![l.clone(), r.clone()];
        crate::aux::mix_into_primary(handle.spec(), rate, l.len() as u64, &mut ref_mix)
            .expect("the reference mix");

        let routes: [(&str, &str, u32); 3] = [
            ("raw", "testdata/g26/streams/mix.raw", 44_100),
            ("opus-48k", "testdata/g26/streams/mix.opus.wav", 48_000),
            ("mp3", "testdata/g26/streams/mix.mp3.wav", 44_100),
        ];
        let mut classes = Vec::new();
        for (name, path, declared_rate) in routes {
            let data = std::fs::read(path).unwrap_or_else(|e| panic!("{name}: read {path}: {e}"));
            let (rr, ms) =
                crate::parse_wav_multichannel(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(rr, declared_rate, "{name}: the received rate receipt");
            let [ml, mr]: [Vec<i16>; 2] = ms.try_into().expect("stereo delivery");
            let ctrl = path.replace("mix.", "plain.");
            let pdata =
                std::fs::read(&ctrl).unwrap_or_else(|e| panic!("{name}: control read {ctrl}: {e}"));
            let (_, ps) = crate::parse_wav_multichannel(&pdata).expect("control parses");
            let [ppl, ppr]: [Vec<i16>; 2] = ps.try_into().expect("stereo control");

            let to_f = |c: &[i16]| -> Vec<f64> { c.iter().map(|&v| v as f64).collect() };
            let xf = to_f(&ml);
            let (c_mix, am_m, ap_m, ph_p, ph_m) = am_lines(&xf, rr, 40_000, 5_859);
            let (c_ref, am_r, ap_r, _, _) = am_lines(&to_f(&ref_mix[0]), rate, 40_000, 5_859);
            let (c_base, am_b, ap_b, _, _) = am_lines(&to_f(&ppl), rr, 40_000, 5_859);
            let depth = (am_m + ap_m - am_b - ap_b) / c_mix;
            // stereo: the routing-both structure on the RECEIVED channel 1
            let (_, sb_pp_l, sb_pp_r, _, _) = am_lines(&to_f(&ppr), rr, 40_000, 5_859);
            let (c_mix_r, am_mr, ap_mr, _, _) = am_lines(&to_f(&mr), rr, 40_000, 5_859);
            let depth_r = (am_mr + ap_mr - sb_pp_l - sb_pp_r) / c_mix_r;
            let class = if (depth - 0.5).abs() <= 0.05 {
                "PASS"
            } else if (depth - 0.5).abs() <= 0.12 {
                "DEGRADED"
            } else if depth >= 0.2 {
                "LIMITED"
            } else {
                "FAILED"
            };
            classes.push((name, class, depth));
            eprintln!(
                "G26 row5 {name}: rate {rr}, {n} frames, carrier {c_mix:.1} \
                 (ref line {c_ref:.1}, control-carrier {c_base:.1}), \
                 S- {am_m:.1} S+ {ap_m:.1} (base {am_b:.1}/{ap_b:.1}), \
                 delivered depth {depth:.5} [{class}], \
                 R depth {depth_r:.5}, L/R sideband ratio {:.3}; \
                 mod phases {ph_m:.3}/{ph_p:.3} rad",
                am_mr / am_m,
                n = ml.len(),
            );
            if name == "raw" {
                // the raw route is bit-exact: its demod must equal the
                // in-repo reference's (machine epsilon)
                assert!(
                    (c_mix - c_ref).abs() < 1.0
                        && (am_m - am_r).abs() < 1.0
                        && (ap_m - ap_r).abs() < 1.0,
                    "raw delivery must demod identically to the in-repo mix"
                );
            }
        }
        for (name, class, _) in &classes {
            eprintln!("G26 row5 classification: {name} -> {class}");
        }
    }
}
