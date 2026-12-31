# float-rounding-cert BUILD pre-registration (FROZEN)

Frozen: 2026-12-31, before any ordering of the 21-schedule campaign was
evaluated, before `issue()` existed, and before any bit pattern of O2–O20
was observed. The already-measured E4 slice is O0 versus O1 only:
`c412e99c` versus `c412e998`, 1 / 2, 4 float32 ulps. That slice is cited
from `breakthroughs/rnd/gpu-mma-roofline/logs/` and is not a result of
this campaign.

Lane: grok9. Crate: `float-rounding-cert` 0.1.0 prototype.
Honest default: **claim A** (validity / reproducibility-per-FLOP).
Claim B (understanding-per-compute) is not the result of this build.

## Discriminating control

The E4 float reduction on the RTX 4050 input: 1,048,576 binary32
elements, seed `0x5EED0000C0FFEE01`. Two documented orders:

- O0: E4 fixed strided order (reference)
- O1: E4 chunked contiguous order

**The control must discriminate.** On this input, O0 bits and O1 bits
must differ. A campaign in which they agree is a kill of the control,
not a PASS of bitwise reproducibility.

Canonical bits are the 8-digit binary32 word. Hex-width artefacts
(`00000000c412e99c` versus `c412e99c`) are the same bits.

ULP unit is the float32 ulp. The printed E4 figure `2.14748e+09` is a
float64-ulp count of the same 4 float32 ulps and is refused as a
float32 distance.

## Frozen ordering set

`orderings_tested = 21`. Reference = O0. The set is not changed after
bits are seen.

| id | schedule |
|---|---|
| O0 | E4 fixed strided order |
| O1 | E4 chunked contiguous order |
| O2 | sequential left-to-right |
| O3 | reverse sequential |
| O4 | pairwise balanced tree |
| O5–O20 | 16 Fisher–Yates permutations, SplitMix64 seeds `0xF10A7000 + k` for `k = 0..15` |

Print:

- `orderings_differing_from_reference / 21`
- `distinct_bit_patterns / 21`
- for each ordering, canonical bits and float32-ulp distance from O0

CPU evaluation of all 21 orderings is the campaign. A GPU replay of O0
and O1, if run, is recorded beside the CPU bits and is not a substitute
for the 21-ordering denominator.

## Pre-registered kills (never re-tuned)

- **K-CTRL.** The E4 control must discriminate: O0 bits ≠ O1 bits on
  this input. If they agree, the kill fires.
- **K-O1.** A certifier that PASSes `bitwise` on the unpinned O0/O1
  pair is vacuous. Kill fires.
- **K-O2.** `orderings_differing_from_reference` printed without `/ 21`,
  or the ordering set changed after seeing bits. Kill fires.
- **K-O3.** float64 ulps used as float32 ulps, or `2.14748e9` printed
  without naming the unit. Kill fires.
- **K-O4.** Residual enclosure widened until it admits every ordering,
  and the certificate still claims a bound. Kill fires.
- **K-R1.** Hex strings of different widths treated as a device
  disagreement, or a real bit disagreement ignored. Kill fires.
- **K-S1.** Certificate wording claims full IEEE 754-2019 conformance,
  compiler correctness, or hardware correctness. Kill fires.
- **K-S2.** An `f32` `abs` claim re-derived by `determinism-cert` 0.1.3
  with E070 treated as PASS. Kill fires.
- **K-S3.** `interval-core` asked to enclose a float residual with no
  named scale. Kill fires.
- **K-S4.** `fidelity-cert`'s GGUF `certify_block` cited as the
  certificate of a reduction. Kill fires.
- **K-A1.** Claim B (understanding) reported as the result. Kill fires.

Honest negatives that are not kills: a later input on which the control
does not fire; disagreements recorded with their denominator.

## Exact-substrate split (what the certificate must print)

```
determined:  spec fields pinned; pinned-schedule bits; exact dyadic expansion
residual:    rounding bound; enclosure {low, high, scale};
             orderings_differing_from_reference / orderings_tested
```

A bitwise claim is admissible only when the spec pins the schedule.
FAIL is a certifiable result. Search is untrusted; check re-derives.
