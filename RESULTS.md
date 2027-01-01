# float-rounding-cert 0.2.0 — RESULTS

Published. Root gates and publishes. crates.io serves float-rounding-cert
0.2.0; at the 0.2.0 gate this candidate was unpublished and crates.io still
served 0.1.0. Main was not touched.

## 0. Pre-registration

0.1.0 `PREREG.md` sha256
`55881abcb1916cdf4866f622dc91e46a8475ca07dd8d65da92d646efffdf0ed3`,
unchanged.

0.2.0 `PRE-REGISTRATION.md` sha256
`a95697c5a4a1646cd067030a5ebd0aa256adaad020a778c37881e82547819e3c`,
frozen 2027-01-01T02:25:32Z before the first candidate `cargo test`.
The kill text was not re-tuned.

Honest default: **claim A** (validity / reproducibility-per-FLOP).
Claim B is not the result.

## 1. Gates

| gate | result |
|---|---|
| `cargo test --locked` on stable rustc 1.99.1 | 33 / 33 (2 unit, 20 published integration, 9 additive, 2 doctest) |
| published suite inside that run | 24 / 24 |
| `cargo +1.75.0 test --locked` | 33 / 33 |
| MSRV debug TestFloat bits | 46464 / 46464 |
| MSRV debug TestFloat flags | 46464 / 46464 |
| `cargo +1.101.0 clippy --all-targets --locked -- -D warnings` | clean |
| `cargo +1.101.0 fmt --check` | clean |
| lock format | v3 |
| `#![forbid(unsafe_code)]` | present |
| third-party crates | 0 |

MSRV cargo read the v3 lock. The lock was not moved aside.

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

## 3. Second fixture R2

[measured] Seed `0xA11CE000F10A7002`, n = 1,048,576, same SplitMix64
generator. Order A sequential left-to-right. Order B pairwise balanced
tree. Seed and orders were frozen before the bits were seen.

| metric | value |
|---|---|
| order A bits | `44f6c418` |
| order B bits | `44f6c41d` |
| r2_orders_differing_from_reference / 2 | **1 / 2** |
| r2_distinct_bit_patterns / 2 | **2 / 2** |

R2 discriminated on this seed. The E4 fractions stayed 8/21 and 6/21.

## 4. TestFloat arm

[measured] Berkeley TestFloat Release 3e and SoftFloat Release 3e, built
with gcc 15.2.0 in `Linux-x86_64-GCC`. Generator:
`testfloat_gen -rnear_even -level 1 f32_add`. Defaults kept: seed 1,
tininess after rounding. Zip sha256 values and the compile flags are in
`vectors/TESTFLOAT.md`. Pinned file sha256
`87c2353f06ab62420b928f1ac2ed8af90c981a2cbccdc9e60aef6cd393c236aa`.
Cases checked: 46464 / 46464. No case was dropped.

| profile | result bits agree | flags agree |
|---|---|---|
| debug, the `cargo test` profile, stable 1.99.1 | **46464 / 46464** | **46464 / 46464** |
| release, stable 1.99.1 | **46398 / 46464** | **46464 / 46464** |

The release disagreements were NaN payloads: 66 / 46464. Non-NaN
disagreements: 0 / 46464. The planted wrong vector, case 0 with the
expected low bit flipped, FAILed 1 / 1.

Flag agreement uses a software observer of the default IEEE flags implied
by the operands. Safe Rust does not expose hardware exception flags.

## 5. FLOP counts

[measured] One executed binary32 addition is one FLOP. Each count is
printed with the same count as denominator. The canonical seven-line
record, derived twice, was byte-identical 2 / 2.

| id | flops / additions_counted |
|---|---|
| F-O0 | 1049864 / 1049864 |
| F-O1 | 1049864 / 1049864 |
| F-O2 | 1048576 / 1048576 |
| F-O3 | 1048576 / 1048576 |
| F-O4 | 1048575 / 1048575 |
| F-R2A | 1048576 / 1048576 |
| F-R2B | 1048575 / 1048575 |

These counts are claim A work units. They are not a claim-B result.

## 6. Wrong-rounding fixture

[measured] E4 sequential bits `c412e99c`. Planted bits `c412e99d`.
Bitwise decision FAIL, certifiable 1 / 1. Forged PASS refused 1 / 1.

## 7. GPU replay

GPU E4 replay: **CouldNotLook**. A resident process was using the device.
No GPU bits were invented. CPU O0/O1 bits match the recorded GPU pair
`c412e99c` / `c412e998`.

## 8. What stayed [design]

- GPU E4 replay, until the device is free for this lane.
- A hardware `fenv` read of Rust exception flags.
- Arms M and I from the scout note.
- Full IEEE 754-2019 conformance, compiler correctness, and hardware
  correctness.

## 9. Kill status

K-LEGACY 24 / 24. K-CTRL 8 / 21 and 6 / 21, both denominators printed.
K-WRONG planted FAIL 1 / 1, forged PASS refused 1 / 1. K-FLOP identical
re-derivations 2 / 2. K-R2 orders decided 2 / 2, rates 1 / 2 and 2 / 2.
K-TF debug bits 46464 / 46464, flags 46464 / 46464, planted vector FAIL
1 / 1. K-GPU CouldNotLook. The 0.1.0 kills K-O1, K-O2, K-O3, K-O4, K-R1,
K-S1, K-S2, K-S3, K-S4, K-A1 stayed NOT TRIGGERED on the genuine record.

## 10. Fmt and clippy

`cargo +1.101.0 fmt` rewrote import order and line breaks in
`src/certificate.rs` and `tests/arms_020.rs`. Behavior was unchanged.
`src/r2.rs` counted `a != a` for the reference order; clippy 1.101 denied
that equal-operand comparison. The count is now `b != a`, which is the
same number: the reference never differs from itself.
