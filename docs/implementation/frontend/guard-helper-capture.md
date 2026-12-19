# Bounded Guarded-Case Compilation

This Phase 5 slice under #101 has complete local acceptance on 2026-10-31.
Accepted baseline `ba652c83` measures 328/340; the complete remeasurement
reaches **329/340**, recovering unchanged `BigFunction.purs`. Remote
publication/integration, broader #101 coverage and the runtime gate remain open.

## Contracts and ownership

The governing contracts are [D-01](../../design/D-01-frontend-and-ir-boundaries.md),
[desugaring](../../design/frontend/semantics/desugaring.md),
[type inference](../../design/frontend/type-system/type-inference.md),
[guard acceptance](guards-and-multi-scrutinee-cases.md),
[MIR optimization](../../design/backend/opt/mir.md) and
[control flow](../../design/backend/fp/control-flow-and-tail-calls.md).

P4 owns generated guard fallthrough. Its helpers now capture the saved
scrutinee, outer locals and the next helper through ordinary nested
nonrecursive `let` bindings. A later helper is bound outside its callers;
a token parameter delays its execution. Passing every later helper as a
higher-order parameter had recursively repeated the suffix's inferred types.
The flat THIR type arena did not prevent that earlier inference expansion.

From the first guarded row onward, root alternatives call their own shared
row helper instead of lowering the guarded row again in the root function.
Earlier unguarded rows stay direct. Every helper result is connected to the
original case's expected type by a real call. Source patterns, fresh cloned
local IDs, ranges, coverage provenance and rank-N product fields keep their
existing owners. P5 checks ordinary function types; closure conversion handles
ordinary captures. No private guard-specific typechecking rule is introduced.
Official PureScript 0.15.16 `Sugar/CaseDeclarations.hs::desugarAltOutOfLine`
also uses a lexical token-taking helper for remaining alternatives.

P10's scalar-analysis owner now publishes facts borrowing one immutable
function. Branch and switch queries lazily share those facts while collecting
rewrites; the facts leave scope before mutations. The next iteration computes
new facts after CFG changes. The lattice and unwind-edge rules are unchanged.

The shared MIR CFG owner computes its existing full dominator relation in
reverse postorder and starts intersections from a predecessor's actual set.
Normal, region and unwind-edge callers retain the same edge views. All
optimization passes and verification boundaries remain enabled.

## Baseline and investigation evidence

Evidence is retained under `/tmp/psrs-big-function-investigation/`.

- Fresh bounded original diagnosis crashes in 57902 ms with an allocation
  failure under 8 GiB. The report's input set is partial and no instrumented
  frontend boundary completes; it does not identify a finer last stage or
  canonical artifact divergence. The accepted runtime baseline separately
  archives complete compiler/corpus/library inputs.
- Scaled array/pattern-guard probes isolate repeated helper-type growth to
  P5. One 14-row measurement changes from 8.030 seconds / 146532 KiB peak RSS
  to 0.022 seconds / 10120 KiB after lexical capture. These are individual
  probes, not general compiler-performance claims.
- Finer timing finds repeated MIR verification taking roughly eight seconds
  per call. A class-free 128-equation probe times out at 60 seconds through
  P10, including after scalar-fact reuse alone. With reverse-postorder
  dominance it completes in 13.308 seconds: MIR lowering 0.422 seconds and
  optimization 3.093. Temporary timing edits were removed and hash-verified.
- The intermediate original program compiles in 58.943 seconds, but its
  focused runtime records exit 1 with no output. Although the harness reports
  1/1, `all_agreeing_exits_zero` is false; that result is rejected as recovery.
  The emitted function 460, called from 459, charges frame weight 533424
  against budget 262144 before its body. Shared row bodies remove the
  oversized root activation. Budget constants and engine limits are unchanged.

Intermediate archives remain failed or superseded evidence. An early unbounded
24-row debug execution test was explicitly interrupted; it is not a pass.
The maintained execution test uses 14 rows, with larger release probes and
unchanged official execution retained as separate requirements.

## Regression and final validation evidence

The new structural test first fails on suffix parameters, then on duplicated
root bodies. It checks delayed single-token helpers and root delegation.
Twenty-two targeted guard tests pass with mandatory Wasmtime, covering
short circuiting, fallback, scope, coverage, constraints and single evaluation.
A further test follows fourteen failed guarded rows with an outer capture,
then exercises first-row success: actual results are 42 and 0. Exact native
sources also compile with `purs` and produce those Node values. Four rank-N
tests and the native guarded-polymorphic-result differential pass.

Nine focused MIR optimization tests include opposite constants with colliding
function-local value IDs. Four CFG tests include an independent path-removal
oracle over 128 generated cyclic/sparse-ID graphs and three region boundaries.

Final serial v3 terminates zero with unchanged inputs: **2544 passed, zero
failed and seven ignored across 79 mandatory-runtime workspace targets**.
Formatting, all-target Clippy with warnings denied and every release frontend
board pass: L1 904/908, L2 failing 76/76 and passing 409/413, L3 50/50, L4 65/65,
L5 101/101 and roles 12/12. Evidence is
`/tmp/psrs-guard-helper-validation-v3/`. Earlier serial v1/v2 results do not
certify the later source-body sharing; v3 covers the final combined inputs.

The frozen suite SHA-256 is
`dda341b00c58798ae03d9f0d65f8297ef9301be2947b827a0fffd5d7928b7b5c`;
CLI SHA-256 is
`4e2570b4e1434eb76f89c1ca48801c13f3fb415528900c0da12a42d7cdcf4273`.
Final release binaries exactly match those used by the focused inventory.
The unchanged official program executes **1/1, guest exit zero, recorded
stdout first line `Done`**, in 41.444 seconds. No other validation or compile
job ran concurrently with that inventory. Evidence is under
`/tmp/psrs-guard-helper-runtime-focused-v3/`.

## Complete runtime acceptance

The complete frozen 365-root four-worker run terminates zero in
**1712.825 seconds**: **329/340** agree, all exiting zero. It recovers only
unchanged `BigFunction.purs` against 328/340, with no lost agreement or changed
residual failure observations. All 25 FFI exclusions and 74 support sources
remain accounted for. The remaining 11 are five P5 typecheck, three P5 kind
check, two P0 lex and the unchanged `TCOMutRec` assertion trap. No incomplete
compiler verdict remains.

`/tmp/psrs-guard-helper-runtime-full-v3/terminal-status.json` records the actual
runner exit. Its `acceptance-audit.json` verifies all 365 roots, 439 corpus
sources, 1248 compiler inputs, six separate validation fixtures and 483 locked
library payloads against archived inputs and the checkout. Both focused and
full archives match the final validated snapshot. The official corpus,
lock e3ff8e6 / `fnv1a64-v1:fdb4277b63c2ecb3` and library payloads are unchanged.
Compiler, guest, engine-stack and worker limits retain their baseline values,
including BigFunction's compiler-only 8 GiB / 90-second bound.
Output is recorded, not compared with upstream goldens.

Local slice acceptance is complete; broader #101 coverage and the runtime gate
remain open. Git-blob association is recorded separately after the topic commit.
