//! Additive 0.2.0 arms. The published 0.1.0 suite is not edited.

use float_rounding_cert::e4::{
    campaign, generate_inputs, reduce_chunked, reduce_fixed, reduce_pairwise, reduce_reverse,
    reduce_sequential, RECORDED_CHUNKED_BITS, RECORDED_FIXED_BITS,
};
use float_rounding_cert::flops::{canonical_record, counted_bits, counts, derive_twice};
use float_rounding_cert::r2::{fixture as r2_fixture, generate_r2, R2_SEED};
use float_rounding_cert::testfloat::{compare, parse_cases, vectors_digest, CASES, VECTORS};
use float_rounding_cert::wrong::{fixture as wrong_fixture, forged_pass_refused};
use float_rounding_cert::{issue, seal, verify, GPU_REPLAY, PREREG_020_SHA256, PREREG_SHA256};

#[test]
fn prereg_020_digest_matches_the_frozen_file() {
    let bytes = std::fs::read("PRE-REGISTRATION.md").expect("PRE-REGISTRATION.md");
    let digest = determinism_cert::sha256::sha256_hex(&bytes);
    assert_eq!(digest, PREREG_020_SHA256);
    let legacy = std::fs::read("PREREG.md").expect("PREREG.md");
    assert_eq!(determinism_cert::sha256::sha256_hex(&legacy), PREREG_SHA256);
}

#[test]
fn k_ctrl_e4_control_still_discriminates_with_both_denominators() {
    let c = campaign();
    assert_eq!(c.reference_bits(), RECORDED_FIXED_BITS);
    assert_eq!(c.chunked_bits(), RECORDED_CHUNKED_BITS);
    assert_ne!(c.reference_bits(), c.chunked_bits());
    assert_eq!(c.differing.as_ratio(), "8/21");
    assert_eq!(c.distinct.as_ratio(), "6/21");
    println!(
        "orderings_differing_from_reference / 21 = {}",
        c.differing.as_ratio()
    );
    println!("distinct_bit_patterns / 21 = {}", c.distinct.as_ratio());
}

#[test]
fn k_r2_second_fixture_is_decided_with_denominators() {
    assert_eq!(R2_SEED, 0xA11C_E000_F10A_7002);
    let fix = r2_fixture();
    assert!(f32::from_bits(fix.order_a_bits).is_finite());
    assert!(f32::from_bits(fix.order_b_bits).is_finite());
    assert_eq!(fix.differing.denominator(), 2);
    assert_eq!(fix.distinct.denominator(), 2);
    println!(
        "r2_orders_differing_from_reference / 2 = {}",
        fix.differing.as_ratio()
    );
    println!("r2_distinct_bit_patterns / 2 = {}", fix.distinct.as_ratio());
    let again = r2_fixture();
    assert_eq!(fix, again);
}

#[test]
fn k_flop_counts_rederived_twice_are_byte_identical() {
    let (a, b) = derive_twice();
    assert_eq!(a.as_bytes(), b.as_bytes(), "K-FLOP: records differ");
    assert_eq!(a.lines().count(), 7);
    let counts = counts();
    assert_eq!(counts.len(), 7);
    for count in &counts {
        assert!(
            count.as_ratio().contains('/'),
            "K-FLOP: {} printed without a denominator",
            count.id
        );
        println!("{} {}", count.id, count.as_ratio());
    }
    assert_eq!(canonical_record(&counts), a);

    let e4 = generate_inputs();
    let r2 = generate_r2();
    let named = [
        reduce_fixed(&e4).to_bits(),
        reduce_chunked(&e4).to_bits(),
        reduce_sequential(&e4).to_bits(),
        reduce_reverse(&e4).to_bits(),
        reduce_pairwise(&e4).to_bits(),
        reduce_sequential(&r2).to_bits(),
        reduce_pairwise(&r2).to_bits(),
    ];
    assert_eq!(counted_bits(), named);
}

#[test]
fn k_wrong_planted_fixture_fails_and_forged_pass_is_refused() {
    let fix = wrong_fixture();
    assert_ne!(fix.planted_bits, fix.pinned_bits);
    assert_eq!(fix.decision.as_str(), "FAIL");
    assert!(forged_pass_refused(&fix));
    println!(
        "planted wrong-rounding FAIL certifiable 1/1; forged PASS refused 1/1; pinned {:08x} planted {:08x}",
        fix.pinned_bits, fix.planted_bits
    );
}

#[test]
fn k_tf_every_pinned_case_is_compared_and_the_planted_vector_fails() {
    assert_eq!(
        vectors_digest(),
        float_rounding_cert::testfloat::VECTORS_SHA256
    );
    let cases = parse_cases(VECTORS).expect("pinned vectors parse");
    assert_eq!(cases.len() as u64, CASES);
    let report = compare().expect("TestFloat comparison");
    assert_eq!(report.cases, CASES);
    assert_eq!(report.bits_agree.denominator(), CASES);
    assert_eq!(report.flags_agree.denominator(), CASES);
    assert_eq!(report.planted_fail.as_ratio(), "1/1");
    println!(
        "testfloat_result_bits_agree / cases_checked = {}",
        report.bits_agree.as_ratio()
    );
    println!(
        "testfloat_flag_agree / cases_checked = {}",
        report.flags_agree.as_ratio()
    );
}

#[test]
fn k_gpu_replay_stays_could_not_look() {
    let certificate = issue().expect("issue");
    let gpu = certificate
        .get("arms_020")
        .and_then(|a| a.get("gpu_replay"))
        .and_then(|v| v.as_str());
    assert_eq!(gpu, Some(GPU_REPLAY));
    assert_eq!(GPU_REPLAY, "CouldNotLook");
    let report = verify(&certificate);
    assert!(report.accepted(), "{}", report.detail());
}

#[test]
fn a_forged_gpu_replay_pass_is_refused() {
    let mut certificate = issue().expect("issue");
    let arms = match &mut certificate {
        determinism_cert::json::Json::Obj(fields) => fields
            .iter_mut()
            .find(|(k, _)| k == "arms_020")
            .map(|(_, v)| v)
            .expect("arms_020"),
        _ => panic!("certificate is not an object"),
    };
    match arms {
        determinism_cert::json::Json::Obj(fields) => {
            let gpu = fields
                .iter_mut()
                .find(|(k, _)| k == "gpu_replay")
                .map(|(_, v)| v)
                .expect("gpu_replay");
            *gpu = determinism_cert::json::Json::Str("PASS".into());
        }
        _ => panic!("arms_020 is not an object"),
    }
    let report = verify(&seal(&certificate));
    assert!(
        !report.accepted(),
        "K-GPU: a forged GPU PASS must be refused"
    );
}

#[test]
fn the_020_certificate_rederives() {
    let certificate = issue().expect("issue");
    let report = verify(&certificate);
    assert!(report.accepted(), "{}", report.detail());
    let summary = report.summary();
    assert!(summary.contains("8/21"), "{summary}");
    assert!(summary.contains("/2"), "{summary}");
    assert!(summary.contains("CouldNotLook"), "{summary}");
}
