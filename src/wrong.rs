//! Planted wrong-rounding fixture.
//!
//! The E4 sequential sum is recomputed. The planted observation is those
//! bits with the low bit flipped. Bitwise identity FAIL is a certifiable
//! result. A forged PASS on the planted bits is refused.

use crate::bits::hex8;
use crate::e4::{generate_inputs, reduce_sequential};
use crate::verdict::ClaimClass;

/// Re-derived wrong-rounding fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrongRounding {
    /// Pinned sequential bits.
    pub pinned_bits: u32,
    /// Planted bits: pinned bits with the low bit flipped.
    pub planted_bits: u32,
    /// FAIL when the planted bits are not the pinned bits.
    pub decision: ClaimClass,
}

/// Recompute the planted fixture.
pub fn fixture() -> WrongRounding {
    let pinned = reduce_sequential(&generate_inputs()).to_bits();
    let planted = pinned ^ 1;
    let decision = if planted == pinned {
        ClaimClass::Bitwise
    } else {
        ClaimClass::Fail
    };
    WrongRounding {
        pinned_bits: pinned,
        planted_bits: planted,
        decision,
    }
}

/// A forged PASS is accepted only when the planted bits equal the pinned bits.
/// The planted fixture flips the low bit, so a PASS claim is refused.
pub fn forged_pass_refused(fix: &WrongRounding) -> bool {
    fix.planted_bits != fix.pinned_bits && fix.decision == ClaimClass::Fail
}

/// Printed line. FAIL is a result.
pub fn summary_line(fix: &WrongRounding) -> String {
    format!(
        "wrong-rounding: pinned {} planted {}; bitwise {}",
        hex8(fix.pinned_bits),
        hex8(fix.planted_bits),
        fix.decision
    )
}
