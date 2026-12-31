//! Residual enclosure of a binary32 reduction.
//!
//! Stored bits expand exactly through `fidelity-cert`. The enclosure
//! lives in `interval-core`'s integer domain at a named scale of
//! `2^{-32}`. An unscaled enclosure is refused. A vacuous enclosure —
//! entire, or wider than the sequential Higham bound — is refused.

use fidelity_cert::Rational;
use interval_core::Interval;

use crate::verdict::Enclosure;

/// Named scale: one unit is `2^{-32}` of 1.0. The local binary32 ulp at
/// the E4 magnitude (~587) is `2^{-14}` = `2^{18}` scale units.
pub const SCALE_BITS: u32 = 32;

/// binary32 unit roundoff `u = 2^{-24}`.
const UNIT_ROUNDOFF_BITS: u32 = 24;

/// Expand one stored binary32 word to an exact rational.
pub fn expand_bits(bits: u32) -> Result<Rational, String> {
    Rational::from_f32_bits(bits).map_err(|e| format!("exact expansion refused: {e:?}"))
}

/// Convert an exact rational to scale units, requiring an integral result.
pub fn to_scale_units(value: Rational) -> Result<i128, String> {
    let scaled = value
        .mul_int(1i128 << SCALE_BITS)
        .map_err(|e| format!("scale conversion overflow: {e:?}"))?;
    if scaled.den() != 1 {
        return Err(format!(
            "value {}/{} is finer than the named scale 2^-{SCALE_BITS}",
            scaled.num(),
            scaled.den()
        ));
    }
    Ok(scaled.num())
}

/// Exact expansion of stored bits, then the named scale.
pub fn bits_to_scale_units(bits: u32) -> Result<i128, String> {
    to_scale_units(expand_bits(bits)?)
}

/// Exact sum and exact sum of absolute values, in scale units.
pub fn exact_sums(inputs: &[f32]) -> Result<(i128, i128), String> {
    let mut sum = 0i128;
    let mut sum_abs = 0i128;
    for v in inputs {
        let units = bits_to_scale_units(v.to_bits())?;
        sum = sum
            .checked_add(units)
            .ok_or_else(|| "exact sum overflow".to_string())?;
        let abs = units
            .checked_abs()
            .ok_or_else(|| "abs overflow".to_string())?;
        sum_abs = sum_abs
            .checked_add(abs)
            .ok_or_else(|| "exact sum-abs overflow".to_string())?;
    }
    Ok((sum, sum_abs))
}

/// Digest of the exact dyadic expansion: SHA-256 of the concatenated
/// little-endian stored words, via `fidelity-cert`.
pub fn dyadic_expansion_digest(inputs: &[f32]) -> String {
    let mut bytes = Vec::with_capacity(inputs.len() * 4);
    for v in inputs {
        bytes.extend_from_slice(&v.to_bits().to_le_bytes());
    }
    let digest = fidelity_cert::sha256::sha256(&bytes);
    let mut hex = [0u8; 64];
    fidelity_cert::sha256::hex_digest(&mut hex, &digest).expect("64-byte hex buffer");
    String::from_utf8_lossy(&hex).into_owned()
}

/// Sequential Higham/Higham-like bound `((1+u)^d - 1) * sum_abs`,
/// computed in integer arithmetic with outward rounding, returned as a
/// width in scale units.
///
/// `d = n - 1` for sequential accumulation. The bound is a residual
/// ceiling, not a measured span.
pub fn sequential_rounding_bound_width(n: usize, sum_abs_units: i128) -> Result<i128, String> {
    if n == 0 {
        return Err("empty reduction has no depth".into());
    }
    let depth = (n as u64).saturating_sub(1);
    // Fixed-point (1+u)^d with 64 fractional bits, rounded outward.
    const FRAC: u32 = 64;
    let mut acc: u128 = 1u128 << FRAC;
    let one_plus_u_num: u128 = (1u128 << UNIT_ROUNDOFF_BITS) + 1;
    let one_plus_u_den: u128 = 1u128 << UNIT_ROUNDOFF_BITS;
    for _ in 0..depth {
        acc = acc
            .checked_mul(one_plus_u_num)
            .ok_or_else(|| "Higham accumulator overflow".to_string())?;
        // outward: ceil division
        acc = acc.div_ceil(one_plus_u_den);
    }
    let one = 1u128 << FRAC;
    let gamma = acc.saturating_sub(one);
    let sum_abs = sum_abs_units.unsigned_abs();
    let prod = gamma
        .checked_mul(sum_abs)
        .ok_or_else(|| "Higham bound overflow".to_string())?;
    let width = prod.div_ceil(one);
    i128::try_from(width).map_err(|_| "Higham bound exceeds i128".to_string())
}

/// Observation enclosure of the campaign results, in scale units.
pub fn observation_enclosure(bits: &[u32]) -> Result<(Enclosure, Interval), String> {
    if bits.is_empty() {
        return Err("no observations to enclose".into());
    }
    let mut low = bits_to_scale_units(bits[0])?;
    let mut high = low;
    for b in bits.iter().skip(1) {
        let u = bits_to_scale_units(*b)?;
        if u < low {
            low = u;
        }
        if u > high {
            high = u;
        }
    }
    let interval = Interval::new(low, high).map_err(|e| format!("interval-core: {e}"))?;
    Ok((
        Enclosure {
            low,
            high,
            scale_bits: SCALE_BITS,
        },
        interval,
    ))
}

/// Refuse an unscaled, empty, entire, or vacuous enclosure.
pub fn check_enclosure(
    enclosure: &Enclosure,
    interval: Interval,
    observations: &[u32],
    rounding_bound_width: i128,
) -> Result<(), String> {
    if enclosure.scale_bits == 0 {
        return Err(
            "unscaled enclosure refused: interval-core endpoints need a named scale".into(),
        );
    }
    if enclosure.scale_bits != SCALE_BITS {
        return Err(format!(
            "enclosure scale 2^-{} is not the named scale 2^-{SCALE_BITS}",
            enclosure.scale_bits
        ));
    }
    if interval.is_empty() {
        return Err("empty enclosure refused".into());
    }
    if interval.is_entire() {
        return Err("entire enclosure is vacuous".into());
    }
    if interval.low != enclosure.low || interval.high != enclosure.high {
        return Err("stored enclosure disagrees with the interval-core carrier".into());
    }
    for bits in observations {
        let units = bits_to_scale_units(*bits)?;
        if !interval.contains(units) {
            return Err(format!(
                "enclosure does not contain observed bits {:08x}",
                bits
            ));
        }
    }
    let width = interval.width();
    if width > rounding_bound_width {
        return Err(format!(
            "vacuous enclosure: width {width} exceeds sequential rounding bound {rounding_bound_width}"
        ));
    }
    Ok(())
}

/// Residual of one observed word against the exact sum, in scale units.
pub fn residual_units(observed_bits: u32, exact_sum_units: i128) -> Result<i128, String> {
    let observed = bits_to_scale_units(observed_bits)?;
    observed
        .checked_sub(exact_sum_units)
        .ok_or_else(|| "residual overflow".to_string())
}
