//! Issue and verify: search is untrusted, check re-derives.

use determinism_cert::base64;
use determinism_cert::cert;
use determinism_cert::envelope;
use determinism_cert::json::{parse_json, Json};
use determinism_cert::sha256::sha256_hex;
use honest_core::{Refusal, Verdict};

use crate::bits::{hex8, parse_canonical_hex};
use crate::e4::{
    campaign, generate_inputs, Campaign, ORDERINGS_TESTED, RECORDED_CHUNKED_BITS,
    RECORDED_FIXED_BITS, RECORDED_INPUT_DIGEST,
};
use crate::flops::{counted_bits, counts, derive_twice};
use crate::r2::fixture as r2_fixture;
use crate::residual::{
    check_enclosure, dyadic_expansion_digest, exact_sums, observation_enclosure,
    sequential_rounding_bound_width, SCALE_BITS,
};
use crate::spec::{refuses_overclaim, SchedulePin, Spec};
use crate::testfloat::compare as testfloat_compare;
use crate::verdict::{ClaimClass, Derivation, Rate};
use crate::wrong::{fixture as wrong_fixture, forged_pass_refused};
use crate::{GPU_REPLAY, PREREG_020_SHA256, PREREG_SHA256};

pub use crate::verdict::Report;

/// Schema tag.
pub const SCHEMA: &str = "float-rounding-cert/1";

const INTEGRITY_DOMAIN: &[u8] = b"float-rounding-cert/1";
const DEVICE: &str = "NVIDIA GeForce RTX 4050 Laptop GPU";
const CLAIM_A: &str =
    "claim A: validity / reproducibility-per-FLOP; a stranger re-derives the verdict";

struct RefusalInfo {
    why: Refusal,
    detail: String,
}

fn refuse(why: Refusal, detail: impl Into<String>) -> RefusalInfo {
    RefusalInfo {
        why,
        detail: detail.into(),
    }
}

fn observation(id: &str, platform: &str, bits: u32) -> Json {
    let bytes = bits.to_le_bytes();
    Json::Obj(vec![
        ("id".into(), Json::Str(id.to_string())),
        ("platform".into(), Json::Str(platform.to_string())),
        ("output_sha256".into(), Json::Str(sha256_hex(&bytes))),
        ("values_b64".into(), Json::Str(base64::encode(&bytes))),
    ])
}

fn claim_json(class: &str, bound: Option<&str>) -> Json {
    Json::Obj(vec![
        ("class".into(), Json::Str(class.to_string())),
        (
            "bound".into(),
            match bound {
                Some(text) => Json::Str(text.to_string()),
                None => Json::Null,
            },
        ),
    ])
}

fn predicate(class: &str, bound: Option<&str>, name: &str, devices: Vec<Json>) -> Json {
    Json::Obj(vec![
        ("claim".into(), claim_json(class, bound)),
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), Json::Str(name.to_string())),
                ("dtype".into(), Json::Str("f32".into())),
                ("count".into(), Json::Int(1)),
                ("by_construction".into(), Json::Bool(false)),
            ]),
        ),
        ("fixture_kind".into(), Json::Str("measured".into())),
        ("devices".into(), Json::Arr(devices)),
    ])
}

fn issue_arm(body: Json) -> Result<Json, String> {
    let (issued, _) = cert::issue(&body)?;
    Ok(issued)
}

fn spec_json(spec: &Spec) -> Json {
    Json::Obj(vec![
        ("format".into(), Json::Str(spec.format.clone())),
        ("rounding".into(), Json::Str(spec.rounding.clone())),
        ("fma".into(), Json::Str(spec.fma.clone())),
        (
            "schedule".into(),
            Json::Str(spec.schedule_name().to_string()),
        ),
        ("accumulator".into(), Json::Str(spec.accumulator.clone())),
        (
            "exceptional_policy".into(),
            Json::Str(spec.exceptional_policy.clone()),
        ),
        (
            "reference_relation".into(),
            Json::Str(spec.reference_relation.clone()),
        ),
    ])
}

fn parse_spec(value: &Json) -> Result<Spec, RefusalInfo> {
    let get = |key: &str| -> Result<String, RefusalInfo> {
        value
            .get(key)
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .ok_or_else(|| refuse(Refusal::Malformed, format!("spec.{key} is missing")))
    };
    let schedule = match get("schedule")?.as_str() {
        "pinned" => SchedulePin::Pinned,
        "unpinned" => SchedulePin::Unpinned,
        other => {
            return Err(refuse(
                Refusal::Malformed,
                format!("spec.schedule must be pinned or unpinned, got {other}"),
            ))
        }
    };
    let spec = Spec {
        format: get("format")?,
        rounding: get("rounding")?,
        fma: get("fma")?,
        schedule,
        accumulator: get("accumulator")?,
        exceptional_policy: get("exceptional_policy")?,
        reference_relation: get("reference_relation")?,
    };
    if let Some(missing) = spec.missing_field() {
        return Err(refuse(
            Refusal::Malformed,
            format!("spec.{missing} is missing"),
        ));
    }
    if spec.format != "binary32" {
        return Err(refuse(
            Refusal::Malformed,
            "this prototype certifies binary32 only",
        ));
    }
    Ok(spec)
}

fn ulp_diameter(campaign: &Campaign) -> Result<u64, String> {
    let mut keys = Vec::new();
    for obs in &campaign.orderings {
        keys.push(crate::bits::finite_order_key(obs.bits)?);
    }
    keys.push(crate::bits::finite_order_key(RECORDED_FIXED_BITS)?);
    keys.push(crate::bits::finite_order_key(RECORDED_CHUNKED_BITS)?);
    let min = *keys.iter().min().unwrap();
    let max = *keys.iter().max().unwrap();
    Ok(max.abs_diff(min))
}

fn build_document(campaign: &Campaign) -> Result<Json, String> {
    if campaign.input_digest != RECORDED_INPUT_DIGEST {
        return Err(format!(
            "input digest {:016x} does not match the E4 record {RECORDED_INPUT_DIGEST:016x}",
            campaign.input_digest
        ));
    }
    if campaign.reference_bits() != RECORDED_FIXED_BITS {
        return Err(format!(
            "O0 bits {} do not match the E4 record {}",
            hex8(campaign.reference_bits()),
            hex8(RECORDED_FIXED_BITS)
        ));
    }
    if campaign.chunked_bits() != RECORDED_CHUNKED_BITS {
        return Err(format!(
            "O1 bits {} do not match the E4 record {}",
            hex8(campaign.chunked_bits()),
            hex8(RECORDED_CHUNKED_BITS)
        ));
    }
    if !campaign.control_discriminates {
        return Err("K-CTRL: the E4 control did not discriminate".into());
    }

    let inputs = generate_inputs();
    let (exact_sum, sum_abs) = exact_sums(&inputs)?;
    let bound_width = sequential_rounding_bound_width(inputs.len(), sum_abs)?;
    let observed_bits: Vec<u32> = campaign.orderings.iter().map(|o| o.bits).collect();
    let (enclosure, interval) = observation_enclosure(&observed_bits)?;
    check_enclosure(&enclosure, interval, &observed_bits, bound_width)?;
    let expansion = dyadic_expansion_digest(&inputs);

    let pinned_devices = vec![
        observation("cpu-o0", "cpu-rust", campaign.reference_bits()),
        observation("recorded-gpu-o0", "cuda-sm_89", RECORDED_FIXED_BITS),
    ];
    let pinned_env = issue_arm(predicate(
        "bitwise",
        None,
        "e4-float-reduction-pinned-o0",
        pinned_devices,
    ))?;

    let unpinned_devices = vec![
        observation("cpu-o0", "cpu-rust", campaign.reference_bits()),
        observation("cpu-o1", "cpu-rust", campaign.chunked_bits()),
        observation("recorded-gpu-o0", "cuda-sm_89", RECORDED_FIXED_BITS),
        observation("recorded-gpu-o1", "cuda-sm_89", RECORDED_CHUNKED_BITS),
    ];
    let unpinned_bitwise_env = issue_arm(predicate(
        "bitwise",
        None,
        "e4-float-reduction-unpinned-control",
        unpinned_devices.clone(),
    ))?;

    let ulp_bound = ulp_diameter(campaign)?.to_string();
    let mut unpinned_ulp_devices = Vec::new();
    for obs in &campaign.orderings {
        unpinned_ulp_devices.push(observation(
            &format!("cpu-{}", obs.id.to_ascii_lowercase()),
            "cpu-rust",
            obs.bits,
        ));
    }
    unpinned_ulp_devices.push(observation(
        "recorded-gpu-o0",
        "cuda-sm_89",
        RECORDED_FIXED_BITS,
    ));
    unpinned_ulp_devices.push(observation(
        "recorded-gpu-o1",
        "cuda-sm_89",
        RECORDED_CHUNKED_BITS,
    ));
    let unpinned_ulp_env = issue_arm(predicate(
        "ulp",
        Some(&ulp_bound),
        "e4-float-reduction-unpinned-21",
        unpinned_ulp_devices,
    ))?;

    let pinned_report = cert::verify(&pinned_env);
    if pinned_report.decision.as_deref() != Some("PASS") {
        return Err("pinned O0 arm did not re-derive PASS".into());
    }
    let control_report = cert::verify(&unpinned_bitwise_env);
    if control_report.decision.as_deref() != Some("FAIL") {
        return Err("K-O1: unpinned O0/O1 bitwise arm did not re-derive FAIL".into());
    }
    let ulp_report = cert::verify(&unpinned_ulp_env);
    if ulp_report.decision.as_deref() != Some("PASS") {
        return Err(format!(
            "unpinned ulp arm did not re-derive PASS: {:?}",
            ulp_report.errors
        ));
    }

    let mut ordering_json = Vec::new();
    for obs in &campaign.orderings {
        ordering_json.push(Json::Obj(vec![
            ("id".into(), Json::Str(obs.id.clone())),
            ("schedule".into(), Json::Str(obs.schedule.clone())),
            ("bits".into(), Json::Str(hex8(obs.bits))),
            (
                "float32_ulp_from_O0".into(),
                Json::Str(obs.ulp_from_reference.to_string()),
            ),
        ]));
    }

    let determined = Json::Obj(vec![
        (
            "pinned_schedule_bits".into(),
            Json::Str(hex8(campaign.reference_bits())),
        ),
        (
            "dyadic_expansion_digest".into(),
            Json::Str(expansion.clone()),
        ),
        (
            "input_digest_fnv1a64".into(),
            Json::Str(format!("{:016x}", campaign.input_digest)),
        ),
        (
            "exact_sum_scale_units".into(),
            Json::Str(exact_sum.to_string()),
        ),
        (
            "schedule".into(),
            Json::Str("pinned-O0-and-unpinned-campaign".into()),
        ),
    ]);

    let residual = Json::Obj(vec![
        (
            "rounding_bound_width_scale_units".into(),
            Json::Str(bound_width.to_string()),
        ),
        (
            "rounding_bound_model".into(),
            Json::Str("((1+u)^d - 1) * sum_abs, d = n-1, u = 2^-24, outward".into()),
        ),
        (
            "enclosure".into(),
            Json::Obj(vec![
                ("low".into(), Json::Str(enclosure.low.to_string())),
                ("high".into(), Json::Str(enclosure.high.to_string())),
                ("scale".into(), Json::Str(format!("2^-{SCALE_BITS}"))),
                ("scale_bits".into(), Json::Int(i128::from(SCALE_BITS))),
            ]),
        ),
        (
            "orderings_differing_from_reference".into(),
            Json::Str(campaign.differing.numerator().to_string()),
        ),
        (
            "orderings_tested".into(),
            Json::Str(campaign.differing.denominator().to_string()),
        ),
        (
            "orderings_differing_from_reference_over_tested".into(),
            Json::Str(campaign.differing.as_ratio()),
        ),
        (
            "distinct_bit_patterns".into(),
            Json::Str(campaign.distinct.numerator().to_string()),
        ),
        (
            "distinct_bit_patterns_over_tested".into(),
            Json::Str(campaign.distinct.as_ratio()),
        ),
        ("ulp_unit".into(), Json::Str("float32".into())),
        ("ulp_diameter_float32".into(), Json::Str(ulp_bound.clone())),
        (
            "max_float32_ulp_from_O0".into(),
            Json::Str(
                campaign
                    .orderings
                    .iter()
                    .map(|o| o.ulp_from_reference)
                    .max()
                    .unwrap_or(0)
                    .to_string(),
            ),
        ),
    ]);

    let verdict = Json::Obj(vec![
        (
            "pinned_class".into(),
            Json::Str(ClaimClass::Bitwise.as_str().into()),
        ),
        (
            "unpinned_bitwise_class".into(),
            Json::Str(ClaimClass::Fail.as_str().into()),
        ),
        (
            "unpinned_class".into(),
            Json::Str(ClaimClass::Ulp.as_str().into()),
        ),
        ("control_discriminates".into(), Json::Bool(true)),
        (
            "order_sensitivity".into(),
            Json::Str(campaign.differing.as_ratio()),
        ),
        ("honest_default".into(), Json::Str(CLAIM_A.into())),
        ("claim_b".into(), Json::Str("not claimed".into())),
    ]);

    Ok(Json::Obj(vec![
        ("schema".into(), Json::Str(SCHEMA.into())),
        ("prereg_sha256".into(), Json::Str(PREREG_SHA256.into())),
        ("device".into(), Json::Str(DEVICE.into())),
        ("spec_pinned".into(), spec_json(&Spec::pinned_e4())),
        ("spec_unpinned".into(), spec_json(&Spec::unpinned_e4())),
        (
            "artefact".into(),
            Json::Obj(vec![
                (
                    "kernel".into(),
                    Json::Str("e4-float-reduction".into()),
                ),
                (
                    "source".into(),
                    Json::Str("breakthroughs/rnd/gpu-mma-roofline/".into()),
                ),
                (
                    "n".into(),
                    Json::Int(inputs.len() as i128),
                ),
            ]),
        ),
        ("determined".into(), determined),
        ("residual".into(), residual),
        ("orderings".into(), Json::Arr(ordering_json)),
        (
            "arms".into(),
            Json::Obj(vec![
                ("pinned_o0".into(), pinned_env),
                ("unpinned_control_bitwise".into(), unpinned_bitwise_env),
                ("unpinned_campaign_ulp".into(), unpinned_ulp_env),
            ]),
        ),
        (
            "control".into(),
            Json::Obj(vec![
                ("name".into(), Json::Str("E4-order-sensitive-reduction".into())),
                (
                    "recipe".into(),
                    Json::Str("O0 fixed strided versus O1 chunked contiguous".into()),
                ),
                ("must_discriminate".into(), Json::Bool(true)),
                (
                    "o0_bits".into(),
                    Json::Str(hex8(campaign.reference_bits())),
                ),
                (
                    "o1_bits".into(),
                    Json::Str(hex8(campaign.chunked_bits())),
                ),
            ]),
        ),
        ("verdict".into(), verdict),
        (
            "non_claims".into(),
            Json::Arr(vec![
                Json::Str("Full IEEE 754-2019 conformance is not established.".into()),
                Json::Str("Compiler correctness is not established.".into()),
                Json::Str("Hardware correctness is not established.".into()),
                Json::Str("One card, one input, until remeasured.".into()),
                Json::Str("interval-core endpoints are integers; the enclosure is in a named scaled domain.".into()),
                Json::Str("determinism-cert 0.1.4 returns E070 on f32/f64 abs.".into()),
                Json::Str("fidelity-cert certify_block is a GGUF block certificate, not a reduction certificate.".into()),
                Json::Str("Understanding-per-compute is not claimed. Default is claim A.".into()),
            ]),
        ),
        (
            "claim_a".into(),
            Json::Obj(vec![
                (
                    "numerator_note".into(),
                    Json::Str("spec clauses re-derived, plus the control discriminating".into()),
                ),
                (
                    "work_units".into(),
                    Json::Str(format!(
                        "orderings_evaluated {}",
                        Rate::new(ORDERINGS_TESTED, ORDERINGS_TESTED).as_ratio()
                    )),
                ),
                (
                    "flops".into(),
                    Json::Str(flop_claim_text()?),
                ),
            ]),
        ),
        ("prereg_020_sha256".into(), Json::Str(PREREG_020_SHA256.into())),
        ("arms_020".into(), arms_020_json()?),
    ]))
}

fn flop_claim_text() -> Result<String, String> {
    let counts = counts();
    let mut parts = Vec::new();
    for count in &counts {
        parts.push(format!("{} {}", count.id, count.as_ratio()));
    }
    Ok(parts.join("; "))
}

fn arms_020_json() -> Result<Json, String> {
    let r2 = r2_fixture();
    let (record_a, record_b) = derive_twice();
    if record_a != record_b {
        return Err("K-FLOP: the two FLOP records differ".into());
    }
    let tf = testfloat_compare()?;
    let wrong = wrong_fixture();
    if wrong.decision != crate::verdict::ClaimClass::Fail {
        return Err("K-WRONG: planted wrong-rounding bits did not FAIL".into());
    }
    if !forged_pass_refused(&wrong) {
        return Err("K-WRONG: forged PASS on the planted bits was not refused".into());
    }
    let bits = counted_bits();
    let named = [
        crate::e4::reduce_fixed(&crate::e4::generate_inputs()).to_bits(),
        crate::e4::reduce_chunked(&crate::e4::generate_inputs()).to_bits(),
        crate::e4::reduce_sequential(&crate::e4::generate_inputs()).to_bits(),
        crate::e4::reduce_reverse(&crate::e4::generate_inputs()).to_bits(),
        crate::e4::reduce_pairwise(&crate::e4::generate_inputs()).to_bits(),
        crate::e4::reduce_sequential(&crate::r2::generate_r2()).to_bits(),
        crate::e4::reduce_pairwise(&crate::r2::generate_r2()).to_bits(),
    ];
    if bits != named {
        return Err("FLOP counters disagree with the named reduction bits".into());
    }

    let mut flop_json = Vec::new();
    for count in counts() {
        flop_json.push(Json::Obj(vec![
            ("id".into(), Json::Str(count.id.to_string())),
            ("flops".into(), Json::Str(count.flops.to_string())),
            (
                "flops_over_additions_counted".into(),
                Json::Str(count.as_ratio()),
            ),
        ]));
    }

    Ok(Json::Obj(vec![
        (
            "r2".into(),
            Json::Obj(vec![
                (
                    "seed".into(),
                    Json::Str(format!("{:016x}", crate::r2::R2_SEED)),
                ),
                ("n".into(), Json::Int(crate::e4::N as i128)),
                (
                    "order_a".into(),
                    Json::Str("sequential-left-to-right".into()),
                ),
                ("order_b".into(), Json::Str("pairwise-balanced-tree".into())),
                (
                    "order_a_bits".into(),
                    Json::Str(crate::bits::hex8(r2.order_a_bits)),
                ),
                (
                    "order_b_bits".into(),
                    Json::Str(crate::bits::hex8(r2.order_b_bits)),
                ),
                (
                    "r2_orders_differing_from_reference_over_2".into(),
                    Json::Str(r2.differing.as_ratio()),
                ),
                (
                    "r2_distinct_bit_patterns_over_2".into(),
                    Json::Str(r2.distinct.as_ratio()),
                ),
            ]),
        ),
        (
            "flops".into(),
            Json::Obj(vec![
                ("record".into(), Json::Str(record_a)),
                ("rederived_twice_identical".into(), Json::Bool(true)),
                ("counts".into(), Json::Arr(flop_json)),
            ]),
        ),
        (
            "testfloat".into(),
            Json::Obj(vec![
                (
                    "generator".into(),
                    Json::Str("testfloat_gen -rnear_even -level 1 f32_add".into()),
                ),
                (
                    "vectors_sha256".into(),
                    Json::Str(crate::testfloat::VECTORS_SHA256.into()),
                ),
                (
                    "testfloat_result_bits_agree".into(),
                    Json::Str(tf.bits_agree.as_ratio()),
                ),
                (
                    "testfloat_flag_agree".into(),
                    Json::Str(tf.flags_agree.as_ratio()),
                ),
                ("cases_checked".into(), Json::Str(tf.cases.to_string())),
                (
                    "planted_wrong_vector_fail".into(),
                    Json::Str(tf.planted_fail.as_ratio()),
                ),
                (
                    "flag_observer".into(),
                    Json::Str(
                        "software IEEE flags from the operands; safe Rust has no fenv read".into(),
                    ),
                ),
            ]),
        ),
        (
            "wrong_rounding".into(),
            Json::Obj(vec![
                (
                    "pinned_bits".into(),
                    Json::Str(crate::bits::hex8(wrong.pinned_bits)),
                ),
                (
                    "planted_bits".into(),
                    Json::Str(crate::bits::hex8(wrong.planted_bits)),
                ),
                ("decision".into(), Json::Str(wrong.decision.as_str().into())),
                ("certifiable".into(), Json::Bool(true)),
                ("forged_pass_refused".into(), Json::Bool(true)),
            ]),
        ),
        ("gpu_replay".into(), Json::Str(GPU_REPLAY.into())),
    ]))
}

fn payload_bytes(document: &Json) -> Vec<u8> {
    without_integrity(document).canonical().into_bytes()
}

fn without_integrity(document: &Json) -> Json {
    match document {
        Json::Obj(fields) => Json::Obj(
            fields
                .iter()
                .filter(|(key, _)| key != "integrity")
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

fn integrity_hex(bytes: &[u8]) -> String {
    let digest = honest_core::Sha256::digest_parts(&[INTEGRITY_DOMAIN, bytes]);
    String::from_utf8_lossy(&honest_core::sha256::hex(&digest)).into_owned()
}

/// Recompute the integrity digest. Not a signature.
pub fn seal(document: &Json) -> Json {
    let digest = integrity_hex(&payload_bytes(document));
    let mut sealed = without_integrity(document);
    if let Json::Obj(fields) = &mut sealed {
        fields.push((
            "integrity".into(),
            Json::Obj(vec![
                ("algorithm".into(), Json::Str("sha256".into())),
                ("payload_sha256".into(), Json::Str(digest)),
            ]),
        ));
    }
    sealed
}

/// Issue the certificate by regenerating the E4 input and the 21-ordering
/// campaign from the seeds.
pub fn issue() -> Result<Json, String> {
    let campaign = campaign();
    let document = build_document(&campaign)?;
    Ok(seal(&document))
}

/// Parse a certificate document.
pub fn parse(text: &str) -> Result<Json, String> {
    parse_json(text)
}

fn check_integrity(document: &Json) -> Result<(), RefusalInfo> {
    let integrity = document.get("integrity").ok_or_else(|| {
        refuse(
            Refusal::Malformed,
            "the certificate carries no integrity digest",
        )
    })?;
    let stored = integrity
        .get("payload_sha256")
        .and_then(|v| v.as_str())
        .ok_or_else(|| refuse(Refusal::Malformed, "the integrity digest is missing"))?;
    let computed = integrity_hex(&payload_bytes(document));
    if stored != computed {
        return Err(refuse(
            Refusal::Malformed,
            format!("integrity digest mismatch: stored {stored}, computed {computed}"),
        ));
    }
    Ok(())
}

fn arm_decision(document: &Json, arm: &str) -> Result<(String, Json), RefusalInfo> {
    let issued = document
        .get("arms")
        .and_then(|a| a.get(arm))
        .cloned()
        .ok_or_else(|| refuse(Refusal::Malformed, format!("missing arm {arm}")))?;
    let report = cert::verify(&issued);
    if !report.ok {
        return Err(refuse(
            Refusal::Inconsistent,
            format!("arm {arm} does not re-derive: {}", report.errors.join("; ")),
        ));
    }
    let decision = report.decision.ok_or_else(|| {
        refuse(
            Refusal::Inconsistent,
            format!("arm {arm} re-derives no decision"),
        )
    })?;
    Ok((decision, issued))
}

fn envelope_bits(issued: &Json) -> Result<Vec<(String, u32)>, RefusalInfo> {
    let (statement, _) = envelope::open_envelope(issued).map_err(|e| {
        refuse(
            Refusal::Malformed,
            format!("an arm envelope does not open: {e}"),
        )
    })?;
    let devices = statement
        .get("predicate")
        .and_then(|p| p.get("devices"))
        .and_then(|d| d.as_array())
        .ok_or_else(|| refuse(Refusal::Malformed, "an arm carries no device records"))?;
    let mut out = Vec::new();
    for device in devices {
        let id = device
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let encoded = device
            .get("values_b64")
            .and_then(|v| v.as_str())
            .ok_or_else(|| refuse(Refusal::Malformed, format!("{id} carries no values")))?;
        let raw = base64::decode(encoded).map_err(|e| {
            refuse(
                Refusal::Malformed,
                format!("{id} values are not base64: {e}"),
            )
        })?;
        if raw.len() != 4 {
            return Err(refuse(
                Refusal::Malformed,
                format!("{id} is not one binary32 word"),
            ));
        }
        let bits = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        out.push((id, bits));
    }
    Ok(out)
}

fn stored_str<'a>(document: &'a Json, path: &[&str]) -> Result<&'a str, RefusalInfo> {
    let mut cur = document;
    for key in path {
        cur = cur.get(key).ok_or_else(|| {
            refuse(
                Refusal::Malformed,
                format!("missing field {}", path.join(".")),
            )
        })?;
    }
    cur.as_str().ok_or_else(|| {
        refuse(
            Refusal::Malformed,
            format!("{} is not a string", path.join(".")),
        )
    })
}

fn verify_inner(document: &Json) -> Result<Derivation, RefusalInfo> {
    check_integrity(document)?;

    let schema = document
        .get("schema")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if schema != SCHEMA {
        return Err(refuse(
            Refusal::Malformed,
            format!("schema must be {SCHEMA}"),
        ));
    }

    // Scan claim wording, not the non-claim list. The non-claims name the
    // things this certificate refuses to say.
    let mut claim_wording = String::new();
    if let Some(verdict) = document.get("verdict") {
        claim_wording.push_str(&verdict.canonical());
    }
    if let Some(claim_a) = document.get("claim_a") {
        claim_wording.push_str(&claim_a.canonical());
    }
    if let Some(why) = refuses_overclaim(&claim_wording) {
        return Err(refuse(Refusal::UncertifiedClaim, why));
    }
    if claim_wording.contains("certify_block") {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-S4: fidelity-cert certify_block is not a reduction certificate",
        ));
    }
    if let Some(front) = document.get("front_door").and_then(|v| v.as_str()) {
        if front.contains("certify_block") {
            return Err(refuse(
                Refusal::UncertifiedClaim,
                "K-S4: fidelity-cert certify_block is not a reduction certificate",
            ));
        }
    }

    let prereg = stored_str(document, &["prereg_sha256"])?;
    if prereg != PREREG_SHA256 {
        return Err(refuse(
            Refusal::Inconsistent,
            "prereg digest does not match the frozen BUILD pre-registration",
        ));
    }

    let spec_pinned = parse_spec(
        document
            .get("spec_pinned")
            .ok_or_else(|| refuse(Refusal::Malformed, "spec_pinned is missing"))?,
    )?;
    let spec_unpinned = parse_spec(
        document
            .get("spec_unpinned")
            .ok_or_else(|| refuse(Refusal::Malformed, "spec_unpinned is missing"))?,
    )?;
    if spec_pinned.schedule != SchedulePin::Pinned {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "a bitwise claim requires a pinned schedule",
        ));
    }
    if spec_unpinned.schedule != SchedulePin::Unpinned {
        return Err(refuse(
            Refusal::Malformed,
            "the control arm requires an unpinned schedule",
        ));
    }

    // Re-derive the campaign from the seeds. Stored bits are checked.
    let derived = campaign();
    if derived.input_digest != RECORDED_INPUT_DIGEST {
        return Err(refuse(
            Refusal::Inconsistent,
            "re-derived input digest disagrees with the E4 record",
        ));
    }
    if !derived.control_discriminates {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-CTRL: the E4 control did not discriminate",
        ));
    }

    let stored_orderings = document
        .get("orderings")
        .and_then(|v| v.as_array())
        .ok_or_else(|| refuse(Refusal::Malformed, "orderings are missing"))?;
    if stored_orderings.len() as u64 != ORDERINGS_TESTED {
        return Err(refuse(
            Refusal::Malformed,
            format!(
                "K-O2: orderings_tested must be {ORDERINGS_TESTED}, stored {}",
                stored_orderings.len()
            ),
        ));
    }
    for (stored, obs) in stored_orderings.iter().zip(derived.orderings.iter()) {
        let id = stored.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if id != obs.id {
            return Err(refuse(
                Refusal::Inconsistent,
                format!("ordering id {id} does not match re-derived {}", obs.id),
            ));
        }
        let bits_text = stored.get("bits").and_then(|v| v.as_str()).unwrap_or("");
        let bits = parse_canonical_hex(bits_text).map_err(|e| refuse(Refusal::Malformed, e))?;
        if bits != obs.bits {
            return Err(refuse(
                Refusal::Inconsistent,
                format!(
                    "{} stored bits {} disagree with re-derived {}",
                    obs.id,
                    hex8(bits),
                    hex8(obs.bits)
                ),
            ));
        }
        let ulp_text = stored
            .get("float32_ulp_from_O0")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if ulp_text.contains("2.14748") {
            return Err(refuse(
                Refusal::UncertifiedClaim,
                "K-O3: 2.14748e9 printed without a float32-ulp unit",
            ));
        }
        let ulp: u64 = ulp_text.parse().map_err(|_| {
            refuse(
                Refusal::Malformed,
                format!("{} float32_ulp_from_O0 is not an integer string", obs.id),
            )
        })?;
        if ulp != obs.ulp_from_reference {
            return Err(refuse(
                Refusal::Inconsistent,
                format!(
                    "{} stored ulp {ulp} disagrees with re-derived {}",
                    obs.id, obs.ulp_from_reference
                ),
            ));
        }
    }

    let ratio = stored_str(
        document,
        &["residual", "orderings_differing_from_reference_over_tested"],
    )?;
    if ratio != derived.differing.as_ratio() {
        return Err(refuse(
            Refusal::Inconsistent,
            format!(
                "stored order-sensitivity {ratio} disagrees with re-derived {}",
                derived.differing.as_ratio()
            ),
        ));
    }
    if !ratio.contains('/') {
        return Err(refuse(
            Refusal::Malformed,
            "K-O2: order-sensitivity printed without a denominator",
        ));
    }
    let tested = stored_str(document, &["residual", "orderings_tested"])?;
    if tested != "21" {
        return Err(refuse(
            Refusal::Malformed,
            "K-O2: orderings_tested is not 21",
        ));
    }
    let ulp_unit = stored_str(document, &["residual", "ulp_unit"])?;
    if ulp_unit != "float32" {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-O3: ulp unit is not float32",
        ));
    }

    let (pinned_decision, pinned_env) = arm_decision(document, "pinned_o0")?;
    if pinned_decision != "PASS" {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            format!("pinned O0 arm re-derives {pinned_decision}, not PASS"),
        ));
    }
    for (id, bits) in envelope_bits(&pinned_env)? {
        if bits != derived.reference_bits() {
            return Err(refuse(
                Refusal::Inconsistent,
                format!("pinned arm {id} bits {} disagree with O0", hex8(bits)),
            ));
        }
    }

    let (control_decision, control_env) = arm_decision(document, "unpinned_control_bitwise")?;
    if control_decision != "FAIL" {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-O1: unpinned O0/O1 bitwise claim did not FAIL; the certifier is vacuous",
        ));
    }
    let control_bits = envelope_bits(&control_env)?;
    let mut saw_o0 = false;
    let mut saw_o1 = false;
    for (id, bits) in &control_bits {
        if *bits == derived.reference_bits() {
            saw_o0 = true;
        }
        if *bits == derived.chunked_bits() {
            saw_o1 = true;
        }
        let _ = id;
    }
    if !(saw_o0 && saw_o1) {
        return Err(refuse(
            Refusal::Inconsistent,
            "control arm does not carry both O0 and O1 bits",
        ));
    }

    let (ulp_decision, _) = arm_decision(document, "unpinned_campaign_ulp")?;
    if ulp_decision != "PASS" {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            format!("unpinned ulp arm re-derives {ulp_decision}, not PASS"),
        ));
    }

    // Refuse an f32 abs arm if one was smuggled in.
    if let Some(arms) = document.get("arms").and_then(|v| v.as_obj()) {
        for (name, env) in arms {
            if let Ok((statement, _)) = envelope::open_envelope(env) {
                if let Some(pred) = statement.get("predicate") {
                    let class = pred
                        .get("claim")
                        .and_then(|c| c.get("class"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let dtype = pred
                        .get("artefact")
                        .and_then(|a| a.get("dtype"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if class == "abs" && (dtype == "f32" || dtype == "f64") {
                        let report = cert::verify(env);
                        if report.ok && report.decision.as_deref() == Some("PASS") {
                            return Err(refuse(
                                Refusal::UncertifiedClaim,
                                "K-S2: f32/f64 abs PASS is refused; determinism-cert 0.1.4 returns E070",
                            ));
                        }
                        return Err(refuse(
                            Refusal::UncertifiedClaim,
                            format!("K-S2: arm {name} asks determinism-cert for an f32/f64 abs re-derivation"),
                        ));
                    }
                }
            }
        }
    }

    let inputs = generate_inputs();
    let expansion = dyadic_expansion_digest(&inputs);
    let stored_expansion = stored_str(document, &["determined", "dyadic_expansion_digest"])?;
    if stored_expansion != expansion {
        return Err(refuse(
            Refusal::Inconsistent,
            "dyadic expansion digest disagrees with the re-derived input bits",
        ));
    }
    let (exact_sum, sum_abs) = exact_sums(&inputs).map_err(|e| refuse(Refusal::Inconsistent, e))?;
    let stored_sum = stored_str(document, &["determined", "exact_sum_scale_units"])?;
    if stored_sum != exact_sum.to_string() {
        return Err(refuse(
            Refusal::Inconsistent,
            "exact sum disagrees with the re-derived dyadic expansion",
        ));
    }
    let bound_width = sequential_rounding_bound_width(inputs.len(), sum_abs)
        .map_err(|e| refuse(Refusal::Inconsistent, e))?;
    let stored_bound = stored_str(document, &["residual", "rounding_bound_width_scale_units"])?;
    if stored_bound != bound_width.to_string() {
        return Err(refuse(
            Refusal::Inconsistent,
            "rounding bound disagrees with the re-derived Higham width",
        ));
    }

    let scale_text = stored_str(document, &["residual", "enclosure", "scale"])?;
    if scale_text != format!("2^-{SCALE_BITS}") {
        return Err(refuse(
            Refusal::Malformed,
            "K-S3: enclosure has no named scale 2^-32",
        ));
    }
    let low: i128 = stored_str(document, &["residual", "enclosure", "low"])?
        .parse()
        .map_err(|_| refuse(Refusal::Malformed, "enclosure.low is not an integer string"))?;
    let high: i128 = stored_str(document, &["residual", "enclosure", "high"])?
        .parse()
        .map_err(|_| {
            refuse(
                Refusal::Malformed,
                "enclosure.high is not an integer string",
            )
        })?;
    let scale_bits = document
        .get("residual")
        .and_then(|r| r.get("enclosure"))
        .and_then(|e| e.get("scale_bits"))
        .and_then(|v| v.as_i128())
        .ok_or_else(|| refuse(Refusal::Malformed, "K-S3: enclosure.scale_bits is missing"))?;
    if scale_bits != i128::from(SCALE_BITS) {
        return Err(refuse(
            Refusal::Malformed,
            "K-S3: enclosure scale_bits is not 32",
        ));
    }
    let observed_bits: Vec<u32> = derived.orderings.iter().map(|o| o.bits).collect();
    let (re_enc, interval) =
        observation_enclosure(&observed_bits).map_err(|e| refuse(Refusal::Inconsistent, e))?;
    if re_enc.low != low || re_enc.high != high {
        return Err(refuse(
            Refusal::Inconsistent,
            "stored enclosure disagrees with the re-derived observation span",
        ));
    }
    check_enclosure(&re_enc, interval, &observed_bits, bound_width)
        .map_err(|e| refuse(Refusal::UncertifiedClaim, e))?;

    let stored_pinned = stored_str(document, &["verdict", "pinned_class"])?;
    if stored_pinned != ClaimClass::Bitwise.as_str() {
        return Err(refuse(
            Refusal::Inconsistent,
            "stored pinned class is not bitwise",
        ));
    }
    let stored_fail = stored_str(document, &["verdict", "unpinned_bitwise_class"])?;
    if stored_fail != ClaimClass::Fail.as_str() {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-O1: stored unpinned bitwise class is not FAIL",
        ));
    }
    let stored_control = document
        .get("verdict")
        .and_then(|v| v.get("control_discriminates"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !stored_control {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-CTRL: stored verdict says the control did not discriminate",
        ));
    }
    let honest = stored_str(document, &["verdict", "honest_default"])?;
    if !honest.contains("claim A") {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-A1: honest default is not claim A",
        ));
    }
    let claim_b = stored_str(document, &["verdict", "claim_b"])?;
    if claim_b != "not claimed" {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-A1: claim B must be recorded as not claimed",
        ));
    }

    verify_arms_020(document)?;

    Ok(Derivation {
        device: DEVICE.to_string(),
        pinned_class: ClaimClass::Bitwise,
        unpinned_bitwise_class: ClaimClass::Fail,
        unpinned_class: ClaimClass::Ulp,
        control_discriminates: true,
        order_sensitivity: derived.differing,
        distinct_patterns: derived.distinct,
        pinned_bits: hex8(derived.reference_bits()),
        chunked_bits: hex8(derived.chunked_bits()),
        enclosure: re_enc,
        rounding_bound_width: bound_width,
        work_units: Rate::new(ORDERINGS_TESTED, ORDERINGS_TESTED),
        claim_a: CLAIM_A.to_string(),
        notes: vec![
            "FAIL of the unpinned bitwise claim is a certifiable result".into(),
            "FLOP counts are claim A work units, printed with denominators; claim B is not claimed".into(),
            format!(
                "E4 recorded pair {} vs {}, 4 float32 ulps, previously 1/2; this campaign denominator is 21",
                hex8(RECORDED_FIXED_BITS),
                hex8(RECORDED_CHUNKED_BITS)
            ),
        ],
    })
}

fn verify_arms_020(document: &Json) -> Result<(), RefusalInfo> {
    let prereg = stored_str(document, &["prereg_020_sha256"])?;
    if prereg != PREREG_020_SHA256 {
        return Err(refuse(
            Refusal::Inconsistent,
            "0.2.0 prereg digest does not match the frozen PRE-REGISTRATION.md",
        ));
    }
    let gpu = stored_str(document, &["arms_020", "gpu_replay"])?;
    if gpu != GPU_REPLAY {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-GPU: GPU replay must stay CouldNotLook; no GPU bits are invented",
        ));
    }

    let r2 = r2_fixture();
    let stored_a = stored_str(document, &["arms_020", "r2", "order_a_bits"])?;
    let stored_b = stored_str(document, &["arms_020", "r2", "order_b_bits"])?;
    if stored_a != crate::bits::hex8(r2.order_a_bits)
        || stored_b != crate::bits::hex8(r2.order_b_bits)
    {
        return Err(refuse(
            Refusal::Inconsistent,
            "R2 stored bits disagree with the re-derived fixture",
        ));
    }
    let diff = stored_str(
        document,
        &[
            "arms_020",
            "r2",
            "r2_orders_differing_from_reference_over_2",
        ],
    )?;
    let dist = stored_str(
        document,
        &["arms_020", "r2", "r2_distinct_bit_patterns_over_2"],
    )?;
    if diff != r2.differing.as_ratio() || dist != r2.distinct.as_ratio() {
        return Err(refuse(
            Refusal::Inconsistent,
            "R2 rates disagree with the re-derived fixture",
        ));
    }
    if !diff.ends_with("/2") || !dist.ends_with("/2") {
        return Err(refuse(
            Refusal::Malformed,
            "K-R2: an R2 rate lacks the denominator 2",
        ));
    }

    let (record_a, record_b) = derive_twice();
    if record_a != record_b {
        return Err(refuse(
            Refusal::Inconsistent,
            "K-FLOP: the two FLOP records differ",
        ));
    }
    let stored_record = stored_str(document, &["arms_020", "flops", "record"])?;
    if stored_record != record_a {
        return Err(refuse(
            Refusal::Inconsistent,
            "stored FLOP record disagrees with the re-derived counts",
        ));
    }
    let stored_counts = document
        .get("arms_020")
        .and_then(|a| a.get("flops"))
        .and_then(|f| f.get("counts"))
        .and_then(|c| c.as_array())
        .ok_or_else(|| refuse(Refusal::Malformed, "FLOP counts are missing"))?;
    let derived_counts = counts();
    if stored_counts.len() != derived_counts.len() {
        return Err(refuse(
            Refusal::Malformed,
            "K-FLOP: a FLOP count is missing",
        ));
    }
    for (stored, derived) in stored_counts.iter().zip(derived_counts.iter()) {
        let ratio = stored
            .get("flops_over_additions_counted")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if ratio != derived.as_ratio() || !ratio.contains('/') {
            return Err(refuse(
                Refusal::Malformed,
                format!("K-FLOP: {} is printed without its denominator", derived.id),
            ));
        }
    }
    let _ = counted_bits();

    let tf = testfloat_compare().map_err(|e| refuse(Refusal::Inconsistent, e))?;
    let bits = stored_str(
        document,
        &["arms_020", "testfloat", "testfloat_result_bits_agree"],
    )?;
    let flags = stored_str(document, &["arms_020", "testfloat", "testfloat_flag_agree"])?;
    let cases = stored_str(document, &["arms_020", "testfloat", "cases_checked"])?;
    if bits != tf.bits_agree.as_ratio() || flags != tf.flags_agree.as_ratio() {
        return Err(refuse(
            Refusal::Inconsistent,
            "stored TestFloat rates disagree with the re-derived comparison",
        ));
    }
    if cases != tf.cases.to_string() || !bits.contains('/') || !flags.contains('/') {
        return Err(refuse(
            Refusal::Malformed,
            "K-TF: a TestFloat rate lacks its denominator",
        ));
    }
    let planted = stored_str(
        document,
        &["arms_020", "testfloat", "planted_wrong_vector_fail"],
    )?;
    if planted != "1/1" || tf.planted_fail.as_ratio() != "1/1" {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-TF: the planted wrong TestFloat vector did not FAIL",
        ));
    }

    let wrong = wrong_fixture();
    let decision = stored_str(document, &["arms_020", "wrong_rounding", "decision"])?;
    if decision != "FAIL" || wrong.decision != crate::verdict::ClaimClass::Fail {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-WRONG: planted wrong-rounding bits did not FAIL as a certifiable result",
        ));
    }
    let forged = document
        .get("arms_020")
        .and_then(|a| a.get("wrong_rounding"))
        .and_then(|w| w.get("forged_pass_refused"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !forged || !forged_pass_refused(&wrong) {
        return Err(refuse(
            Refusal::UncertifiedClaim,
            "K-WRONG: a forged PASS on the planted bits was not refused",
        ));
    }
    Ok(())
}

/// Verify a certificate by re-deriving every verdict.
pub fn verify(document: &Json) -> Report {
    match verify_inner(document) {
        Ok(derivation) => Report {
            verdict: Verdict::Accept,
            detail: "re-derived verdict matches the stored verdict".into(),
            derivation: Some(derivation),
        },
        Err(info) => Report {
            verdict: Verdict::refuse(info.why),
            detail: info.detail,
            derivation: None,
        },
    }
}
