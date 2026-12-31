//! The E4 float control and the frozen 21-ordering campaign.
//!
//! Inputs, seeds, and the two documented E4 orders match
//! `breakthroughs/rnd/gpu-mma-roofline/cpu_oracle.c`. The other 19
//! orderings are the set frozen in PREREG.md.

use crate::bits::{f32_ulp_distance, hex8};
use crate::verdict::Rate;

/// E4 reduction length: 1,048,576 binary32 elements.
pub const N: usize = 1 << 20;
/// Threads in the E4 launch emulation.
pub const NT: usize = 256;
/// Warps in that launch.
pub const NW: usize = NT / 32;
/// Shared E4 seed.
pub const SEED: u64 = 0x5EED_0000_C0FF_EE01;
/// Frozen campaign denominator.
pub const ORDERINGS_TESTED: u64 = 21;
/// Recorded E4 / CPU-oracle fixed-order bits.
pub const RECORDED_FIXED_BITS: u32 = 0xc412_e99c;
/// Recorded E4 / CPU-oracle chunked-order bits.
pub const RECORDED_CHUNKED_BITS: u32 = 0xc412_e998;
/// Recorded FNV-1a digest of the float input.
pub const RECORDED_INPUT_DIGEST: u64 = 0xa96c_05b9_a39b_bed3;
/// Recorded double reference, printed by the CPU oracle.
pub const RECORDED_DOUBLE_REF: &str = "-587.64961210498586";

/// SplitMix64, identical to the E4 generator.
pub fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One E4 float element. Exactly representable in binary32.
pub fn gen_float_elem(r: u64) -> f32 {
    let tag = (r >> 60) as u32;
    let m = ((r >> 8) & 0xFFF) as f32 * (1.0f32 / 4096.0f32);
    if tag & 1 != 0 {
        if tag & 2 != 0 {
            1.0f32 + m
        } else {
            -(1.0f32 + m)
        }
    } else {
        let t = m * (1.0f32 / 1_048_576.0f32);
        if tag & 2 != 0 {
            t
        } else {
            -t
        }
    }
}

/// FNV-1a 64, identical to the E4 generator.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// The E4 input vector, regenerated from the seed.
pub fn generate_inputs() -> Vec<f32> {
    let mut state = SEED;
    let mut x = Vec::with_capacity(N);
    for _ in 0..N {
        x.push(gen_float_elem(splitmix64(&mut state)));
    }
    x
}

/// FNV-1a digest of the input bytes, little-endian binary32 words.
pub fn input_digest(x: &[f32]) -> u64 {
    let mut bytes = Vec::with_capacity(x.len() * 4);
    for v in x {
        bytes.extend_from_slice(&v.to_bits().to_le_bytes());
    }
    fnv1a64(&bytes)
}

fn bits_of(v: f32) -> u32 {
    v.to_bits()
}

/// O0: E4 fixed strided order.
pub fn reduce_fixed(x: &[f32]) -> f32 {
    let n = x.len();
    let mut warp_tot = [0.0f32; NW];
    for (w, warp_slot) in warp_tot.iter_mut().enumerate() {
        let mut v = [0.0f32; 32];
        for (l, lane) in v.iter_mut().enumerate() {
            let mut s = 0.0f32;
            let mut i = w * 32 + l;
            while i < n {
                s += x[i];
                i += NT;
            }
            *lane = s;
        }
        let mut off = 16;
        while off > 0 {
            let mut nv = [0.0f32; 32];
            for l in 0..32 {
                nv[l] = v[l] + v[l ^ off];
            }
            v = nv;
            off >>= 1;
        }
        *warp_slot = v[0];
    }
    let mut s = 0.0f32;
    for w in warp_tot {
        s += w;
    }
    s
}

/// O1: E4 chunked contiguous order.
pub fn reduce_chunked(x: &[f32]) -> f32 {
    let n = x.len();
    let chunk = n.div_ceil(NT);
    let mut warp_tot = [0.0f32; NW];
    for (w, warp_slot) in warp_tot.iter_mut().enumerate() {
        let mut v = [0.0f32; 32];
        for (l, lane) in v.iter_mut().enumerate() {
            let t = w * 32 + l;
            let begin = t * chunk;
            let mut end = begin + chunk;
            if end > n {
                end = n;
            }
            let mut s = 0.0f32;
            for item in x.iter().take(end).skip(begin) {
                s += *item;
            }
            *lane = s;
        }
        let mut off = 16;
        while off > 0 {
            let mut nv = [0.0f32; 32];
            for l in 0..32 {
                nv[l] = v[l] + v[l ^ off];
            }
            v = nv;
            off >>= 1;
        }
        *warp_slot = v[0];
    }
    let mut s = 0.0f32;
    for w in warp_tot {
        s += w;
    }
    s
}

/// O2: sequential left-to-right.
pub fn reduce_sequential(x: &[f32]) -> f32 {
    let mut s = 0.0f32;
    for v in x {
        s += *v;
    }
    s
}

/// O3: reverse sequential.
pub fn reduce_reverse(x: &[f32]) -> f32 {
    let mut s = 0.0f32;
    for v in x.iter().rev() {
        s += *v;
    }
    s
}

/// O4: pairwise balanced tree.
pub fn reduce_pairwise(x: &[f32]) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    let mut level = x.to_vec();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut i = 0;
        while i + 1 < level.len() {
            next.push(level[i] + level[i + 1]);
            i += 2;
        }
        if i < level.len() {
            next.push(level[i]);
        }
        level = next;
    }
    level[0]
}

/// Fisher–Yates permutation of `x` from a SplitMix64 seed.
///
/// Rejection sampling keeps the draw unbiased: a candidate at or above
/// the largest multiple of `i+1` that fits in `u64` is redrawn.
pub fn permute(x: &[f32], seed: u64) -> Vec<f32> {
    let mut idx: Vec<usize> = (0..x.len()).collect();
    let mut state = seed;
    for i in (1..idx.len()).rev() {
        let bound = (i as u64) + 1;
        let limit = u64::MAX - (u64::MAX % bound);
        let j = loop {
            let r = splitmix64(&mut state);
            if r < limit {
                break (r % bound) as usize;
            }
        };
        idx.swap(i, j);
    }
    idx.into_iter().map(|i| x[i]).collect()
}

/// Sequential sum of a Fisher–Yates permutation.
pub fn reduce_permuted(x: &[f32], seed: u64) -> f32 {
    reduce_sequential(&permute(x, seed))
}

/// One named ordering in the frozen set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderingObs {
    /// O0 .. O20.
    pub id: String,
    /// Schedule name.
    pub schedule: String,
    /// Canonical binary32 bits.
    pub bits: u32,
    /// Float32-ulp distance from O0.
    pub ulp_from_reference: u64,
}

/// The frozen 21-ordering campaign, re-derived from the seed.
#[derive(Clone, Debug)]
pub struct Campaign {
    /// Input digest.
    pub input_digest: u64,
    /// Observations, O0 first.
    pub orderings: Vec<OrderingObs>,
    /// How many orderings differ from O0, over 21.
    pub differing: Rate,
    /// Distinct bit patterns, over 21.
    pub distinct: Rate,
    /// True when O0 bits ≠ O1 bits.
    pub control_discriminates: bool,
}

impl Campaign {
    /// O0 bits.
    pub fn reference_bits(&self) -> u32 {
        self.orderings[0].bits
    }

    /// O1 bits.
    pub fn chunked_bits(&self) -> u32 {
        self.orderings[1].bits
    }
}

fn observe(id: &str, schedule: &str, bits: u32, reference: u32) -> OrderingObs {
    OrderingObs {
        id: id.to_string(),
        schedule: schedule.to_string(),
        bits,
        ulp_from_reference: f32_ulp_distance(bits, reference).unwrap_or(u64::MAX),
    }
}

/// Evaluate the frozen 21-ordering set on the E4 input.
pub fn campaign() -> Campaign {
    let x = generate_inputs();
    let digest = input_digest(&x);
    let o0 = bits_of(reduce_fixed(&x));
    let mut orderings = Vec::with_capacity(ORDERINGS_TESTED as usize);
    orderings.push(observe("O0", "e4-fixed-strided", o0, o0));
    orderings.push(observe(
        "O1",
        "e4-chunked-contiguous",
        bits_of(reduce_chunked(&x)),
        o0,
    ));
    orderings.push(observe(
        "O2",
        "sequential-left-to-right",
        bits_of(reduce_sequential(&x)),
        o0,
    ));
    orderings.push(observe(
        "O3",
        "reverse-sequential",
        bits_of(reduce_reverse(&x)),
        o0,
    ));
    orderings.push(observe(
        "O4",
        "pairwise-balanced-tree",
        bits_of(reduce_pairwise(&x)),
        o0,
    ));
    for k in 0..16u64 {
        let seed = 0xF10A_7000 + k;
        let bits = bits_of(reduce_permuted(&x, seed));
        orderings.push(observe(
            &format!("O{}", 5 + k),
            &format!("fisher-yates-{seed:08x}"),
            bits,
            o0,
        ));
    }
    let differing_n = orderings.iter().filter(|o| o.bits != o0).count() as u64;
    let mut distinct_bits: Vec<u32> = Vec::new();
    for o in &orderings {
        if !distinct_bits.contains(&o.bits) {
            distinct_bits.push(o.bits);
        }
    }
    Campaign {
        input_digest: digest,
        differing: Rate::new(differing_n, ORDERINGS_TESTED),
        distinct: Rate::new(distinct_bits.len() as u64, ORDERINGS_TESTED),
        control_discriminates: orderings[0].bits != orderings[1].bits,
        orderings,
    }
}

/// Double-precision reference sum of the E4 input. Used only as a
/// printed residual companion; it is not a claim-verdict float.
pub fn double_reference(x: &[f32]) -> f64 {
    let mut s = 0.0f64;
    for v in x {
        s += f64::from(*v);
    }
    s
}

/// Canonical hex of one ordering, for the summary.
pub fn ordering_line(obs: &OrderingObs) -> String {
    format!(
        "{} {} bits={} float32_ulp_from_O0={}",
        obs.id,
        obs.schedule,
        hex8(obs.bits),
        obs.ulp_from_reference
    )
}
