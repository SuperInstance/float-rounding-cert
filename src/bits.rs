//! Canonical binary32 bits, float32 ulp distance, and hex width.
//!
//! Observations travel as bit patterns. The canonical form is the 8-digit
//! binary32 word. A 16-digit print of the same word is the same bits, not a
//! device disagreement. The ulp unit is the float32 ulp.

use crate::verdict::Rate;

/// Canonical 8-digit lowercase hex of a binary32 word.
pub fn hex8(bits: u32) -> String {
    format!("{bits:08x}")
}

/// Parse a hex bit pattern and canonicalise it to a binary32 word.
///
/// Leading zeros beyond 8 digits are accepted and stripped: the GPU log
/// prints `00000000c412e99c` and the CPU oracle prints `c412e99c`. Those
/// two strings name the same bits. A pattern that is not hex, or that
/// names more than 32 bits after canonicalisation, is refused.
pub fn parse_canonical_hex(text: &str) -> Result<u32, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("empty hex bit pattern".into());
    }
    if !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("hex bit pattern is not hex: {text:?}"));
    }
    let stripped = trimmed.trim_start_matches('0');
    let digits = if stripped.is_empty() { "0" } else { stripped };
    if digits.len() > 8 {
        return Err(format!(
            "hex bit pattern names more than one binary32 word: {text:?}"
        ));
    }
    u32::from_str_radix(digits, 16).map_err(|e| format!("hex bit pattern: {e}"))
}

/// True when two hex strings name the same binary32 bits after
/// canonicalisation. Unequal width alone is not a disagreement.
pub fn same_canonical_bits(a: &str, b: &str) -> Result<bool, String> {
    Ok(parse_canonical_hex(a)? == parse_canonical_hex(b)?)
}

/// IEEE total-order key for a finite binary32 word.
///
/// Distance on this key is the float32 ulp distance. NaN and infinity are
/// refused: this crate's E4 observations are finite.
pub fn finite_order_key(bits: u32) -> Result<i64, String> {
    let exp = (bits >> 23) & 0xff;
    if exp == 0xff {
        return Err(format!(
            "non-finite binary32 word {} cannot take a float32-ulp distance",
            hex8(bits)
        ));
    }
    let magnitude = (bits & 0x7fff_ffff) as i64;
    if bits & 0x8000_0000 != 0 {
        Ok(-magnitude)
    } else {
        Ok(magnitude)
    }
}

/// Float32 ulp distance between two finite binary32 words.
pub fn f32_ulp_distance(a: u32, b: u32) -> Result<u64, String> {
    let ka = finite_order_key(a)?;
    let kb = finite_order_key(b)?;
    Ok(ka.abs_diff(kb))
}

/// A rate that carries its denominator, refused when the denominator is 0.
pub fn rate(numerator: u64, denominator: u64) -> Result<Rate, String> {
    if denominator == 0 {
        return Err("a rate without a denominator is refused".into());
    }
    if numerator > denominator {
        return Err(format!(
            "rate numerator {numerator} exceeds denominator {denominator}"
        ));
    }
    Ok(Rate::new(numerator, denominator))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_width_canonicalises_the_e4_words() {
        assert_eq!(parse_canonical_hex("c412e99c").unwrap(), 0xc412e99c);
        assert_eq!(parse_canonical_hex("00000000c412e99c").unwrap(), 0xc412e99c);
        assert!(same_canonical_bits("00000000c412e99c", "c412e99c").unwrap());
        assert!(!same_canonical_bits("c412e99c", "c412e998").unwrap());
    }

    #[test]
    fn e4_orders_differ_by_four_float32_ulps() {
        let d = f32_ulp_distance(0xc412e99c, 0xc412e998).unwrap();
        assert_eq!(d, 4);
    }
}
