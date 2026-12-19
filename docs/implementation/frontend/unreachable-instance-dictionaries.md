# Unreachable Instance Dictionaries

Issue #187 has complete local acceptance on 2026-10-30; remote publication and
integration remain pending. The baseline is local commit `bc2a5ba3` with runtime
agreement 325/340. Official unchanged `passing/4483.purs` previously stopped at
P5 `MissingClassMember` for `foo` in an empty instance whose direct context
contains the canonical `Prim.TypeError.Fail` class; it now executes successfully.

## Owner and baseline

The governing contracts are [classes and evidence](../../design/frontend/type-system/classes-and-evidence.md),
[primitive evidence](../../design/frontend/type-system/prim.md), and
[D-01](../../design/D-01-frontend-and-ir-boundaries.md). Instance elaboration
owns the source exemption. Checked expressions and explicit lowering own its
nonreturning dictionary body; runtime representation does not reinterpret a
source class name or invent dictionary fields.

The bounded diagnosis `/tmp/psrs-fail-empty-instance-diagnosis-before.json`
terminates successfully as an operation, but rejects the program at P5 with
complete input fingerprints. Its trace groups the frontend execution and
records no output, so an inner last-completed kind/Core stage is not observed.
The audit is `/tmp/psrs-fail-empty-instance-baseline-audit.json`.

Nine exact-source PureScript 0.15.16 observations are retained in
`/tmp/psrs-fail-empty-instance-oracle/results.json`. Direct canonical `Fail`,
a qualified facade alias to it, and an empty unreachable instance with an
otherwise missing superclass are accepted. Partial nonempty bodies, ordinary
same-spelling classes, an absent `Fail`, and only indirectly implied `Fail`
retain `MissingClassMember`. Malformed `Fail` arguments report
`KindsDoNotUnify`; a closed instance use reports `NoInstanceFound` with the
custom message. The maintained `upstream::unreachable_instances` tests cover
these boundaries and are initially red against the baseline implementation.

## Implemented representation — 2026-10-30

Core already represents a nonreturning target computation with `Trap` at its
checked context type. The inferred expression and THIR models now share a `Trap`
expression, rather than a successful empty record with missing methods. It
preserves the full dictionary type and source span through finalization,
type-variable scope verification and explicit Core lowering. A verifier checks the expression's type and scope; it does not claim
that a trap is unreachable at runtime. P5 owns why source elaboration selects
that body, and the ordinary checked instance context owns its constraints.

Canonical direct `Fail` plus an empty, non-derived body must avoid demanding
method and superclass dictionaries. Other instance checks remain authoritative.
The body uses the ordinary context dictionary lambdas and instance head
quantification; a report-only primitive rule does not justify dropping or
misaligning given parameters. Valid `main` must not trap while initializing an
unused instance. `Prim.undefined` retains its separate unsupported general
runtime contract.

## Validation and acceptance

The maintained differential now passes 15 source comparisons with installed
PureScript 0.15.16 (`/tmp/psrs-fail-empty-instance-differential-v5.log`). In
addition to the nine original boundaries, these cover a polymorphic head with
ordinary context dictionaries, given propagation and imported closed uses,
phantom head variables occurring only in `Fail (Quote a)`, and rejection of
`Partial` or `Warn` as an exemption. The original run recorded four passing and
five failing cases, including extra missing-method diagnostics after valid
custom/kind errors. A later test-only directory collision between the two
closed-use probes was corrected by giving them distinct fixture names.

Three THIR tests verify full record/lexical-polymorphic types, rejection of
out-of-range or unbound types, and checked context compatibility. Five driver
tests require Wasmtime and perform six source-program executions, all exiting
42 (`/tmp/psrs-fail-empty-instance-runtime-v6.log`). They inspect ordinary
context lambda count, instance-head quantification, all method fields including
rank-N fields, and an unsatisfied superclass field. The empty phantom
dictionary retains its quantified head variable even without runtime fields.

The retained backend path enters P8 before dead-code pruning, finds the instance
function and its source-spanned trap in MIR, lowers and encodes unoptimized MIR
with that function still present, and validates the binary with the declared
target feature profile. The normal compiled artifact then executes its valid
entry. Imported/facade and given-constrained producers also execute without an
eager initialization trap. This distinguishes backend survival from merely
compiling an unused `main`.

Serial validation completed all ten steps with unchanged compiler and fixture
inputs under `/tmp/psrs-fail-empty-instance-validation-v1/`. Formatting,
all-target workspace Clippy with warnings denied and all 79 workspace test
targets pass: 2498 tests passed, zero failed and seven ignored, with Wasmtime
required. Release boards remain L1 904/908, L2 failing 76/76 and passing 409/413,
L3 50/50, L4 65/65, L5 101/101 and roles 12/12.

The frozen release suite SHA-256 is
`559bc3014f12eff9cb1ae625502795e9a2916c0d1eb762e3227c8484a5651c3a`;
the frozen CLI SHA-256 is
`39181d4213d42e3efb6f99307e8906e6ab750caafb360886cd21522093fa95ae`.
Official unchanged `4483.purs` now compiles, validates and executes with exit
zero, printing `Done`: 1/1 in 24.94 seconds under the original runtime/compiler
bounds (`/tmp/psrs-fail-empty-instance-runtime-focused/`).
`/tmp/psrs-fail-empty-instance-diagnosis-comparison.json` verifies matching
complete input fingerprints and the same locked library: the before result is
P5 `MissingClassMember`, and the after result completes frontend, backend,
component assembly and validation with no diagnostic. This does not establish
an unobserved finer-grained last completed frontend stage in the before run.

The complete frozen 365-root bounded measurement exits zero in 1754.677 seconds:
**326/340** considered programs agree, all exiting zero. It recovers only
`4483.purs` against 325/340, loses none, and retains identical residual failure
observations. The remaining 14 are seven P5 typecheck, three P5 kind check,
two P0 lex, `TCOMutRec`'s assertion trap and `BigFunction` without a compiler
verdict after allocation failure under the unchanged compiler-only 8 GiB bound.
The original four workers, guest/compiler timeouts and engine stack limits are
unchanged. All 25 FFI exclusions remain identical.

`/tmp/psrs-fail-empty-instance-runtime-full/terminal-status.json` records the
actual runner exit. Its `acceptance-audit.json` verifies all 365 roots, 439
corpus sources, 1241 compiler inputs, six separate validation fixtures and 483
locked library payloads against the archived inputs and current checkout.
The corpus and library are unchanged from the accepted 325/340 baseline.
Runtime output is recorded, not compared with upstream goldens.

## Requirement-to-evidence review

| Requirement | Owner and evidence | State |
| --- | --- | --- |
| Canonical direct `Fail`, empty ordinary body only | Instance elaboration; native direct/facade, partial, namesake, indirect, absent, `Partial` and `Warn` comparisons | Passed |
| Head/context kinds and closed-use errors remain authoritative | Native malformed-Doc and closed-use cases; imported given-constrained consumer | Passed |
| Full dictionary type and quantified head survive | Typed `Trap`, common context lambdas and generalization; method/rank-N, superclass and phantom-head inspection | Passed |
| Type/scope checks remain enforced for nonreturning terms | Three THIR tests for full types, context mismatch, invalid IDs and unbound variables | Passed |
| Body reaches target lowering before pruning | Retained CC/MIR symbol and trap; unoptimized Wasm function encoding and target-profile validation | Passed |
| Valid programs avoid eager traps | Six mandatory Wasmtime executions across retained, imported/facade and given-constrained cases | Passed |
| Official source consumer executes | Unchanged `4483.purs`, focused exit zero with `Done`; identical complete before/after diagnosis inputs | Passed |
| Workspace and frontend coverage remain agreeing | Full 2498-test required-runtime workspace, formatting, Clippy, release L1–L5 and roles | Passed |
| Complete runtime agreement and unchanged input boundaries | Frozen 365-root inventory, package/fixture/source audit and recovery/loss comparison | Passed |

The source review inventory is
`/tmp/psrs-fail-empty-instance-review-inventory.json`. It checks changed Rust
and fixture hashes against the frozen and validated inputs, and enforces the
500-line maintained source limit. Aggregate gate counts are published in README and D-04 after the complete
terminal audit. Final Git-blob verification is retained separately from this
source review.
