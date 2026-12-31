//! Certificate behaviour, including the pre-registered kills.

use determinism_cert::base64;
use determinism_cert::cert;
use determinism_cert::envelope;
use determinism_cert::json::Json;
use determinism_cert::sha256::sha256_hex;

use float_rounding_cert::bits::{parse_canonical_hex, same_canonical_bits};
use float_rounding_cert::e4::{
    campaign, generate_inputs, input_digest, ORDERINGS_TESTED, RECORDED_CHUNKED_BITS,
    RECORDED_FIXED_BITS, RECORDED_INPUT_DIGEST,
};
use float_rounding_cert::residual::{
    check_enclosure, exact_sums, sequential_rounding_bound_width, SCALE_BITS,
};
use float_rounding_cert::verdict::Enclosure;
use float_rounding_cert::{issue, seal, verify, PREREG_SHA256};
use interval_core::Interval;

fn get_mut<'a>(document: &'a mut Json, key: &str) -> &'a mut Json {
    match document {
        Json::Obj(fields) => fields
            .iter_mut()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
            .unwrap_or_else(|| panic!("no field {key}")),
        _ => panic!("not an object"),
    }
}

fn reseal(document: Json) -> Json {
    seal(&document)
}

fn push_field(document: &mut Json, key: &str, value: Json) {
    match document {
        Json::Obj(fields) => fields.push((key.to_string(), value)),
        _ => panic!("not an object"),
    }
}

fn ordering_mut(document: &mut Json, index: usize) -> &mut Json {
    match get_mut(document, "orderings") {
        Json::Arr(items) => items
            .get_mut(index)
            .unwrap_or_else(|| panic!("no ordering {index}")),
        _ => panic!("orderings is not an array"),
    }
}

fn abs_f32_arm() -> Json {
    let bits = RECORDED_FIXED_BITS.to_le_bytes();
    let body = Json::Obj(vec![
        (
            "claim".into(),
            Json::Obj(vec![
                ("class".into(), Json::Str("bitwise".into())),
                ("bound".into(), Json::Null),
            ]),
        ),
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), Json::Str("smuggled-abs".into())),
                ("dtype".into(), Json::Str("f32".into())),
                ("count".into(), Json::Int(1)),
                ("by_construction".into(), Json::Bool(false)),
            ]),
        ),
        ("fixture_kind".into(), Json::Str("measured".into())),
        (
            "devices".into(),
            Json::Arr(vec![
                Json::Obj(vec![
                    ("id".into(), Json::Str("cpu-abs-a".into())),
                    ("platform".into(), Json::Str("cpu-rust".into())),
                    ("output_sha256".into(), Json::Str(sha256_hex(&bits))),
                    ("values_b64".into(), Json::Str(base64::encode(&bits))),
                ]),
                Json::Obj(vec![
                    ("id".into(), Json::Str("cpu-abs-b".into())),
                    ("platform".into(), Json::Str("cpu-rust".into())),
                    ("output_sha256".into(), Json::Str(sha256_hex(&bits))),
                    ("values_b64".into(), Json::Str(base64::encode(&bits))),
                ]),
            ]),
        ),
    ]);
    let (issued, _) = cert::issue(&body).expect("bitwise f32 arm issues");
    let (mut statement, _) = envelope::open_envelope(&issued).expect("the arm envelope opens");
    let predicate = get_mut(&mut statement, "predicate");
    let claim = get_mut(predicate, "claim");
    *get_mut(claim, "class") = Json::Str("abs".into());
    *get_mut(claim, "bound") = Json::Str("0".into());
    let (resealed, _) = envelope::seal(&statement);
    resealed
}

#[test]
fn prereg_digest_matches_the_frozen_file() {
    let bytes = std::fs::read("PREREG.md").expect("PREREG.md");
    let digest = sha256_hex(&bytes);
    assert_eq!(digest, PREREG_SHA256);
}

#[test]
fn the_seeds_reproduce_the_e4_input_and_the_two_documented_orders() {
    let x = generate_inputs();
    assert_eq!(x.len(), 1 << 20);
    assert_eq!(input_digest(&x), RECORDED_INPUT_DIGEST);
    let c = campaign();
    assert_eq!(c.input_digest, RECORDED_INPUT_DIGEST);
    assert_eq!(c.reference_bits(), RECORDED_FIXED_BITS);
    assert_eq!(c.chunked_bits(), RECORDED_CHUNKED_BITS);
    assert!(
        c.control_discriminates,
        "K-CTRL: the E4 control must discriminate"
    );
    assert_eq!(c.orderings.len() as u64, ORDERINGS_TESTED);
    assert_eq!(c.differing.denominator(), 21);
    assert_eq!(c.distinct.denominator(), 21);
}

#[test]
fn hex_width_is_not_a_device_disagreement() {
    assert!(same_canonical_bits("00000000c412e99c", "c412e99c").unwrap());
    assert!(same_canonical_bits("00000000c412e998", "c412e998").unwrap());
    assert_eq!(parse_canonical_hex("00000000c412e99c").unwrap(), 0xc412e99c);
    assert!(!same_canonical_bits("c412e99c", "c412e998").unwrap());
}

#[test]
fn the_genuine_record_verifies_and_the_control_fails_bitwise() {
    let certificate = issue().expect("the E4 record issues");
    let report = verify(&certificate);
    assert!(report.accepted(), "refused: {}", report.detail());
    assert!(report.control_discriminates());
    let derivation = report.derivation().expect("derivation");
    assert_eq!(derivation.pinned_class.as_str(), "bitwise");
    assert_eq!(derivation.unpinned_bitwise_class.as_str(), "FAIL");
    assert_eq!(derivation.order_sensitivity.denominator(), 21);
    let summary = report.summary();
    assert!(
        summary.contains("/21") || summary.contains("of 21"),
        "summary must print the denominator: {summary}"
    );
    assert!(summary.contains("claim A"));
    assert!(!summary.to_ascii_lowercase().contains("understanding-per"));
}

#[test]
fn a_tampered_integrity_digest_is_refused() {
    let mut certificate = issue().expect("issue");
    let integrity = get_mut(&mut certificate, "integrity");
    let digest = get_mut(integrity, "payload_sha256");
    *digest = Json::Str("00".repeat(32));
    let report = verify(&certificate);
    assert!(!report.accepted());
}

#[test]
fn k_o1_a_bitwise_pass_on_the_unpinned_pair_is_refused() {
    let mut certificate = issue().expect("issue");
    // Forge a vacuous certifier: both control observations carry O0 bits,
    // and the bitwise arm is re-issued so it PASSes.
    let o0 = RECORDED_FIXED_BITS.to_le_bytes();
    let body = Json::Obj(vec![
        (
            "claim".into(),
            Json::Obj(vec![
                ("class".into(), Json::Str("bitwise".into())),
                ("bound".into(), Json::Null),
            ]),
        ),
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), Json::Str("vacuous-unpinned".into())),
                ("dtype".into(), Json::Str("f32".into())),
                ("count".into(), Json::Int(1)),
                ("by_construction".into(), Json::Bool(false)),
            ]),
        ),
        ("fixture_kind".into(), Json::Str("measured".into())),
        (
            "devices".into(),
            Json::Arr(vec![
                Json::Obj(vec![
                    ("id".into(), Json::Str("cpu-o0".into())),
                    ("platform".into(), Json::Str("cpu-rust".into())),
                    ("output_sha256".into(), Json::Str(sha256_hex(&o0))),
                    ("values_b64".into(), Json::Str(base64::encode(&o0))),
                ]),
                Json::Obj(vec![
                    ("id".into(), Json::Str("cpu-o1".into())),
                    ("platform".into(), Json::Str("cpu-rust".into())),
                    ("output_sha256".into(), Json::Str(sha256_hex(&o0))),
                    ("values_b64".into(), Json::Str(base64::encode(&o0))),
                ]),
            ]),
        ),
    ]);
    let (issued, _) = cert::issue(&body).expect("vacuous arm issues");
    let vacuous = cert::verify(&issued);
    assert_eq!(vacuous.decision.as_deref(), Some("PASS"));
    let arms = get_mut(&mut certificate, "arms");
    *get_mut(arms, "unpinned_control_bitwise") = issued;
    let sealed = reseal(certificate);
    let report = verify(&sealed);
    assert!(
        !report.accepted(),
        "K-O1: a bitwise PASS on the unpinned pair must be refused"
    );
}

#[test]
fn k_s3_an_unscaled_enclosure_is_refused() {
    let mut certificate = issue().expect("issue");
    let residual = get_mut(&mut certificate, "residual");
    let enclosure = get_mut(residual, "enclosure");
    *get_mut(enclosure, "scale") = Json::Str("1".into());
    *get_mut(enclosure, "scale_bits") = Json::Int(0);
    let sealed = reseal(certificate);
    let report = verify(&sealed);
    assert!(
        !report.accepted(),
        "K-S3: unscaled enclosure must be refused"
    );
}

#[test]
fn k_s1_ieee_full_conformance_wording_is_refused() {
    let mut certificate = issue().expect("issue");
    let verdict = get_mut(&mut certificate, "verdict");
    *get_mut(verdict, "honest_default") = Json::Str("full IEEE 754-2019 conformance".into());
    let sealed = reseal(certificate);
    let report = verify(&sealed);
    assert!(
        !report.accepted(),
        "K-S1: IEEE-full wording must be refused"
    );
}

#[test]
fn k_a1_claim_b_as_the_result_is_refused() {
    let mut certificate = issue().expect("issue");
    let verdict = get_mut(&mut certificate, "verdict");
    *get_mut(verdict, "claim_b") = Json::Str("understanding-per-compute".into());
    let sealed = reseal(certificate);
    let report = verify(&sealed);
    assert!(
        !report.accepted(),
        "K-A1: claim B as the result must be refused"
    );
}

#[test]
fn a_missing_spec_field_is_refused() {
    let mut certificate = issue().expect("issue");
    let spec = get_mut(&mut certificate, "spec_pinned");
    *get_mut(spec, "rounding") = Json::Str("".into());
    let sealed = reseal(certificate);
    let report = verify(&sealed);
    assert!(!report.accepted());
}

#[test]
fn stored_order_sensitivity_without_rederivation_is_refused() {
    let mut certificate = issue().expect("issue");
    let residual = get_mut(&mut certificate, "residual");
    *get_mut(residual, "orderings_differing_from_reference_over_tested") = Json::Str("0/21".into());
    let sealed = reseal(certificate);
    let report = verify(&sealed);
    assert!(!report.accepted());
}

#[test]
fn pinned_arm_envelope_opens() {
    let certificate = issue().expect("issue");
    let arm = certificate
        .get("arms")
        .and_then(|a| a.get("pinned_o0"))
        .cloned()
        .expect("pinned arm");
    let (statement, _) = envelope::open_envelope(&arm).expect("opens");
    assert!(statement.get("predicate").is_some());
    let report = cert::verify(&arm);
    assert!(report.ok, "{:?}", report.errors);
    assert_eq!(report.decision.as_deref(), Some("PASS"));
}

#[test]
fn k_ctrl_the_e4_control_must_discriminate() {
    let c = campaign();
    assert_ne!(
        c.reference_bits(),
        c.chunked_bits(),
        "K-CTRL: O0 bits and O1 bits must differ on this input"
    );
    assert!(c.control_discriminates);
    let mut certificate = issue().expect("issue");
    let verdict = get_mut(&mut certificate, "verdict");
    *get_mut(verdict, "control_discriminates") = Json::Bool(false);
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-CTRL: a stored verdict that says the control did not discriminate must be refused"
    );
}

#[test]
fn k_o2_order_sensitivity_without_the_frozen_denominator_is_refused() {
    let mut certificate = issue().expect("issue");
    let residual = get_mut(&mut certificate, "residual");
    *get_mut(residual, "orderings_differing_from_reference_over_tested") = Json::Str("8".into());
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-O2: order-sensitivity printed without / 21 must be refused"
    );

    let mut certificate = issue().expect("issue");
    let residual = get_mut(&mut certificate, "residual");
    *get_mut(residual, "orderings_tested") = Json::Str("2".into());
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-O2: a changed ordering denominator must be refused"
    );
}

#[test]
fn k_o3_float64_ulps_are_refused_as_float32_ulps() {
    let mut certificate = issue().expect("issue");
    let residual = get_mut(&mut certificate, "residual");
    *get_mut(residual, "ulp_unit") = Json::Str("float64".into());
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-O3: a float64 ulp unit must be refused"
    );

    let mut certificate = issue().expect("issue");
    let ordering = ordering_mut(&mut certificate, 1);
    *get_mut(ordering, "float32_ulp_from_O0") = Json::Str("2.14748e9".into());
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-O3: 2.14748e9 printed as a float32 ulp must be refused"
    );
}

#[test]
fn k_o4_a_vacuous_enclosure_is_refused() {
    let inputs = generate_inputs();
    let (_exact_sum, sum_abs) = exact_sums(&inputs).expect("exact sums");
    let bound_width =
        sequential_rounding_bound_width(inputs.len(), sum_abs).expect("rounding bound");

    let enclosure = Enclosure {
        low: i128::MIN,
        high: i128::MAX,
        scale_bits: SCALE_BITS,
    };
    let err = check_enclosure(
        &enclosure,
        Interval::entire(),
        &[RECORDED_FIXED_BITS, RECORDED_CHUNKED_BITS],
        bound_width,
    )
    .expect_err("K-O4: an entire enclosure must be refused");
    assert!(
        err.contains("vacuous") || err.contains("entire"),
        "K-O4: {err}"
    );

    let wide = Enclosure {
        low: -1_000_000_000_000_000,
        high: 1_000_000_000_000_000,
        scale_bits: SCALE_BITS,
    };
    let interval = Interval::new(wide.low, wide.high).expect("wide interval");
    let err = check_enclosure(
        &wide,
        interval,
        &[RECORDED_FIXED_BITS, RECORDED_CHUNKED_BITS],
        bound_width,
    )
    .expect_err("K-O4: an enclosure wider than the rounding bound must be refused");
    assert!(err.contains("vacuous"), "K-O4: {err}");
}

#[test]
fn k_r1_hex_width_is_canonical_and_a_real_disagreement_is_kept() {
    assert!(same_canonical_bits("00000000c412e99c", "c412e99c").unwrap());
    assert!(!same_canonical_bits("00000000c412e99c", "c412e998").unwrap());

    let mut certificate = issue().expect("issue");
    let ordering = ordering_mut(&mut certificate, 0);
    *get_mut(ordering, "bits") = Json::Str("00000000c412e99c".into());
    let report = verify(&reseal(certificate));
    assert!(
        report.accepted(),
        "K-R1: a 16-digit print of the same bits is not a disagreement: {}",
        report.detail()
    );

    let mut certificate = issue().expect("issue");
    let ordering = ordering_mut(&mut certificate, 1);
    *get_mut(ordering, "bits") = Json::Str("00000000c412e99c".into());
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-R1: a real bit disagreement must not be ignored after canonicalisation"
    );
}

#[test]
fn k_s2_an_f32_abs_arm_is_refused() {
    let mut certificate = issue().expect("issue");
    let arms = get_mut(&mut certificate, "arms");
    push_field(arms, "smuggled_abs", abs_f32_arm());
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-S2: an f32 abs arm must be refused; E070 is not a PASS"
    );
    assert!(
        report.detail().contains("K-S2") || report.detail().contains("E070"),
        "{}",
        report.detail()
    );
}

#[test]
fn k_s4_certify_block_cited_as_a_reduction_certificate_is_refused() {
    let mut certificate = issue().expect("issue");
    push_field(
        &mut certificate,
        "front_door",
        Json::Str("fidelity-cert certify_block".into()),
    );
    let report = verify(&reseal(certificate));
    assert!(
        !report.accepted(),
        "K-S4: certify_block cited as a reduction certificate must be refused"
    );
}

#[test]
fn the_crate_forbids_unsafe_code_and_declares_its_msrv() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("the manifest reads");
    assert!(manifest.contains("rust-version = \"1.75\""), "{manifest}");
    let lib = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .expect("the library reads");
    assert!(lib.contains("#![forbid(unsafe_code)]"), "{lib}");
}
