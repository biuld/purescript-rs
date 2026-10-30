# Applied Backtick Functions

Issue #189 has complete local acceptance on 2026-10-31; remote publication and
integration remain pending. Accepted baseline `34f459b1` has runtime agreement
327/340; the complete remeasurement reaches 328/340. The governing contracts are [D-01](../../design/D-01-frontend-and-ir-boundaries.md),
[resolved desugaring](../../design/frontend/semantics/desugaring.md) and
[resolution](../../design/frontend/semantics/modules-and-resolution.md).

## Baseline and owner — 2026-10-31

Unchanged official `passing/ExtendedInfixOperators.purs` first fails at P5
`TypesDoNotUnify`: expected Array, found Function. Its backtick function is
`comparing null`. The comparable traced baseline
`/tmp/psrs-applied-backtick-diagnosis-before.json` is terminal with complete
inputs, no timeout/crash and an 1845 ms rejected compilation. The parser's old
compound-backtick branch built `Application(left, function)` and then applied
the right operand, losing the source form and reversing the function position.

Official PureScript 0.15.16 `CST/Parser.y` distinguishes `ExprInfix` and the
`exprBacktick` production. Twelve initial exact-source probes are retained in
`/tmp/psrs-applied-backtick-native/results.json`: ten accept and execute under
Node with value 42; observed bare if/let forms reject parsing. The original
maintained differential recorded three passing and nine failing cases.

## Implemented representation

CST now retains `Backtick` with both delimiter ranges, function and operands
for simple and compound forms. P2 converts it to the shared AST source-order
operator chain: symbolic aliases carry unresolved names, backticks carry full
unresolved expressions. P3 resolves those expressions with ordinary scope and
imports and produces a resolved value operator with a function expression and
fixity. Pattern operators remain named; the old optional-local/unused-symbol
value representation is removed.

P4's shared reassociation applies the complete function to left and right,
using fixed left-associative backtick precedence above symbolic aliases.
Parenthesized groups and nested operator expressions remain independent.
Scope verification, normalized verification, alpha-renaming/fresh IDs, kind
annotations, dependency and local scans now visit operator functions.
Backtick-content parsing separately controls top-level ascriptions, preserving
native rejection of a bare annotation while accepting parenthesized and
visible type applications.

## Focused evidence

The shared compiler-owned case data is
`crates/psrs-driver/tests/support/applied_backtick.rs`. Two maintained tests
perform 27 native comparisons: 26 single-module cases and an imported facade.
The latest required-runtime driver run
`/tmp/psrs-applied-backtick-focused-v4.log` passes four driver tests with
21 actual Wasmtime executions, all exit 42. Accepted cases cover applied,
parenthesized, lambda/if/let/case, local shadowing, annotations, explicit type
applications, mixed fixities, operators inside the function, chained
backticks, parameter order, closure capture and imported re-exports. Native
Node observations produce 42 for all accepted inputs; reject cases preserve
`ErrorParsingModule`, `UnknownName` and `ExpectedType` at their owning stages.

Direct syntax and driver tests inspect delimiter/function ranges, unresolved
AST function structure, resolved HIR and normalized ordinary application order.
A forged unresolved local in the operator function is rejected by the HIR
verifier. Existing targeted syntax/AST/HIR/resolution/desugaring unit tests
passed 132 tests; the final serial v2 run below supersedes those early checks.

The complete serial validation, official recovery and terminal full runtime
inventory/input/regression audit are recorded below. The official corpus and
locked library are unchanged.

## Integration failure found by full validation

The first complete workspace run terminates with unchanged compiler inputs:
2524 passed, 15 failed and seven ignored across 79 targets; formatting and
all-target Clippy pass. The failures share a missed section boundary: unchanged
`Data.Profunctor.Star` contains ``(_ `Tuple` x)``. The new binary backtick syntax initially did not enter
section-hole lowering, so resolution rejected `_` and dependent modules then
reported cascading missing interfaces/names. Library sources were not edited.

After the terminal result, CST section heads were generalized to symbolic or
backtick syntax with retained delimiters/function. AST chains and sections now
share one value-operator model, and P3 uses one function-resolution operation
for both. Four added exact native/Node cases exercise left/right holes,
constructor sections and captured function heads; all produce 42. Those cases
are included in the 27 comparisons and 21 target executions above. Eight focused public Except regressions now pass with actual runtime
execution (`/tmp/psrs-applied-backtick-except-regressions.log`); those checks preceded the successful full
serial v2 run recorded below. The failed first run is not passing acceptance evidence.

## Final serial validation and official recovery

Serial v2 terminates successfully with unchanged compiler/fixture inputs:
**2539 passed, zero failed and seven ignored across 79 mandatory-runtime
workspace targets**. Formatting and all-target workspace Clippy with warnings
denied pass. Release boards retain L1 904/908, L2 failing 76/76 and passing
409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12. Evidence is under
`/tmp/psrs-applied-backtick-validation-v2/`; the earlier failed run remains
recorded as failed integration evidence.

The frozen suite SHA-256 is
`d19437a5e705b7847624e2f12307a2f47ccbbb95a462abb06fc470a95d925114`;
the CLI SHA-256 is
`b76679ac3e6a99d2af849ad490d019b662dda1d377062bf6f197d360fa90160f`.
Unchanged official `ExtendedInfixOperators.purs` compiles, validates and
executes: **1/1**, exit zero, with recorded stdout first line `EQ`, in 24.342
seconds for the bounded focused inventory. The harness records the first
stdout line rather than comparing complete output with upstream goldens.
`/tmp/psrs-applied-backtick-diagnosis-audit.json` verifies complete matching
before/after inputs: P5 `TypesDoNotUnify` becomes completed frontend/backend/
component validation without diagnostics. The grouped before trace does not
establish a finer last completed frontend stage or canonical artifact difference.

The complete frozen 365-root four-worker run terminates zero in
**1722.284 seconds**: **328/340** agree, all exiting zero. It recovers only
unchanged `ExtendedInfixOperators.purs` against 327/340, with no lost agreement
or changed residual failure observations. All 25 FFI exclusions remain identical.
The remaining 12 are five P5 typecheck, three P5 kind check, two P0 lex,
`TCOMutRec`'s assertion trap and `BigFunction` without a compiler verdict after
allocation failure under its unchanged compiler-only 8 GiB bound.

`/tmp/psrs-applied-backtick-runtime-full/terminal-status.json` records the
actual runner exit. Its `acceptance-audit.json` verifies all 365 roots, 439
corpus sources, 1247 compiler inputs, six separate validation fixtures and 483
locked library payloads against archived inputs and the current checkout.
The corpus, library and four-worker compiler/guest/stack bounds are unchanged
from accepted 327/340. GitHub Corpus cases is zero after actual official
execution, verified by read. Runtime output is recorded, not compared with
upstream goldens. README/D-04 publish the new measurement only after this audit.

Local topic acceptance is complete; the broader runtime gate and goal remain
open. Final Git-blob verification is retained separately from the source review.
