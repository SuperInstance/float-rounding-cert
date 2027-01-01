# PRE-REGISTRATION — float-rounding-cert 0.2.0 named-spec arms + FLOP counting

**Frozen:** 2027-01-01T02:25:32Z, before any 0.2.0 implementation compiled and before the first `cargo test` of this candidate.
**Status:** the kills, fixtures, counting rules, and denominators below are structural. They are not fitted to a measurement. They will not be re-tuned after a run.
**Scope:** `.research-cache/rnd/float-rounding-cert/` candidate 0.2.0. Root gates and publishes. This lane publishes nothing.
**Baseline:** published float-rounding-cert 0.1.0 tarball. `PREREG.md` stays byte-identical. The existing 24-test suite stays. The E4 seed, the 21-ordering set, and the printed fraction `orderings_differing_from_reference / 21` stay.

0.1.0 `PREREG.md` sha256, which the existing suite already checks:
`55881abcb1916cdf4866f622dc91e46a8475ca07dd8d65da92d646efffdf0ed3`

## Claim

0.2.0 adds four arms. None of them replaces the E4 control.

1. **TestFloat arm.** Berkeley TestFloat Release 3e, built with gcc against Berkeley SoftFloat Release 3e, generates binary32 addition vectors. The crate pins those vectors and compares Rust `f32` addition against them. Agreement is printed with the vector count as denominator. A disagreement is an honest negative, not a dropped vector.
2. **Second named-spec fixture.** A second reduction, different seed and different reduction orders from the E4 campaign. Bits are not named here, because they have not been evaluated.
3. **FLOP counting.** Exact binary32 addition counts for the named reductions, printed with denominators. Not estimates. Not claim B.
4. **GPU replay.** Stays `CouldNotLook`. At freeze time the house lock file was not flocked, and a resident GPU process was using the device. This candidate does not launch a GPU kernel and does not report a GPU replay result.

Honest default remains **claim A** (validity / reproducibility-per-FLOP). Claim B (understanding-per-compute) is not the result. FLOP counts are work units for claim A.

## Frozen TestFloat procedure

| item | frozen value |
|---|---|
| TestFloat | Release 3e, `https://www.jhauser.us/arithmetic/TestFloat-3e.zip` |
| SoftFloat | Release 3e, `https://www.jhauser.us/arithmetic/SoftFloat-3e.zip` |
| compiler | `gcc`, build directory `Linux-x86_64-GCC` |
| build root | `/home/proart/tmp/floatcert-testfloat` |
| subject under test | Rust `f32` addition, nearest-even, as compiled by this crate's MSRV and stable toolchains |
| generator | `testfloat_gen -rnear_even -level 1 f32_add` |
| pinned set | every case the generator emits at that level; no case dropped after the bits are seen |
| case record | two binary32 operands, the TestFloat result bits, the TestFloat exception flags |
| comparison | Rust result bits equal TestFloat result bits. Exception flags are recorded; a flag disagreement is printed with its denominator and is not silently dropped |
| planted wrong vector | one pinned case whose expected result bits are flipped in the low bit. The checker must FAIL that planted case. Count `1/1` |

If the download, the SoftFloat build, the TestFloat build, or the generator is blocked, the arm stays `[design]` and the blocker is named. A blocked arm is not reported as agreement.

TestFloat is a build-time oracle. It is not a crate dependency. The crate keeps zero third-party dependencies.

## Frozen second fixture

| item | frozen value |
|---|---|
| name | `R2` |
| n | 1,048,576 binary32 elements |
| seed | `0xA11CE000F10A7002` |
| generator | the same SplitMix64 `gen_float_elem` as E4, started from the R2 seed |
| order A | sequential left-to-right, the reference |
| order B | pairwise balanced tree |
| named spec | format `binary32`, rounding `nearest-even`, FMA `separate`, accumulator `binary32`, exceptional policy `finite-bits-preserved` |
| schedule | unpinned across the two named orders |
| printed rates | `r2_orders_differing_from_reference / 2`; `r2_distinct_bit_patterns / 2` |

The E4 campaign is not re-seeded. R2 does not change `8/21` or the E4 denominator 21.

If order A bits equal order B bits on this seed, that is an honest negative for R2 discrimination. The seed and the orders are not changed after the bits are seen. The E4 control must still discriminate.

## Frozen FLOP counting rule

One binary32 addition executed by a named reduction is one FLOP. These reductions perform no multiply and no FMA. The count is the number of `+=` operations the reduction executes on an input of length `n = 1,048,576`. Adding into a zero accumulator counts. The count is not an estimate and is not a hardware performance-counter reading.

Named counts, each printed as `flops / additions_counted` where the denominator is the same exact count re-derived by the counter:

| id | reduction |
|---|---|
| F-O0 | E4 fixed strided order |
| F-O1 | E4 chunked contiguous order |
| F-O2 | sequential left-to-right |
| F-O3 | reverse sequential |
| F-O4 | pairwise balanced tree |
| F-R2A | R2 sequential left-to-right |
| F-R2B | R2 pairwise balanced tree |

The canonical count record is the seven lines `id flops`, sorted by id, newline-terminated. The record is derived twice from the same inputs. The two derivations must be byte-identical.

## Frozen wrong-rounding fixture

| item | frozen value |
|---|---|
| input | the E4 input, seed `0x5EED0000C0FFEE01` |
| pinned recompute | sequential left-to-right binary32 sum |
| planted observation | the pinned result bits with the low bit flipped |
| claim | bitwise identity between the planted observation and the pinned recompute |
| required result | FAIL, and that FAIL is a certifiable result |
| forged PASS | a certificate that records PASS for the planted bits is refused |

## Pre-registered kills (FROZEN — never re-tuned)

### K-LEGACY — the existing 24/24 suite re-fires identically

`tests/certificate.rs`, the two unit tests in `src/bits.rs`, and the two doctests stay. `PREREG.md` stays byte-identical to the 0.1.0 digest above.

Required: **24/24** on the published suite's targets, before counting new tests.

Failure: any existing test fails, or `PREREG.md` changes.

### K-CTRL — E4 control still discriminates

On the E4 input:

- O0 bits `c412e99c`, O1 bits `c412e998`
- O0 bits ≠ O1 bits
- print both denominators: `orderings_differing_from_reference / 21` and `distinct_bit_patterns / 21`
- the published measurement is **8/21** and **6/21**. Those fractions are re-derived, not rewritten.

Failure: the control does not discriminate, a denominator is missing, or the re-derived fractions differ from 8/21 and 6/21.

### K-WRONG — a planted wrong-rounding fixture FAILs as a certifiable result

The planted fixture above re-derives FAIL. The FAIL is certifiable: the checker reports the failure as a result, not as a missing measurement. A forged PASS on the planted bits is refused.

Required: planted FAIL certifiable **1/1**; forged PASS refused **1/1**.

Failure: the planted wrong bits PASS bitwise, or the FAIL cannot be certified, or the forged PASS is accepted.

### K-FLOP — FLOP counts re-derived twice, byte-identical

The canonical seven-line count record is derived twice. The two byte strings are equal. Each count is printed with its denominator.

Required: identical re-derivations **2/2**.

Failure: the two records differ, a count is missing, or a count is printed without a denominator.

### K-R2 — the second fixture is decided, with denominators

R2 regenerates from seed `0xA11CE000F10A7002`. Both named orders produce finite binary32 bits. The certificate prints `r2_orders_differing_from_reference / 2` and `r2_distinct_bit_patterns / 2`.

Required: orders decided **2/2**.

Failure: an order is missing, a rate lacks `/ 2`, or the seed or orders change after bits are seen.

### K-TF — TestFloat vectors, if the build succeeds

If the TestFloat build and generator succeed:

- every pinned case is compared; none dropped
- print `testfloat_result_bits_agree / cases_checked`
- print `testfloat_flag_agree / cases_checked`
- the planted wrong vector FAILs, **1/1**

If the build is blocked, K-TF is not scored as a pass. The blocker is named and the arm stays `[design]`.

Failure, when the build succeeded: a case is dropped, a rate lacks its denominator, or the planted wrong vector does not FAIL.

### K-GPU — GPU replay is not faked

The certificate and RESULTS record GPU E4 replay as `CouldNotLook`. No GPU bits are invented. CPU O0/O1 bits may still be compared with the already-recorded GPU pair `c412e99c` / `c412e998`.

Failure: a GPU replay PASS or FAIL is reported without a GPU run in this session.

## Companion requirements (frozen)

- Existing 0.1.0 kills K-CTRL, K-O1, K-O2, K-O3, K-O4, K-R1, K-S1, K-S2, K-S3, K-S4, K-A1 stay in force and are not re-tuned.
- Version `0.2.0`. MSRV 1.75, inherited from determinism-cert.
- Compose published `determinism-cert` 0.1.4, `fidelity-cert` 0.1.2, `interval-core` 0.1.4, `honest-core` 0.1.2.
- Zero third-party dependencies. `#![forbid(unsafe_code)]`. LICENSE-MIT and LICENSE-APACHE kept.
- README outsider-voiced, compiles as a doctest.
- Lock format v3, because MSRV 1.75 is below 1.78.
- `cargo test --locked` on stable and on MSRV 1.75. If MSRV cargo cannot read the lock, move `Cargo.lock` aside, run, restore byte-identical, and disclose.
- `cargo +1.101.0 clippy --all-targets -- -D warnings` and `cargo fmt --check`.

## Blast radius

Direct Cargo consumers of float-rounding-cert: none known at freeze. Re-gate is a search of estate manifests plus a scratch check. Estate trees are not edited.

## Hold

If any kill fails, the result is recorded as a failure. These statements are not rewritten to match a later run. The existing 0.1.0 tests are not edited to accommodate the new arms.
