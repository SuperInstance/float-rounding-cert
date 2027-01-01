# Berkeley TestFloat vectors pinned for float-rounding-cert 0.2.0

Build-time oracle. Not a crate dependency.

| item | value |
|---|---|
| TestFloat | Release 3e, `https://www.jhauser.us/arithmetic/TestFloat-3e.zip` |
| TestFloat zip sha256 | `6d4bdf0096b48a653aa59fc203a9e5fe18b5a58d7a1b715107c7146776a0aad6` |
| SoftFloat | Release 3e, `https://www.jhauser.us/arithmetic/SoftFloat-3e.zip` |
| SoftFloat zip sha256 | `21130ce885d35c1fe73fc1e1bf2244178167e05c6747cad5f450cc991714c746` |
| compiler | gcc 15.2.0 |
| SoftFloat platform | `Linux-x86_64-GCC`, `SPECIALIZE_TYPE=8086-SSE` |
| SoftFloat compile | `gcc -c -Werror-implicit-function-declaration -DSOFTFLOAT_FAST_INT64 -DSOFTFLOAT_ROUND_ODD -DINLINE_LEVEL=5 -DSOFTFLOAT_FAST_DIV32TO16 -DSOFTFLOAT_FAST_DIV64TO32 -O2` |
| TestFloat compile | `gcc -c -Werror-implicit-function-declaration -DFLOAT16 -DFLOAT64 -DEXTFLOAT80 -DFLOAT128 -DFLOAT_ROUND_ODD -DLONG_DOUBLE_IS_EXTFLOAT80 -O2` |
| generator | `testfloat_gen -rnear_even -level 1 f32_add` |
| generator defaults used | seed 1, tininess after rounding |
| cases | 46464 |
| vector file | `testfloat-f32-add-level1-rnear-even.txt` |
| vector sha256 | `87c2353f06ab62420b928f1ac2ed8af90c981a2cbccdc9e60aef6cd393c236aa` |
| record | four fields: operand a, operand b, SoftFloat result, SoftFloat exception flags, all hex |

Flag bits are the SoftFloat 3e bits: inexact 1, underflow 2, overflow 4, infinite 8, invalid 16.

Safe Rust does not expose IEEE exception flags. The crate compares TestFloat flags with a software observer of the IEEE default flags implied by the two operands. That observer is not a hardware `fenv` read.
