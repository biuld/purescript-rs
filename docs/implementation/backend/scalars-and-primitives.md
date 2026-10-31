# Scalars and Primitives Implementation Acceptance

**Feature:** [F-02](../../feature/F-02-portable-programs.md)

**Design:** [Scalars and numeric operations](../../design/backend/fp/scalars-and-primitives.md)

**Progress:** Audited. SP-01 through SP-13 are Verified for the code that
landed. SP-02 matches the [DEC-10](../../decision/DEC-10-canonical-abi-buffer-lifetime.md)
GC-string lifetime: a `String` is a GC array, not an `i32` pointer. Under
[DEC-16](../../decision/DEC-16-scalar-strings-and-utf8-storage.md) that array is
`(array (mut i8))` holding canonical UTF-8, so the accepted element type is
implemented rather than pending. See the evidence records below.

**Roadmap:** [D-04 backend matrix](../../design/D-04-suite-roadmap.md#backend-feature-matrix), primarily BE-04; FE-08 supplies source typing.

## Scope and dependencies

Implement the linked design's complete scalar value model, CC/MIR operation
vocabulary, helper generation, verifier rules, and Wasm numeric semantics.
The landed `String` is a GC `(array (mut i8))` of canonical UTF-8 with a distinct
CC semantic shape
([DEC-16](../../decision/DEC-16-scalar-strings-and-utf8-storage.md)); the
operation vocabulary is unchanged, and `stringToBytes`/`bytesToString` are the
checked bridge to `Array Int`.
Linearization and memory ownership belong to the linear-memory design. The design's
present-tense rules remain authoritative beyond the matrix. Source operator
syntax/type checking belongs to the frontend, but this topic must accept all
valid typed primitive inputs and report unsupported ones accurately.

Source-literal representability has separate frontend acceptance:
[IR-01..IR-07](../frontend/integer-literal-range.md) preserves exact source
integers until checked sign elaboration and i32 conversion. The 2026-11-01
full frozen board recovers unchanged `NegativeIntInRange.purs` at 330/340;
value-sensitive source fixtures also execute minimum-Int matching and runtime
negation/wrapping under required Wasmtime and pinned native Prelude/Node.
Runtime scalar layouts and P8 primitive-binding contracts are unchanged.
This does not establish the complete remaining BE-04 source coverage.

## Acceptance matrix

States are **Unverified**, **In progress**, **Blocked**, and **Verified**.
Verified requires exact test and executed result evidence.

| ID | Design obligation | Required acceptance evidence | State |
| --- | --- | --- | --- |
| SP-01 | `Int` is wrapping signed 32-bit; `Number` is IEEE binary64; Boolean is canonical 0/1; Char is a Unicode scalar; Unit has its fixed representation. | Boundary-value and malformed-type tests for each shape, including high-bit Int, NaN/infinity, invalid Char, and Boolean normalization. | Verified |
| SP-02 | `String` keeps a separate semantic CC shape and is a GC byte sequence, linearized only at the canonical ABI boundary. | Positive string literal/import use and verifier rejection of numeric operations on String values. | Verified |
| SP-03 | Every specified CC unary/binary primitive has an exact MIR instruction or helper lowering. | Exhaustive operation table matching the design vocabulary; reject missing opcode mappings and wrong operand/result types. | Verified |
| SP-04 | Integer add/subtract/multiply and bitwise operations wrap at 32 bits; shift counts follow the specified modulo-32 behavior. | Source or verified Core execution at overflow/underflow and shift counts 0, 31, 32, 33; compare exact bits/results. | Verified |
| SP-05 | Integer quotient/remainder truncate toward zero and trap for divisor zero and signed minimum divided by -1. | Positive signed combinations and expected-trap component cases; distinguish raw primitives from library Euclidean division/modulo. | Verified |
| SP-06 | Library division/modulo own nonnegative Euclidean remainder and zero handling; no duplicate compiler arithmetic policy remains. | Source execution for all signs, negative divisors, zero divisors, and case branches; retired bindings rejected. | Verified |
| SP-07 | Number arithmetic, comparisons, and unary operations retain Wasm/IEEE semantics including NaN and signed zero. | Value-sensitive f64 execution, bitwise inspection when sign of zero matters, and expected NaN comparison behavior. | Verified |
| SP-08 | Boolean and character operations use their canonical shape and reject invalid values at appropriate boundaries. | True/false logical cases, Unicode scalar boundary cases, and malformed CC/MIR operation fixtures. | Verified |
| SP-09 | `NumberToInt` truncates with saturation for finite overflow, infinities, and NaN; `IntToNumber` follows exact signed conversion. | Execute thresholds around both i32 limits, fractions, infinities, NaN, and full-width integers; assert exact results. | Verified |
| SP-10 | Generated helpers are emitted only when reachable, with collision-free symbols and deterministic scans through nested expressions. | Conversion helper reachability/collisions and reserved generated binding signatures; public div/mod use ordinary library lowering. | Verified |
| SP-11 | CC and MIR verifiers enforce exact scalar operand/result and helper-call signatures before encoding. | Negative full-module fixtures for mixed Int/Number, Boolean/i32 confusion, String arithmetic, wrong conversion types, and malformed helper calls. | Verified |
| SP-12 | Normal optimization and Wasm encoding preserve values and expected traps under the selected target profile. | Execute optimized/unoptimized representative operations, validate core module/component, and compare against a reference arithmetic oracle. | Verified |
| SP-13 | `stringToBytes` is lossless and `bytesToString` checks its input: every element must be a canonical byte and the sequence must be well-formed UTF-8, with a violation trapping rather than producing replacement text ([DEC-16](../../decision/DEC-16-scalar-strings-and-utf8-storage.md)). | Executed round-trip over ASCII, two-byte, four-byte, and empty text; the exact encoded bytes; an out-of-range element; and a malformed UTF-8 sequence. | Verified |

## Vertical execution order

1. Audit the complete design operation tables against CC, MIR, helpers,
   verifiers, source inputs, and existing tests; record each uncovered opcode.
2. Implement missing operations and exact checks together. Add boundary,
   negative, and trap tests before considering a family complete.
3. Execute value-sensitive component cases for every semantic family and
   compare normal optimization with a path retaining the operation.
4. Update evidence and D-04; broader official-suite and frontend operator
   gates remain separate.

## Evidence record and completion rule

For each ID record code paths/functions, exact test names/assertions, input
boundary, commands, Wasmtime version, executed/skipped cases, revision, and
gaps. Distinguish expected traps from compiler errors and runtime skips. Use
`PSRS_REQUIRE_WASMTIME=1` for required execution. After Rust edits run
`cargo fmt --all --check`, `cargo test --workspace`, and
`cargo clippy --workspace --all-targets -- -D warnings`, plus focused mandatory
runtime tests. Close only after every row and full present-tense design audit
is Verified.

Use this fillable record for each acceptance ID (one test may support several IDs):

```text
SP-xx:
  Implementation: repository paths and owning entry points
  Tests: repository paths, exact names, and assertions exercised
  Input boundary: source / verified Typed Core / malformed CC or MIR
  Commands: exact reproducible commands and required environment
  Result: pass/fail, executed runtime cases, skipped cases and reasons
  Revision: tested commit plus any uncommitted changes
  Gaps: remaining requirements, or none
```

## Evidence records

Worktree:
`/private/var/folders/f2/h3z3zsy51xq3kr06707r9ct40000gn/T/opencode/psrs-wt/scalars-primitives`.
Wasmtime `49.0.0 (17830bd3f53 2026-09-21)`. Revision `cc5d0f4` plus the
uncommitted changes described here. Results were reproduced with an isolated
`CARGO_TARGET_DIR` because the shared warm target directory can alias test
binaries between checkouts. Common commands:

```sh
export CARGO_TARGET_DIR=/Users/biu/Projects/purescript-rs/target
cargo test --manifest-path <worktree>/Cargo.toml -p psrs-backend
PSRS_REQUIRE_WASMTIME=1 cargo test --manifest-path <worktree>/Cargo.toml -p psrs-driver --lib
cargo fmt --manifest-path <worktree>/Cargo.toml --all --check
cargo clippy --manifest-path <worktree>/Cargo.toml --workspace --all-targets -- -D warnings
```

```text
SP-01:
  Implementation: cc/layout/scalar.rs (Type -> ValueShape),
    mir/layout/mod.rs (Integer -> I32, Number -> F64, Boolean -> Boolean,
    String -> (ref $string))
  Tests: mir/gc_tests/binary_matrix (IntAdd/Sub/Mul wrap), driver
    tests/scalars.rs::scalar_intrinsics... (checkIntWrapping), ...::
    number_to_int_saturates... (NaN/+-infinity), ...::char_operations_preserve_bmp_scalar_values,
    mir/verify/tests/scalar.rs::rejects_a_boolean_constant_that_is_not_canonical;
    driver polymorphism_erasure_audit::erased_identity_boxes_char_and_unit
    boxes and unboxes a `Unit` value through the shared erased i32 box,
    executing its canonical `0` representation;
    driver tests/assertions.rs::the_unit_value_is_a_core_expression_rather_than_an_integer_literal
    shows Core carries the source `unit` value as its own expression rather than
    an integer literal, and ...::the_unit_value_executes_when_wasmtime_is_available
    passes it to a function and reads back the branch it selected.
  Input boundary: source, CC fixtures, malformed MIR
  Commands: common commands above
  Result: pass; executed under Wasmtime
  Revision: f2c43af + this worktree
  Gaps: no source primitive observes a `Unit` value's bits directly; the
    erased box test exercises its representation, and `unit` gives source a
    value of the type without exposing its bits. A `()` pattern is not
    implemented: the surface has the value in both spellings, but matching on
    it is a separate pattern form. Astral Unicode code points
    (`U+10000..=U+10FFFF`) are rejected by the frontend lexer, which is outside
    this topic's ownership.
```

```text
SP-02:
  Implementation: cc/representation.rs adds `ValueShape::String`;
    cc/layout/scalar.rs (`scalar_type`, `declaration_shape`) and cc/mod.rs
    (`scalar_source_type`, `source_shape_matches`) map `Type::String` /
    `Type::String` to it; cc/verify/ops/mod.rs requires `StringConstant`
    to produce `String`; mir/layout/mod.rs reserves the GC `$string`
    `(array (mut i8))` of packed i8 storage and maps `String` to `(ref $string)`;
    mir/literals.rs plus `ArrayNewData` materialize literals with
    `array.new_data`; the erased path uses `EraseReference`/`RecoverReference`
    rather than the integer box.
  Tests: cc/verify/tests/mod.rs::string_constant_requires_the_distinct_string_shape
    (a String constant with an `Integer` destination is rejected),
    ::rejects_integer_arithmetic_on_string_operands;
    cc/layout/tests.rs::equal_normalized_function_signatures_share_one_signature_id
    (Array Int and Array String keep distinct canonical arrays);
    mir::layout::tests::maps_every_cc_value_shape_to_its_specified_mir_type;
    driver polymorphism_erasure_audit::erased_string_box_preserves_nonempty_contents
    and generic_aggregate_audit::generic_string_array_preserves_observable_contents
    execute nonempty string contents through the erased and generic paths.
  Input boundary: source, malformed CC, and executed Wasm.
  Commands: common commands above.
  Result: pass; executed under Wasmtime.
  Revision: cc8cf2c + the GC-string change in this worktree.
  Gaps: none.
```

```text
SP-03:
  Implementation: cc/scalar.rs (full CC vocabularies), mir/numeric.rs
    (`From<cc::UnaryOp>`, `TryFrom<cc::BinaryOp>`), target_intrinsics/,
    wasm/lower/structure/ops.rs::primitive, wasm/lower/structure/unary.rs
  Tests: mir/gc_tests/binary_matrix::verifies_and_executes_every_cc_binary_scalar_variant_on_both_targets
    (all CC binary variants), mir/gc_tests/unary::lowers_unary_and_conversion_operations_on_both_targets
    (all 10 CC unary variants), driver tests/scalars.rs::scalar_intrinsics_are_reachable_from_source_and_execute_with_documented_semantics
    (asserts every operation name appears in lowered Core)
  Input boundary: source and CC fixtures
  Commands: common commands above
  Result: pass; executed
  Revision: cc5d0f4 + uncommitted
  Gaps: none
```

```text
SP-04:
  Implementation: wasm/lower/structure/ops.rs (`i32.add/sub/mul/and/or/xor/shl/shr_s/shr_u`)
  Tests: driver tests/scalars.rs::shift_counts_are_taken_modulo_32 asserts
    `1 shl 32 = 1`, `1 shl 33 = 2`, `3 shl 31 = i32.min`,
    `(-8) shr 33 = -4`, `(-1) zshr 1 = 2147483647`; ...::scalar_intrinsics... 
    asserts `2147483647 + 1 = intNeg 2147483647 - 1`; binary_matrix checks
    IntAdd/Sub/Mul/And/Or/Xor/Shl/Shr/Zshr exact values
  Input boundary: source and executed Wasm
  Commands: common commands above
  Result: pass; executed under Wasmtime
  Revision: cc5d0f4 + uncommitted
  Gaps: none
```

```text
SP-05:
  Updated obligation (2026-10-07): Raw IntQuot/% remain truncating; zero and quotient overflow trap. Public library div/mod handle zero. The previous record incorrectly claimed public division traps on zero.
  Evidence: intrinsic-implementations-2026-10-07.md
```

```text
SP-06:
  Updated obligation (2026-10-07): The former compiler floor helpers have been removed. Their old signed-divisor tests did not prove official Euclidean behavior. Replacement source evidence covers the ordinary library wrappers and retired bindings.
  Evidence: intrinsic-implementations-2026-10-07.md
```

```text
SP-07:
  Implementation: mir/numeric.rs F64 mapping, wasm/lower/structure/ops.rs
    (`f64.add/sub/mul/div/eq/ne/lt/le/gt/ge`), wasm/lower/structure/unary.rs F64Neg
  Tests: mir/gc_tests/binary_matrix (exact Number results/comparisons);
    driver tests/scalars.rs::scalar_intrinsics... `checkNaN` (`0/0 /= 0/0`);
    ...::number_operations_preserve_signed_zero (`-0.0 == 0.0` true and
    `1/0 > 1/-0` true)
  Input boundary: source and executed Wasm
  Commands: common commands above
  Result: pass; executed under Wasmtime
  Revision: cc5d0f4 + uncommitted
  Gaps: none
```

```text
SP-08:
  Implementation: cc/verify/scalar.rs, mir/verify/instruction/primitive.rs,
    mir/verify/instruction/unary.rs, mir/verify/instruction/mod.rs
    (Boolean constant canonical check)
  Tests: mir/gc_tests/binary_matrix (BooleanAnd/Or/Eq/Ne, CharEq..CharGe);
    driver tests/scalars.rs::char_operations_preserve_bmp_scalar_values
    (`'A'`, `'é'`, `U+FFFD`); cc/verify/tests.rs::rejects_boolean_logic_on_integer_operands
    and ::rejects_a_comparison_with_an_integer_result;
    mir/verify/tests/scalar.rs::rejects_boolean_logic_on_i32_operands and
    ::rejects_a_boolean_constant_that_is_not_canonical
  Input boundary: source, malformed CC, malformed MIR
  Commands: common commands above
  Result: pass; executed under Wasmtime
  Revision: f2c43af + this worktree
  Gaps: none for the backend operation slice. Source astral Char literals are
    rejected before type checking to agree with the official lexer;
    rejects_astral_character_literals_before_typechecking verifies this source
    boundary. BMP character operations still execute under Wasmtime. The
    backend scalar representation and operation coverage are unchanged.
```

```text
SP-09:
  Implementation: mir/numeric.rs I32ToF64/F64ToI32Sat;
    wasm/lower/structure/unary.rs `emit_saturating_f64_to_i32`
  Tests: mir/gc_tests/unary::lowers_unary_and_conversion_operations_on_both_targets
    (NaN -> 0, `2^31` -> i32.max, `-2^31-0.5` -> i32.min);
    driver tests/scalars.rs::number_to_int_saturates_at_infinities_nan_and_the_i32_bounds
    asserts 2147483647.9 -> 2147483647, -2147483648.0/-2147483648.9 -> i32.min,
    +inf -> i32.max, -inf -> i32.min, NaN -> 0, -3.9 -> -3
  Input boundary: CC fixture and source
  Commands: common commands above
  Result: pass; executed under Wasmtime
  Revision: cc5d0f4 + uncommitted
  Gaps: none
```

```text
SP-10:
  Updated obligation (2026-10-07): Scalar division no longer generates helpers. Conversion reachability remains in its owning generic-erasure topic. Reserved allocator/codec providers share signatures with the emitter and reject malformed MIR consumers.
  Evidence: intrinsic-implementations-2026-10-07.md
```

```text
SP-11:
  Implementation: cc/verify/scalar.rs, cc/verify/ops/mod.rs,
    mir/verify/instruction/primitive.rs, mir/verify/instruction/unary.rs,
    mir/verify/instruction/mod.rs, mir/verify/mod.rs (call signatures)
  Tests: cc/verify/tests.rs::rejects_integer_arithmetic_on_number_operands,
    ::rejects_number_comparisons_on_integer_operands,
    ::rejects_boolean_logic_on_integer_operands,
    ::rejects_a_comparison_with_an_integer_result,
    ::rejects_int_to_number_on_a_number_operand;
    mir/verify/tests/scalar.rs::rejects_i32_arithmetic_on_f64_operands,
    ::rejects_f64_arithmetic_on_i32_operands,
    ::rejects_boolean_logic_on_i32_operands,
    ::rejects_an_integer_comparison_that_produces_i32,
    ::rejects_a_boolean_constant_that_is_not_canonical,
    ::rejects_a_call_with_the_wrong_argument_type
  Input boundary: malformed CC and MIR
  Commands: common commands above
  Result: pass
  Revision: cc5d0f4 + uncommitted
  Gaps: none; String arithmetic rejection is covered by SP-02.
```

```text
SP-12:
  Implementation: psrs-backend compile pipeline (Core optimization, P9 MIR
    optimization, Wasm structure/encode, wasmparser validation)
  Tests: mir::gc_tests::optimized_and_unoptimized_arithmetic_agree_on_an_oracle
    lowers `(7 + 5) * 3 - (7 + 5)` from CC, executes the unoptimized MIR,
    optimizes with `mir::opt::optimize`, validates and executes the optimized
    MIR, and compares both to the Rust wrapping-i32 oracle; every driver
    tests/scalars.rs execution test runs the optimized artifact through
    `compile_source`/Wasmtime; the negative trap test asserts traps survive
    optimization; mir/gc_tests run the validator.
  Input boundary: CC fixture, source, and executed Wasm.
  Commands: PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-backend
    optimized_and_unoptimized; common commands above.
  Result: pass; both pipelines produced the oracle value under Wasmtime.
  Revision: f2c43af + this worktree.
  Gaps: none.
```

```text
SP-13:
  Implementation: psrs-hir/src/intrinsic.rs (Intrinsic::StringToBytes and
    Intrinsic::BytesToString) and its bootstrap names in psrs-hir resolve;
    psrs-typecheck assigns `String -> Array Int` and `Array Int -> String`;
    psrs-core/src/lower/string_bytes.rs with the verifier arm in
    psrs-core/src/verify/expr/string_bytes.rs; the CC assignment kinds and
    psrs-backend/src/cc/lower/string_bytes.rs with the verifier in
    cc/verify/ops/string_bytes.rs; psrs-backend/src/mir/lower/assignment_string.rs
    (MIR `StringToBytes`, plus `BytesToString` staged through a transient
    buffer, a `list<u8>` list copy whose byte store range-checks each element,
    and the strict `bytes_to_string` boundary helper); the Wasm emission of both
    in psrs-backend/src/wasm/lower/structure/arrays.rs.
  Tests: psrs-driver tests/scalars.rs::
    string_to_bytes_yields_the_canonical_utf8_encoding,
    bytes_to_string_round_trips_canonical_utf8,
    bytes_to_string_traps_on_malformed_utf8,
    bytes_to_string_traps_on_out_of_range_elements. The first asserts the exact
    byte sequence and length for `"A"`, `"é"`, `"😀"`, and `""`; the second
    re-encodes `bytesToString` output for `[104,105]`, `[195,169]`,
    `[240,159,152,128]`, and `[]`; the last two assert a non-success exit.
  Input boundary: source through P10, executed under Wasmtime.
  Commands: PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-driver --lib
    tests::scalars::; common commands above.
  Result: pass under Wasmtime 49.0.1; the four-byte sequence round-trips through
    both intrinsics and neither malformed input yields replacement text.
  Gaps: no source-level string length or index intrinsic exists yet, so
    `bytesToString` is observable only through a re-encode.
```

## Remaining work and blockers

- There is still no source-level string length or index operation, so a converted
  string can only be observed through `stringToBytes`.

The former floor-helper evidence was superseded on 2026-10-07. Public Euclidean
arithmetic now remains library-owned; see
[intrinsic implementation acceptance](intrinsic-implementations-2026-10-07.md).

## Number truncation extension (2026-10-07)

This extension adds NumberTrunc to SP-03 and SP-07; the existing NumberToInt
saturation contract remains separate. The HIR registry owns numberTrunc's
Number -> Number scheme. Core verification, CC lowering/verification and MIR
numeric lowering/verification preserve that contract; Wasm emits f64.trunc.
These mappings are in intrinsic/registry.rs, core/verify/types/mod.rs,
cc/lower/scalar.rs, cc/verify/scalar.rs, mir/numeric.rs,
mir/verify/instruction/unary.rs and wasm/lower/structure/unary.rs.

SP-07 and SP-12 execution is supplied by driver tests/number_trunc.rs::
number_trunc_preserves_number_range_nonfinite_values_and_signed_zero and
backend mir/gc_tests/number_trunc.rs::
optimized_and_unoptimized_number_trunc_preserve_zero_sign_and_range.
The source test executes fractions, values beyond i32, both zero signs,
NaN and infinities. The CC fixture executes both unoptimized and optimized
MIR, observes negative zero by reciprocal sign, and retains a Number beyond
i32 range. Both artifacts return 42 under Wasmtime 49.0.2.

SP-11 rejection evidence extends the existing CC/MIR malformed unary operand
tests to NumberTrunc/F64Trunc. The source test
number_trunc_checks_foreign_operand_and_result_contracts additionally rejects
unused wrong operand, result and polymorphic foreign schemes. The tested
revision is c13a078 plus this extension; local raw reports remain regenerable.

```sh
PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-driver --lib tests::number_trunc
PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-backend optimized_and_unoptimized_number_trunc
```

Both focused commands pass (2 source tests and 1 optimization test; execution
is mandatory). Integrated validation and the unchanged standard-library wrapper
checks are recorded in the [checkpoint](../stdlib/number-trunc-2026-10-07.md).
This extension does not claim support for other Number rounding operations.

### Number floor and ceiling extension

NumberFloor/NumberCeil extend SP-03 and SP-07 through the authoritative HIR
registry and Core/CC/MIR operand/result checks, lowering to f64.floor/f64.ceil.
Existing CC and MIR malformed-unary tests cover both operations. Driver
`tests::number_rounding` executes fractions, Number range beyond i32, nonfinite
values and reciprocal observations of signed zero, and rejects invalid foreign
schemes. Backend `optimized_and_unoptimized_number_floor_and_ceil_preserve_sign_and_range`
executes both optimization paths. These primitives discharge rounding only;
library Int clamping and the ECMAScript round tie policy remain library-owned.

This extension does not establish completion of the scalar topic or add MIR
constant folding for these operations.

## Saturated primitive elaboration: 2026-10-25

Starting checkout: `master` at `84f81d56`, with only the existing untracked
`output/` directory. This is a #101 runtime-coverage slice. The package stays
`b817f3d` / `fnv1a64-v1:acd7fdd2f2a78577`; all 479 payload files match the
accepted initialization-board baseline.

The baseline records `2288.purs` exceeding the ten-second guest bound. A
pre-change current-checkout release run reproduces it. Both compiler diagnosis
reports `/tmp/psrs-2288-{before,after}.json` accept the same source/library
inputs. Its P9 MIR has five `ClosureNew` and five `ClosureCall` operations per
`sliceRange` iteration before this change and none afterward. Mandatory
primitive linking introduced these immediately applied wrappers after P7 had
already completed, so optional Core inlining could not remove them.

`psrs-core::primitive` now recognizes saturated checked primitive identities
by registered arity before expanding bare globals. It elaborates operands in
source order and produces the existing typed operation, retaining the original
operation occurrence's provenance across module inlining. Bare and partial
applications keep their typed lambda expansion. The owning linking boundary
still verifies the complete candidate before publishing it. No library
algorithm, registry or execution-limit change is involved.

### Complete runtime acceptance

The final audited result is **317/340**, recovering only `2288.purs` with no
lost agreement. All 317 completions exit zero. All 365 roots, 25 unchanged FFI
exclusions and 74 support sources are accounted for, with exact coverage of
439 corpus sources, 1,206 compiler input files and 479 package payload files.
The 23 residual programs are 11 P5 typecheck, three P5 kind check, five P3
resolve, two P0 lex, `TCOMutRec`'s unchanged assertion trap, and BigFunction's
incomplete allocation failure (-6, 37.005 seconds under 8 GiB). No residual
failure observation changes. No guest timeout remains.

The complete evidence is `/tmp/psrs-scoreboard-next-acceptance/`:
`summary.json`, `results.json`, `measurement.json`, `acceptance-audit.json`,
every root's log and the archived compiler/library inputs. The frozen suite
SHA-256 is `5e51a2831a1634a606b5787e760e66aab0e20396481862dd5ec9a8aead6d71e8`.
Wasmtime is 48.0.1, with four workers, the unchanged ten-second guest bound,
524288-byte engine stack and compiler bounds.

The result combines 94 retained complete executions from
`/tmp/psrs-scoreboard-next-full-r3/` and a successful 271-root continuation in
`/tmp/psrs-scoreboard-next-runtime-remaining/`. An independent temporary build
filled `/tmp`; the first runner exited 1 when `Conditional` could not write
its component. After cleaning that build, all unretained/incomplete cases were
repeated. Both cohorts have identical executable and input hashes, package,
engine and resource limits. The continuation exits 0 in 1,635.631 seconds;
no combined elapsed time is claimed. Aggregation and artifact audit scripts
are `/tmp/psrs-scoreboard-next-{combine,audit}.py`. Later independent builds
use the project `target/` directory rather than bounded `/tmp` storage.

### Validation and scope

Required-runtime workspace validation exits 0: 79 targets, 2,412 passed,
zero failed and seven ignored. Formatting and Clippy with warnings denied pass.
The separately executed frontend boards retain L1 904/908, L2 76/76,
L3 50/50, L4 65/65, L5 101/101 and role agreement 12/12. Logs are
`/tmp/psrs-scoreboard-next-workspace-r3.log`,
`/tmp/psrs-scoreboard-next-clippy-final.log` and
`/tmp/psrs-scoreboard-next-frontend-r3.log`.

Regression tests cover wrapper-free nested saturated calls, bare callable
retention, operand evaluation exactly once in source order through shared
array writes, trapping operands even when multiplied by zero, and imported
operation provenance. All 20 integration tests pass, including the exact
`unsafeCoerce` byte range. An incompatible scalar-to-array coercion still
fails at P8, now through aggregate conversion rather than a wrapper capture.
A separate CLI artifact executes in 0.740 seconds and prints `10000\nDone\n`
with exit 0 and empty stderr; `/tmp/psrs-2288-after-execution.json` retains its
hash. This focused timing is not a general performance guarantee.

This establishes one recovery, not completion of #101 or the runtime gate.
Its first-execution `Corpus cases` recount is one (`TCOMutRec`). BigFunction
remains an incomplete compiler verdict rather than an assigned compiler-stage
or guest failure. Output is observed, not globally compared against upstream
execution goldens.
