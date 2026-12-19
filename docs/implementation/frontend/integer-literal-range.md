# Integer Literal Range Acceptance

**Feature:** [F-02](../../feature/F-02-portable-programs.md)

**Design:** [Type inference](../../design/frontend/type-system/type-inference.md)
and [representation boundaries](../../design/D-01-frontend-and-ir-boundaries.md).

**Status:** IR-01 through IR-07 are Verified for this source-literal topic.
The complete 2026-11-01 runtime measurement is **330/340**, recovering the
unchanged official `NegativeIntInRange.purs` against 329/340. Broader #101,
BE-04 coverage and the complete runtime gate remain open.

## Baseline and ownership

Starting commit: `6ea6ee71527154e1e786139eefbf1aa35c699298`, with no tracked
changes. The unrelated untracked `output/` directory is preserved.
The unchanged official `passing/NegativeIntInRange.purs` declares an unused
`n :: Int; n = -2147483648` and logs `Done` from `main`.

On 2026-10-31, the frozen release CLI diagnosis with `--trace --timeout 20`
rejects that file in 2001 ms with source-origin `P5 typecheck / IntOutOfRange`
at bytes 77..87, the positive operand `2147483648`. The report records a
complete input set and an observed execution prefix ending in rejection of
`driver.frontend.lower_program_to_core`; no Core output is produced. That
coarse trace does not establish a finer instrumented pass or canonical artifact
divergence. Evidence: `/tmp/psrs-int-literal-range/before.json` and its replay
bundle.

At the starting commit, the P5 expression-inference owner calls `parse_int_literal` before
the surrounding resolved function application is checked. That operation
requires an i32, and both inferred expressions and THIR use `Integer(i32)`.
Core also uses `Integer(i32)`. P4 correctly lowers unary minus to an application
of its resolved, ordinary in-scope `negate`; changing that resolution would
violate the [desugaring contract](../../design/frontend/semantics/desugaring.md).
Pattern inference shares the parser but already receives signed pattern text.

## Initial native and target observations

These are measured reference observations, not a newly adopted language rule
or a completed representation design. All sources and results are retained in
`/tmp/psrs-int-literal-range/observations.json`.

The serial native probe uses PureScript 0.15.16 and Node v26.8.1 with the clean
official Prelude v6.0.1 checkout at
`f4cad0ae8106185c9ab407f43cf9abf05c256af4`, matching the package's upstream pin.
Its official JS FFI is used without target-library substitutions. Each case
compiles all Prelude `src/**/*.purs` plus `Main.purs` using `purs compile
--json-errors -o OUTPUT`. Accepted output is loaded as an ES module and its
exported numeric `main` is printed. Native compilation is bounded at 30 seconds
and Node execution at 10 seconds.

The same sources are diagnosed serially by the frozen target CLI (SHA-256
`4e2570b4e1434eb76f89c1ca48801c13f3fb415528900c0da12a42d7cdcf4273`), with a
20-second worker bound and 30-second outer bound. All input sets are complete;
there are no timeouts, crashes or exclusions. Target results are **compile
evidence only**, not Wasm executions.

There are **32 probes**: native accepts 15, all actually execute under Node
with exit zero; native rejects 17 with `IntOutOfRange`. The target accepts two
and rejects 30 in P5 with that code. There are **13 acceptance mismatches**,
all native-accepted / target-rejected. These probes are not an official-suite
denominator and do not change a scoreboard number.

Unless stated otherwise, each source imports Prelude and defines
`main :: Int; main = EXPRESSION`. Let `W` below denote the source text
`2147483648`, not a variable or binding.

| Probe | Expression or additional declarations | Native result | Initial target compile |
| --- | --- | --- | --- |
| maximum | `2147483647` | 2147483647 | accepts |
| positive-overflow | `W` | IntOutOfRange | rejects |
| minimum | `-W` | -2147483648 | rejects |
| negative-overflow | `-2147483649` | IntOutOfRange | rejects |
| negative-huge | `-999999999999999999999999999999999999` | IntOutOfRange | rejects |
| minimum-hex | `-0x80000000` | -2147483648 | rejects |
| hex-overflow | `0x80000000` | IntOutOfRange | rejects |
| explicit-negate-minimum | `negate W` | -2147483648 | rejects |
| qualified-negate-minimum | `P.negate W`, with only `import Prelude as P` | -2147483648 | rejects |
| double-minimum | `-(-W)` | -2147483648 | rejects |
| shadow-identity | hide imported negate; declare `negate :: Int -> Int; negate x = x`; evaluate `-W` | IntOutOfRange | rejects |
| shadow-constant | hide imported negate; declare `negate :: Int -> Int; negate _ = 42`; evaluate `-W` | IntOutOfRange | rejects |
| local-constant | `let negate _ = 42 in -W` | IntOutOfRange | rejects |
| local-identity | `let negate x = x in -W` | IntOutOfRange | rejects |
| direct-ignored-argument | `(\_ -> 42) W` | IntOutOfRange | rejects |
| unreferenced-overflow | declare `bad :: Int; bad = W`; main is `42` | IntOutOfRange | rejects |
| unreachable-overflow | `if true then 42 else W` | 42 | rejects |
| subtract-from-zero | `0 - W` | IntOutOfRange | rejects |
| subtract-from-one | `1 - W` | IntOutOfRange | rejects |
| negate-through-local-alias | `let f = negate in f W` | -2147483648 | rejects |
| negate-through-global-alias | declare `f :: Int -> Int; f = negate`; main is `f W` | -2147483648 | rejects |
| negate-through-wrapper | declare `f :: Int -> Int; f x = negate x`; main is `f W` | IntOutOfRange | rejects |
| negative-parenthesized | `-(W)` | -2147483648 | rejects |
| negative-huge-unreachable | `if true then 42 else 999999999999999999999999999999999999` | 42 | rejects |
| negative-known-overflow | `if false then 42 else W` | IntOutOfRange | rejects |
| global-constant-overflow | declare `bad :: Int; bad = W`; main is `negate bad` | IntOutOfRange | rejects |
| local-constant-overflow | `let bad = W in negate bad` | -2147483648 | rejects |
| unreferenced-local-overflow | `let bad = W in 42` | 42 | rejects |
| minimum-pattern | declare `f :: Int -> Int; f (-2147483648) = 42; f _ = 0`; main is `f (-W)` | 42 | rejects |
| overflow-pattern | declare `f :: Int -> Int; f W = 42; f _ = 0`; main is `f 0` | IntOutOfRange | rejects |
| negative-overflow-pattern | declare `f :: Int -> Int; f (-2147483649) = 42; f _ = 0`; main is `f 0` | IntOutOfRange | rejects |
| minimum-pattern-only | same signed-minimum pattern as above; main is `f 0` | 0 | accepts |

The last probe isolates the existing valid signed pattern behavior: failure of
`minimum-pattern` is at its expression operand, not evidence of a broken
minimum-Int pattern parser. The constant-condition probes
`negative-known-overflow` and `negative-huge-unreachable` test a positive wide
literal in a branch; their full source in the observation archive is
authoritative.

Official compiler source inspection explains why arithmetic equivalence alone
does not predict these acceptance results. `Sugar/Operators.hs` lowers unary
minus to ordinary `negate`. `CoreImp/Optimizer/Inliner.hs::inlineCommonValues`
recognizes canonical negate with the Int ring dictionary separately from
binary subtraction. `CodeGen/JS.hs::moduleToJs` checks integer ranges after JS
optimization; `checkIntegers` handles unary-negated numeric literals. The
observations above, rather than an assumed optimizer rewrite, establish each
actual accept/reject result.

A separate native export-liveness probe rejects an unused global `bad = W`
both with the default exports and with `module Main (main) where`. The latter
also reports `UnusedDeclaration`; being private does not discharge the range
obligation. Both compiler logs are retained under
`/tmp/psrs-int-negation-proof/export-liveness-probe/`. A strict/lenient driver
regression covers both forms.

## Implementation and evidence obligations

The states below include final serial validation, executed value comparisons,
the complete runtime measurement and its input audit. They verify this topic,
not the full BE-04 primitive/literal vocabulary.

| ID | Requirement | Current evidence | State |
| --- | --- | --- | --- |
| IR-01 | Preserve mathematical value, checked type and source range until explicit representability conversion; cover standalone and program entry points. | Exact source parser and THIR `SourceInteger`; source-module verification before literal elaboration and normalized verification after it. Private P5 and Core boundary tests execute; final mandatory-runtime workspace validation passes. | Verified |
| IR-02 | Resolve designation, qualification, direct aliases, selected dictionary evidence and shadowing through shared semantic operations. | All 32 reference cases agree in the final frozen release matrix, including all 15 accepts and 17 rejects. Wrong, potentially trapping and undefined canonical-body candidates are rejected in focused tests. The symbolic proof is deliberately bounded, as documented below. | Verified |
| IR-03 | Retain required operand and unused-global range errors while allowing the measured local simplifications before global pruning. | Matrix cases and strict/lenient multi-module tests execute. Dead-branch type validation, local dependency discharge and retained closure captures have direct THIR tests. | Verified |
| IR-04 | Preserve signed minimum patterns and reject out-of-range patterns with source diagnostics. | Matrix positive/negative pattern cases, mandatory Wasmtime value comparisons and an actual minimum-pattern test execute. | Verified |
| IR-05 | Reject pending source integers at every Core entry; retain checked primitive contracts and complete producer evidence. | Both Core lowering entries reject bounded and wide pending nodes. An unused invalid primitive binding still fails at P8 after successful sign folding. Missing root/nested/unsolved dictionary evidence is an explicit error, not a successful empty result. | Verified |
| IR-06 | Recover the unchanged official passing case and retain official `IntOutOfRange` diagnostic acceptance. | Final frozen diagnosis recovers the unchanged official passing case; the official rejection remains IntOutOfRange and release L4 retains 65/65. | Verified |
| IR-07 | Execute value-sensitive source cases, compare native results and remeasure the complete runtime board before publishing a count. | The 15 accepted source cases feed a mandatory Wasmtime program returning 42; the same program returns 42 under pinned native Prelude/Node. Final compiler validation and the complete 330/340 runtime board pass; the full input audit has no lost agreement or changed residual failure observations. | Verified |

### Representation and ownership

`psrs_span::IntegerLiteral` separates normalized numeric text from host/target
width. It preserves an arbitrary-size canonical magnitude, exact sign change,
zero and decimal/hexadecimal equality. The lexer removes numeric separators;
malformed manually constructed HIR is rejected rather than converted to an
unknown or fabricated value. Patterns use the same parser and retain the
existing checked i32 coverage representation.

Expression literals survive inference and finalization as THIR
`SourceInteger`. `psrs_thir::literal::elaborate` first verifies the complete
source module, including branches which normalization may later discard.
The literal pass follows checked producer definitions and already-selected
instance/superclass evidence. Canonical declaration identity selects a source
sign candidate; its actual selected implementation must prove `IntNeg x` or
`IntSub 0 x` at an `Int -> Int` use. Direct value aliases retain that origin;
new wrapper lambdas do not. Unknown foreign terms, casts, effects, traps and
unproved terms grant no sign proof. Nullary partial values such as
`Prim.undefined` are rejected by the same intrinsic effect metadata.

Closed Boolean proofs can select a branch. Unused inert local values can
then disappear through lexical dependency analysis, including dictionary uses
and closure captures. Ordinary calls do not erase wide arguments. Every
remaining mathematical literal in every declaration must convert exactly to
i32 before Core or whole-program pruning. Core explicitly rejects residual
source nodes, even if their value would fit. Only the normalized and reverified
module and its closed interfaces are published. Missing declaration or
wanted-evidence results now produce an explicit internal diagnostic.

The literal pass retains all external bindings and checked source signatures.
An explicit primitive's interpretation is conditional on its original P8
source-wide contract; P8 remains the validation owner, including for unused
bindings. Literal folding does not erase or reimplement that obligation.
Ordinary runtime operands keep the library's ordinary implementation and i32
wrapping semantics. No official library source or corpus file is changed.

The proof interpreter is limited to 4096 term/evidence steps and is intentionally
partial. It leaves an unproved literal obligation intact; it does not assert
arbitrary extensional equality of user functions or claim full compile-time
evaluation. This measured slice does not establish every primitive/literal
context or complete BE-04. Governing contracts are
[D-01](../../design/D-01-frontend-and-ir-boundaries.md),
[type inference](../../design/frontend/type-system/type-inference.md),
[desugaring](../../design/frontend/semantics/desugaring.md), and
[Core optimization](../../design/backend/opt/core.md).

### Focused observations

The source-stage provisional release matrix is
`/tmp/psrs-int-negation-proof/source-matrix/`: **32/32 acceptance agreement**,
15 accepts and 17 `IntOutOfRange` rejects, with complete input sets and actual
runner exit zero. Its CLI SHA-256 is
`2a2f0fd8958d78eecd52dded0ac857edc56003b24368182a0c97a4788767285c`.
Later effect/metadata guards and regression tests still require final frozen
validation; this provisional binary is not the final acceptance artifact.

The maintained case sources are `crates/psrs-driver/src/tests/integer_literals/`.
The runtime program compares all 15 accepted values against their native
observations, passing values through recursion. Its expected minimum is built
independently from bounded operands. It also checks minimum-pattern matching
and runtime negation of the minimum. With `PSRS_REQUIRE_WASMTIME=1`, focused
driver tests actually execute and return the asserted guest value **42**;
stdout/stderr are empty. Evidence is
`/tmp/psrs-int-negation-proof/driver-literal-tests-v2.log`.

The same alpha-renamed source modules and maintained runtime program compile
with PureScript 0.15.16 and pinned official Prelude v6.0.1, then execute under
Node v26.8.1 with exit zero and stdout `42`. Source SHA-256 hashes and terminal
status are retained in `/tmp/psrs-int-negation-proof/native-runtime/summary.json`.
Representation, source-type validation and closure-dependency tests are in
`representation-tests.log`; subsequent producer-evidence guards are in
`evidence-tests.log` under the same investigation directory.

These focused compile and execution observations are superseded by final
frozen acceptance below. Broader #101 work remains open.

### Superseded foundation evidence

Before THIR source-literal elaboration was implemented, the representation
foundation alone passed 2550 workspace tests (zero failed, seven ignored,
79 targets), formatting, Clippy and all frontend boards, with unchanged inputs.
Its evidence remains `/tmp/psrs-int-literal-foundation-validation-v2/`.
That snapshot still rejected the official passing case and all 13 initial
mismatches. It does not validate the later elaborator. The first foundation
run's module-layout failure is retained in
`/tmp/psrs-int-literal-foundation-validation/`; the root was moved to
`integer/mod.rs` before the successful rerun.

### Final serial validation and frozen replay

The first final snapshot, `/tmp/psrs-int-literal-final-validation-v1/`, passes
formatting and Clippy but fails two existing exact-diagnostic regressions.
The new missing-result guard repeated an internal error for an instance already
rejected by coherence checking. The corrected guard applies only when the
module has no existing error, preserving the source rejection and preventing
successful publication. The failed snapshot is retained as failure evidence.

The corrected v2 snapshot completes all nine serial validation steps with exit
zero and all **1307** selected compiler, runner and fixture inputs unchanged.
Mandatory Wasmtime workspace validation reports **2565 passed, zero failed,
seven ignored across 79 targets**. Formatting and all-target Clippy pass.
Release boards retain L1 904/908, L2 failing 76/76 and passing 409/413, L3 50/50,
L4 65/65, L5 101/101 and roles 12/12. Evidence is `state.json`,
`workspace-summary.json` and individual logs under
`/tmp/psrs-int-literal-final-validation-v2/`.

The final frozen CLI SHA-256 is
`6b0269f1a46aa90f73a8dea21603873ae5a25c02f3ce087070f616eb0b453053`;
the final suite SHA-256 is
`d69bddbc7a2187d417b46340c65466cd8be223bed4e361a8d7937be92db921a2`.
All 32 reference probes agree in the frozen replay: 15 accepts and 17
source-origin `IntOutOfRange` rejections. The unchanged official passing case
recovers and the official failing case retains that code.
`official-compare.log` records a compatible cohort, identical observed inputs
and a rejected-to-completed change at `driver.frontend.lower_program_to_core`.
It does not claim canonical artifact divergence or embedded build-toolchain
agreement.

After validation and replay, the v2 orchestrator failed only to extract the
suite path: Cargo reports `tests/suite/main.rs` rather than its assumed
`tests/suite.rs`. The v3 orchestrator resumes those successful records with
corrected extraction, without rebuilding or altering compiler inputs. Its
terminal state is `/tmp/psrs-int-literal-acceptance-v3-state.json`.

### Complete runtime acceptance

The focused official run terminates zero: **1/1**, guest exit zero and stdout
`Done`, in 24.608 seconds. Evidence is
`/tmp/psrs-int-literal-runtime-focused-v2/{summary.json,NegativeIntInRange.purs.log}`.
The same case executes inside the full inventory with guest exit zero and
stdout `Done` in 22.97 seconds.

The complete frozen four-worker run finishes on **2026-11-01 (Asia/Shanghai)**
with actual runner exit zero in **1739.039 seconds**: **330/340**, all agreeing
exits zero. Only `NegativeIntInRange.purs` recovers against accepted 329/340;
there is no lost agreement or changed residual failure observation. All 365
roots, 25 unchanged FFI exclusions and 74 support sources are accounted for.
The remaining ten are four P5 typecheck, three P5 kind check, two P0 lex and
the unchanged `TCOMutRec` assertion trap. No incomplete compiler verdict remains.

Compiler, guest, engine-stack and worker limits, corpus and locked library are
unchanged. `BigFunction` still executes within its original compiler-only
8 GiB / 90-second bound. The full audit verifies **1258 compiler inputs**,
**48 separate source/JSON fixture inputs**, **439 corpus sources** and
**483 locked library payloads**, plus the archived runner. Library lock
`e3ff8e67765378f8d55705ca9a4cb0faf62fca68` /
`fnv1a64-v1:fdb4277b63c2ecb3` is unchanged. The locked payload/fixture archive is
`/tmp/psrs-int-literal-locked-inputs-v2/`.

Evidence is under `/tmp/psrs-int-literal-runtime-full-v2/`:
`terminal-status.json`, `summary.json` and `acceptance-audit.json`.
`/tmp/psrs-int-literal-final-validation-v2/requirements-audit.json` verifies all
seven requirements, all 32 reference expectations and the exact 16 native/current
runtime program source hashes. This topic has complete local acceptance;
broader #101 coverage and the runtime gate remain open. Output is recorded
rather than compared with upstream goldens. Git-blob association is recorded
separately after the topic commit.

### Requirement evidence map

- IR-01: `integer::tests::separates_source_values_from_the_signed_runtime_range`,
  `typecheck::tests::integer_literals::source_integer_survives_to_verified_thir_before_literal_elaboration`,
  the public `rejects_integer_literals_outside_i32` test, and the driver
  `integer_literal_reference_acceptance_composes_across_modules_and_entry_points` test.
- IR-02: driver `integer_literal_sign_candidates_require_the_actual_total_implementation`,
  accepted/rejected reference cohorts and the frozen 32-case replay.
- IR-03: THIR `checks_dead_branch_types_before_discarding_its_range_obligation`,
  `range_errors_remain_on_the_live_branch_with_the_original_origin`,
  `local_literal_dependencies_disappear_only_after_the_sign_use_is_discharged`,
  `a_runtime_closure_keeps_the_range_obligation_of_a_captured_literal`,
  free-local dictionary scope tests and driver
  `integer_literal_range_checks_include_private_unused_globals`.
- IR-04: driver `integer_literal_values_cross_the_actual_runtime_boundary`,
  maintained `Runtime.purs` minimum-pattern comparison and rejected pattern probes.
- IR-05: Core `every_core_lowering_entry_rejects_pending_source_integers`,
  driver `integer_literal_folding_retains_unused_primitive_binding_contracts`,
  and P5 root/nested/unsolved-evidence and atomic dictionary-abstraction tests.
- IR-06: final official passing/failing diagnosis reports, L4 `IntOutOfRange`
  1/1 and the unchanged official program's focused and full actual executions.
- IR-07: required-Wasmtime value execution, pinned native Prelude/Node execution,
  native/current source-hash comparison and the complete audited 330/340 board.
