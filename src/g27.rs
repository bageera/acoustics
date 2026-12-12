//! G27 — operational music-library qualification (docs/g27-library-ops.md).
//! Gate B/D support: the qualified 60-byte sidecar is AUTHORED through the
//! in-crate API the golden-sidecar and G24/G26 tests use — never re-forged
//! in a script — batched over the album's payloads, then verified against
//! the exact files the CLI receipts run on (`aux::parse` +
//! `verify_binding`, binding = sha256(payload file bytes)[..8]).

#[cfg(test)]
mod tests {
    use crate::aux::descriptor::StreamDescriptor;
    use crate::aux::wire::AuxSpec;

    /// The qualified theta-AM gamma descriptor (the N23 canonical
    /// one-stream spec — identical values to g24/g26's `qualified_theta_gamma`).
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

    const TRACKS: [&str; 12] = [
        "aria",
        "var-01",
        "var-04",
        "var-06-canon2",
        "var-09-canon3",
        "var-10-fughetta",
        "var-16-overture",
        "var-18-canon6",
        "var-20",
        "var-25",
        "var-30-quodlibet",
        "aria-da-capo",
    ];

    /// Gate B/D (fixture-gated: run the gate-B batch encode first —
    /// `acoustics benchmark` over the two 16-bit WAV trees): author the
    /// qualified sidecar bound to EACH payload file, for both decode
    /// variants, into ~/navidrome/g27-derivatives/aux/, asserting the
    /// 60 B size and the binding's PASS/REJECT behavior per file.
    #[test]
    #[ignore] // fixture-gated: --release --locked g27_batch -- --ignored --nocapture
    fn g27_batch_sidecars() {
        let home = std::env::var("HOME").expect("HOME");
        let base = format!("{home}/navidrome/g27-derivatives");
        let mut count = 0u32;
        for variant in ["trunc", "dither"] {
            for track in TRACKS {
                let payload_path = format!("{base}/acoust-{variant}/{track}.acoust");
                let payload = std::fs::read(&payload_path)
                    .unwrap_or_else(|e| panic!("read {payload_path}: {e}"));
                let sha = crate::golden::sha256_for_aux(&payload);
                let binding = [
                    sha[0], sha[1], sha[2], sha[3], sha[4], sha[5], sha[6], sha[7],
                ];
                let sidecar = qualified_theta_gamma(binding).write();
                assert_eq!(sidecar.len(), 60, "{track}/{variant}: 60 B sidecar");
                let aux_dir = format!("{base}/aux/{variant}");
                std::fs::create_dir_all(&aux_dir).expect("mkdir aux");
                let out = format!("{aux_dir}/{track}.acaux");
                std::fs::write(&out, &sidecar).expect("write sidecar");
                // the CLI's exact path: parse + verify against the payload
                let handle = crate::aux::parse(&sidecar).expect("sidecar parses");
                let info = handle
                    .verify_binding(&payload)
                    .unwrap_or_else(|e| panic!("{track}/{variant}: {e}"));
                // cross-variant binding mismatch (the variant pair share NO bytes)
                let other = if variant == "trunc" {
                    "dither"
                } else {
                    "trunc"
                };
                let other_payload = std::fs::read(format!("{base}/acoust-{other}/{track}.acoust"))
                    .expect("the paired variant's payload");
                let rejected = handle.verify_binding(&other_payload).is_err();
                eprintln!(
                    "G27 sidecar {track}/{variant}: payload {} B (sha {}), 60 B sidecar, \
                     verify OK {} frames @ {} Hz, cross-variant rejected: {rejected}",
                    payload.len(),
                    &crate::golden::sha256_hex(&payload)[..16],
                    info.sample_count,
                    info.rate,
                );
                assert!(
                    rejected,
                    "{track}/{variant}: the paired payload must reject"
                );
                count += 1;
            }
        }
        assert_eq!(count, 24, "24 authoring receipts (12 tracks x 2 variants)");
    }
}
