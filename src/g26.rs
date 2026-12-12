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
}
