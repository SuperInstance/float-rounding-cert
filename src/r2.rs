//! Second named-spec reduction fixture, frozen before its bits were seen.
//!
//! Seed `0xA11CE000F10A7002`, n = 1,048,576, same SplitMix64 generator as
//! E4. Order A is sequential left-to-right. Order B is a pairwise balanced
//! tree. The E4 seed and the E4 denominator 21 are unchanged.

use crate::bits::hex8;
use crate::e4::{gen_float_elem, reduce_pairwise, reduce_sequential, splitmix64, N};
use crate::verdict::Rate;

/// R2 seed, frozen before the bits were evaluated.
pub const R2_SEED: u64 = 0xA11C_E000_F10A_7002;
/// Two named orders.
pub const R2_ORDERS: u64 = 2;

/// The R2 input, regenerated from the frozen seed.
pub fn generate_r2() -> Vec<f32> {
    let mut state = R2_SEED;
    let mut x = Vec::with_capacity(N);
    for _ in 0..N {
        x.push(gen_float_elem(splitmix64(&mut state)));
    }
    x
}

/// Re-derived R2 fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R2Fixture {
    /// Sequential left-to-right bits.
    pub order_a_bits: u32,
    /// Pairwise balanced tree bits.
    pub order_b_bits: u32,
    /// Orders whose bits differ from order A, over 2.
    pub differing: Rate,
    /// Distinct bit patterns, over 2.
    pub distinct: Rate,
}

/// Evaluate both frozen orders.
pub fn fixture() -> R2Fixture {
    let x = generate_r2();
    let a = reduce_sequential(&x).to_bits();
    let b = reduce_pairwise(&x).to_bits();
    let differing = u64::from(b != a);
    let distinct = if a == b { 1 } else { 2 };
    R2Fixture {
        order_a_bits: a,
        order_b_bits: b,
        differing: Rate::new(differing, R2_ORDERS),
        distinct: Rate::new(distinct, R2_ORDERS),
    }
}

/// One printed line with both denominators.
pub fn summary_line(fix: &R2Fixture) -> String {
    format!(
        "R2 seed {R2_SEED:016x}: A {} B {}; r2_orders_differing_from_reference / 2 = {}; r2_distinct_bit_patterns / 2 = {}",
        hex8(fix.order_a_bits),
        hex8(fix.order_b_bits),
        fix.differing.as_ratio(),
        fix.distinct.as_ratio()
    )
}
