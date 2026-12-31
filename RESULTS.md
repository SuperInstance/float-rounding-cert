# float-rounding-cert 0.1.0 — RESULTS

Unpublished. `publish = false`. Nothing was published. Main was not touched.

## 0. Pre-registration

PREREG.md sha256 `55881abcb1916cdf4866f622dc91e46a8475ca07dd8d65da92d646efffdf0ed3`,
frozen before any of O2–O20 was evaluated. The kill text was not re-tuned.

Honest default: **claim A** (validity / reproducibility-per-FLOP).
Claim B is not the result.

## 1. Gates

| gate | result |
|---|---|
| `cargo test` | 24 / 24 passed (2 unit, 20 integration, 2 doctest) |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| MSRV `rustup run 1.75.0 cargo test` | 24 / 24 passed |
| `#![forbid(unsafe_code)]` | present |
| third-party crates | 0; tree is determinism-cert 0.1.3, fidelity-cert 0.1.2, interval-core 0.1.3, honest-core 0.1.2 |
| `examples/summary.rs` | ACCEPT; prints 8/21 |

## 2. Measured campaign

[measured] CPU re-derivation from seed `0x5EED0000C0FFEE01`, n = 1,048,576.
Input digest `a96c05b9a39bbed3`, matching the E4 record.

| metric | value |
|---|---|
| O0 bits | `c412e99c` |
| O1 bits | `c412e998` |
| control discriminates | true |
| O0 vs O1 float32 ulps | 4 / 1 pair |
| orderings_differing_from_reference / orderings_tested | **8 / 21** |
| distinct_bit_patterns / orderings_tested | **6 / 21** |
| ulp diameter, float32 | 10 |
| max float32 ulp from O0 | 8 (O4 pairwise) |

The already-measured E4 slice remains 1 / 2 on the two documented orders.
This campaign expands the denominator to 21.

Per-ordering bits:

| id | bits | float32 ulp from O0 |
|---|---|---|
| O0 | c412e99c | 0 |
| O1 | c412e998 | 4 |
| O2 | c412e99c | 0 |
| O3 | c412e99d | 1 |
| O4 | c412e994 | 8 |
| O5 | c412e99c | 0 |
| O6 | c412e99e | 2 |
| O7 | c412e99c | 0 |
| O8 | c412e99e | 2 |
| O9 | c412e99c | 0 |
| O10 | c412e99d | 1 |
| O11 | c412e99a | 2 |
| O12 | c412e99c | 0 |
| O13 | c412e99c | 0 |
| O14 | c412e99c | 0 |
| O15 | c412e99c | 0 |
| O16 | c412e99c | 0 |
| O17 | c412e99c | 0 |
| O18 | c412e99e | 2 |
| O19 | c412e99c | 0 |
| O20 | c412e99c | 0 |

`issue()` / `verify()` re-derived. The genuine certificate verified.
Pinned O0 class: bitwise. Unpinned O0/O1 bitwise class: FAIL, certifiable.
K-CTRL did not fire: the control discriminated. K-O1 did not fire: a
vacuous bitwise PASS on the unpinned pair is refused.

Enclosure of the 21 observations: `[-2523938684928, -2523936063488]` at
scale `2^{-32}`. Sequential rounding-bound width: `217909857390564` scale
units. The observation span is inside that bound.

## 3. What was not re-run

- GPU E4 replay: CouldNotLook this session. The house GPU lock was held
  by other lanes. CPU O0/O1 bits match the recorded GPU bits
  `c412e99c` / `c412e998`.
- TestFloat Arm T: not run. This crate's discriminating control is
  Arm O / Arm C.
- FLOPs: unmeasured. Claim A work units are orderings re-derived 21 / 21.

## 4. Kill status

K-CTRL, K-O1, K-O2, K-O3, K-O4, K-R1, K-S1, K-S2, K-S3, K-S4, K-A1:
**NOT TRIGGERED** on the genuine record. The kill tests refuse the
corresponding forgeries.
