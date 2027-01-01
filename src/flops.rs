//! Exact binary32 addition counts for the named reductions.
//!
//! One binary32 addition executed by a named reduction is one FLOP. The
//! count includes every add the reduction executes, including an add into
//! a zero accumulator. It is not an estimate and not a hardware counter.

use crate::e4::{generate_inputs, NT, NW};
use crate::r2::generate_r2;

/// One named count, printed with the same count as denominator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlopCount {
    /// Frozen id.
    pub id: &'static str,
    /// Exact additions executed.
    pub flops: u64,
}

impl FlopCount {
    /// `flops/flops`.
    pub fn as_ratio(&self) -> String {
        format!("{}/{}", self.flops, self.flops)
    }
}

fn reduce_sequential_counted(x: &[f32]) -> (f32, u64) {
    let mut s = 0.0f32;
    let mut flops = 0u64;
    for v in x {
        s += *v;
        flops += 1;
    }
    (s, flops)
}

fn reduce_reverse_counted(x: &[f32]) -> (f32, u64) {
    let mut s = 0.0f32;
    let mut flops = 0u64;
    for v in x.iter().rev() {
        s += *v;
        flops += 1;
    }
    (s, flops)
}

fn reduce_pairwise_counted(x: &[f32]) -> (f32, u64) {
    if x.is_empty() {
        return (0.0, 0);
    }
    let mut level = x.to_vec();
    let mut flops = 0u64;
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut i = 0;
        while i + 1 < level.len() {
            next.push(level[i] + level[i + 1]);
            flops += 1;
            i += 2;
        }
        if i < level.len() {
            next.push(level[i]);
        }
        level = next;
    }
    (level[0], flops)
}

fn reduce_fixed_counted(x: &[f32]) -> (f32, u64) {
    let n = x.len();
    let mut flops = 0u64;
    let mut warp_tot = [0.0f32; NW];
    for (w, warp_slot) in warp_tot.iter_mut().enumerate() {
        let mut v = [0.0f32; 32];
        for (l, lane) in v.iter_mut().enumerate() {
            let mut s = 0.0f32;
            let mut i = w * 32 + l;
            while i < n {
                s += x[i];
                flops += 1;
                i += NT;
            }
            *lane = s;
        }
        let mut off = 16;
        while off > 0 {
            let mut nv = [0.0f32; 32];
            for (l, slot) in nv.iter_mut().enumerate() {
                *slot = v[l] + v[l ^ off];
                flops += 1;
            }
            v = nv;
            off >>= 1;
        }
        *warp_slot = v[0];
    }
    let mut s = 0.0f32;
    for w in warp_tot {
        s += w;
        flops += 1;
    }
    (s, flops)
}

fn reduce_chunked_counted(x: &[f32]) -> (f32, u64) {
    let n = x.len();
    let chunk = n.div_ceil(NT);
    let mut flops = 0u64;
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
                flops += 1;
            }
            *lane = s;
        }
        let mut off = 16;
        while off > 0 {
            let mut nv = [0.0f32; 32];
            for (l, slot) in nv.iter_mut().enumerate() {
                *slot = v[l] + v[l ^ off];
                flops += 1;
            }
            v = nv;
            off >>= 1;
        }
        *warp_slot = v[0];
    }
    let mut s = 0.0f32;
    for w in warp_tot {
        s += w;
        flops += 1;
    }
    (s, flops)
}

/// The seven frozen counts, derived from the named reductions.
pub fn counts() -> Vec<FlopCount> {
    let e4 = generate_inputs();
    let r2 = generate_r2();
    let mut out = vec![
        FlopCount {
            id: "F-O0",
            flops: reduce_fixed_counted(&e4).1,
        },
        FlopCount {
            id: "F-O1",
            flops: reduce_chunked_counted(&e4).1,
        },
        FlopCount {
            id: "F-O2",
            flops: reduce_sequential_counted(&e4).1,
        },
        FlopCount {
            id: "F-O3",
            flops: reduce_reverse_counted(&e4).1,
        },
        FlopCount {
            id: "F-O4",
            flops: reduce_pairwise_counted(&e4).1,
        },
        FlopCount {
            id: "F-R2A",
            flops: reduce_sequential_counted(&r2).1,
        },
        FlopCount {
            id: "F-R2B",
            flops: reduce_pairwise_counted(&r2).1,
        },
    ];
    out.sort_by(|a, b| a.id.cmp(b.id));
    out
}

/// Canonical seven-line record: `id flops`, sorted by id, newline-terminated.
pub fn canonical_record(counts: &[FlopCount]) -> String {
    let mut lines: Vec<String> = counts
        .iter()
        .map(|c| format!("{} {}", c.id, c.flops))
        .collect();
    lines.sort();
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Derive the canonical record twice. The two strings must match.
pub fn derive_twice() -> (String, String) {
    (canonical_record(&counts()), canonical_record(&counts()))
}

/// Bits of the counted reductions, so a counter cannot drift from the named order.
pub fn counted_bits() -> [u32; 7] {
    let e4 = generate_inputs();
    let r2 = generate_r2();
    [
        reduce_fixed_counted(&e4).0.to_bits(),
        reduce_chunked_counted(&e4).0.to_bits(),
        reduce_sequential_counted(&e4).0.to_bits(),
        reduce_reverse_counted(&e4).0.to_bits(),
        reduce_pairwise_counted(&e4).0.to_bits(),
        reduce_sequential_counted(&r2).0.to_bits(),
        reduce_pairwise_counted(&r2).0.to_bits(),
    ]
}
