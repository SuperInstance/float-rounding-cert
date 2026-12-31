# float-rounding-cert

A certificate that says what one float reduction actually did, and refuses
to say it unless the measurements back it up.

A kernel is often described as "IEEE" or "deterministic" after one run, in
one summation order, on one machine. That sentence does not tell a stranger
whether a different order of the same numbers produces the same bits, or
how far the stored result sits from the exact sum. This crate takes one
named reduction, states what the spec determines, bounds what the spec
leaves free, and then **re-derives** the verdict every time someone checks
the certificate. The stored verdict is never the thing being believed.

A kernel is certified against a **named spec**, never against the word
"IEEE" alone. The spec names the format, the rounding attribute, the FMA
contract, the reduction schedule, the accumulator, the exceptional-value
policy, and the reference relation. A missing field is a refusal.

## The split

**Determined by construction.** The schedule, the format, the rounding
attribute, the FMA contract, and the exceptional-value policy are pinned
in the certificate. Stored bits expand exactly to dyadics. A pinned-order
recompute is the determined part.

**Residual bounded.** Each correctly rounded finite operation sits inside
the mixed rounding model. A reduction tree of depth `d` sits inside
`((1+u)^d − 1) Σ|xᵢ|`. When the schedule is left unpinned, the residual
also carries the measured fraction of orderings that change bits, printed
with its denominator.

```text
determined:  spec fields pinned; pinned-schedule bits; exact dyadic expansion
residual:    rounding bound; enclosure {low, high, scale};
             orderings_differing_from_reference / orderings_tested
```

A bitwise claim is admissible only when the determined part includes the
schedule. FAIL is a certifiable result.

## The discriminating control

The control is the point. The same 1,048,576 seeded binary32 elements,
summed in two documented orders, produce different bits. A certifier that
PASSes that pair as bitwise is refused. **The control must discriminate.**

[measured] On this input the two documented orders are `c412e99c` versus
`c412e998`, 1 / 2, 4 float32 ulps. The frozen campaign then evaluates 21
orderings and prints

```text
orderings_differing_from_reference / 21
```

[measured] That fraction is **8 / 21**. Distinct bit patterns are **6 / 21**.
The already-measured two-order slice remains 1 / 2; this crate expands the
denominator to 21.

Canonical bits are the 8-digit binary32 word. The GPU log's
`00000000c412e99c` and the CPU oracle's `c412e99c` are the same bits.
The ulp unit is the float32 ulp.

## Using it

```rust
use float_rounding_cert::{issue, verify};

let certificate = issue().expect("the pinned record issues");
let report = verify(&certificate);

assert!(report.accepted());
assert!(report.control_discriminates());
println!("{}", report.summary());
```

The summary always prints a rate beside the population it was taken from:

```text
device: NVIDIA GeForce RTX 4050 Laptop GPU
determined: pinned schedule bits c412e99c; class bitwise
control: O0 c412e99c vs O1 c412e998; discriminates: true; unpinned bitwise FAIL
residual: orderings_differing_from_reference / orderings_tested = 8/21; distinct_bit_patterns / orderings_tested = 6/21
enclosure: [-2523938684928, -2523936063488] scale 2^-32; rounding_bound_width 217909857390564 scale units
claim A work units: orderings re-derived 21/21
honest default: claim A: validity / reproducibility-per-FLOP; a stranger re-derives the verdict
```

```text
cargo run --example summary
```

## Honest default

**Claim A** (validity / reproducibility-per-FLOP): a stranger spends work
to re-derive the verdict, re-expand the bits, and re-check the enclosure.
FLOPs are unmeasured; the work units printed are orderings re-derived / 21.
Understanding-per-compute is not claimed.

## What was measured

[measured] CPU re-derivation from seed `0x5EED0000C0FFEE01`, n = 1,048,576.
Input digest `a96c05b9a39bbed3`, matching the recorded E4 input.

- pinned schedule O0: bitwise, bits `c412e99c`
- unpinned O0/O1 bitwise: FAIL, certifiable
- control discriminates: true
- orderings_differing_from_reference / orderings_tested: **8 / 21**
- distinct_bit_patterns / orderings_tested: **6 / 21**
- enclosure of the 21 observations: `[-2523938684928, -2523936063488]` at
  scale `2^{-32}`
- sequential rounding-bound width: `217909857390564` scale units

[measured] The recorded E4 bits are from one NVIDIA GeForce RTX 4050
Laptop GPU, sm_89. This crate's campaign re-derives those two orders on
the CPU from the same seed. A GPU replay in the build session was
CouldNotLook: the house GPU lock was held.

See RESULTS.md for the per-ordering bits and the gate run.

## Composition

Zero third-party dependencies. The crate composes four published organs
by version:

| crate | version | what it contributes |
|---|---|---|
| determinism-cert | 0.1.3 | claim classes, re-derived verdicts, FAIL as a result |
| fidelity-cert | 0.1.2 | exact expansion of stored binary32 bits; digest-bound residual pattern |
| interval-core | 0.1.3 | outward `i128` enclosure in a named scaled domain |
| honest-core | 0.1.2 | SHA-256 record digests and the closed refusal vocabulary |

`fidelity-cert`'s GGUF `certify_block` is not the certificate of a
reduction. The composition reuses exact expansion, digest binding, and
half-ulp slack as a pattern, and carries the enclosure in `interval-core`
at scale `2^{-32}`.

MSRV is 1.75, inherited from `determinism-cert` 0.1.3.

## What is not claimed

- Full IEEE 754-2019 conformance is not established.
- Compiler correctness is not established.
- Hardware correctness is not established.
- One card, one input, until remeasured. The recorded E4 bits are from
  one NVIDIA GeForce RTX 4050 Laptop GPU, sm_89.
- `interval-core` endpoints are integers; the enclosure is in a named
  scaled domain.
- `determinism-cert` 0.1.3 returns E070 on `f32`/`f64` `abs`. This crate
  does not treat that refusal as a PASS.
- `fidelity-cert` certifies GGUF blocks; this crate does not reuse that
  API as a reduction certifier.
- TestFloat agreement is not claimed. Comparisons can show a
  disagreement; they prove nothing about schedules the vectors do not
  name.
- Understanding-per-compute is not claimed. The default is claim A.

## Licence

MIT OR Apache-2.0.
