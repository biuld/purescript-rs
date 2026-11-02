# Qualified Sequencing Acceptance

**Feature:** [F-02](../../feature/F-02-portable-programs.md)

**Design:** [D-01](../../design/D-01-frontend-and-ir-boundaries.md) and
[resolved HIR desugaring](../../design/frontend/semantics/desugaring.md).

**Status:** Local acceptance verified on 2026-11-02. The complete frozen runtime
measurement is **332/340**, recovering both official qualified programs without
lost agreement or changed residual failure observations.
This is source coverage under #101 / FE-05 / BE-01, not completion of those rows.

## Baseline and first observed boundary

Starting commit: `5dfc5c202f66dc04b0de653c55d7eccf78cfc3c9` with no tracked
changes. The unrelated untracked `output/` directory is preserved.
The frozen CLI is `/tmp/psrs-int-literal-final-validation-v2/psrs-frozen`,
SHA-256 `6b0269f1a46aa90f73a8dea21603873ae5a25c02f3ce087070f616eb0b453053`.
Its source association with this commit is verified in the preceding topic's
`committed-input-audit.json`.

The five-case bounded trace baseline is
`/tmp/psrs-qualified-notation-baseline-v2/`. Explicit input lists include each
qualified case's support module; the 20-second worker and 30-second outer
bounds finish normally, with complete inputs. QualifiedDo rejects in P5 with
NoInstanceFound for Bind; QualifiedAdo rejects for Apply. Do, Ado and
RebindableSyntax pass. The first v1 invocation omitted IxMonad and reported
P3 ModuleNotFound; it is retained as input-selection failure evidence, not the
semantic baseline.

Actual parse/AST command output records the earlier loss: CST Do has no
qualifier field, and AST introduces unqualified bind/map/apply before P3.
The parser consumes the prefix and dot without preserving them. The coarse
trace observes rejection at the frontend-to-Core execution boundary, not a
canonical artifact divergence. The normative owner of sequencing calls is P4,
but the starting AST eagerly constructs those calls.

## Native and target observations

Native reference measurements use PureScript 0.15.16, Node v26.8.1 and clean
official Prelude v6.0.1 at f4cad0ae8106185c9ab407f43cf9abf05c256af4.
Commands compile pinned Prelude plus each explicit source set with a 30-second
bound, then execute accepted numeric main exports under Node with a 10-second
bound. The same sources are diagnosed by the frozen target with 20/30-second
bounds. No compiler, corpus or official library source is altered for a probe.

The 21 sources/results are retained in:

- `/tmp/psrs-qualified-native-probes-v1/` (16 cases),
- `/tmp/psrs-qualified-native-projections-v1/` (two cases),
- `/tmp/psrs-qualified-native-binders-v1/` (three cases).

Native accepts 15 and rejects six; all accepted values actually execute.
The starting target accepts seven, with compile acceptance agreeing on **9/21**.
The probes cover qualification, selective operator availability, independent ado
arguments, ordinary local shadows, scoped lets, pattern binds, forbidden names,
missing prefixes and keyword projections. In particular, a final-only do
requires no method lookup (even for an unused missing namespace); empty ado
requires pure and singleton ado requires map, without apply.

Compile acceptance is not enough: the frozen target actually returns guest
exit **0** for the qualified outer-shadow program where native returns 42,
and exit **42** for a record's do-field call where native returns 43.
`/tmp/psrs-qualified-runtime-before-v1/` retains the builds, actual Wasmtime
results and terminal status. Engine stack is pinned to 524288 bytes; build and
engine invocations have 30-second outer bounds. This small observation is not
a full runtime board or a replacement guest-budget measurement.

Additional native probes distinguish do-bind record puns (CannotUseBindWithDo),
do-let pattern bindings (accepted), named do-let declarations (restricted),
and ado binder names (accepted). The shared pattern binding-name traversal
must preserve these distinctions, not ban names across unrelated scopes.

## Additional focused evidence (not a full-board replacement)

The maintained `qualified_sequencing/cases.json` now contains 28 native-reference
cases: 19 accepted and nine rejected. Two additional accepted cases preserve the
exact source bytes of legal names that the former generated wildcard parameter
captured. Five whitespace cases distinguish record projections across newlines
and dedents from invalid gaps after a contiguous proper namespace dot.
The native observations are retained in
`/tmp/psrs-qualified-native-capture-v2/` and
`/tmp/psrs-qualified-native-whitespace-v1/`, alongside the original 21 cases.
The capture-v1 probe used invalid semicolon syntax and is excluded as a setup
failure, rather than counted as semantic evidence.

`/tmp/psrs-qualified-sequencing-v4.log` records six passing driver tests,
including mandatory Wasmtime execution of 17 combined value comparisons, the
two exact-source capture programs and both indexed class operation families.
Strict and lenient entry points also reject the nine negative reference cases
with their source origins and reject both invalid index transitions.
`/tmp/psrs-qualified-native-combined-v2/summary.json` records native compilation
of the same 30 combined-program sources and a Node result of 42, with source
hashes. `/tmp/psrs-qualified-native-indexed-v2/` records the corrected indexed
fixture returning 42 and two `TypesDoNotUnify` rejections. The initial indexed
fixture incorrectly reused a phantom result index; its rejection is retained as
a fixture failure, not a compiler defect.

The earlier prototype's frozen replay agreed on the original 21 compile cases,
and its five-case official diagnosis accepted QualifiedDo, QualifiedAdo, Do,
Ado and RebindableSyntax. These are compile-only observations from an earlier
candidate, not final-source acceptance or a replacement runtime count.
Final mandatory-runtime workspace validation passes 2579 tests with zero
failures and seven ignored tests across 79 targets. The first full run stopped
at the repository source-layout check because `tests.rs` and `tests/` shared a
module name; moving the HIR test root to `tests/mod.rs` corrected that failure.
The complete rerun exits zero, as recorded in
`/tmp/psrs-qualified-final-validation-v1/workspace-summary.json`.
Formatting and all-target Clippy pass. The frozen CLI SHA-256 is
`286b1f503795781cfaeba7afcbd3aa1342d1dc4abf958ac7aecfefc88a0097d8`;
the frozen suite SHA-256 is
`bd6c7276fa3e8dac1673c82a0b70dd2d150b80348bf49bc42130aa2e901cf85f`.
`release-state.json` records terminal success and unchanged compiler/fixture
inputs. Its complete frontend runs measure L1 904/908, L2 failing 78/78 and
passing 409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12. L2 expands
its tracked scope by the two official `CannotUseBindWithDo` cases. The four L1
differences and four passing-resolution P0 blockers are unchanged.
The final frozen replay in `/tmp/psrs-qualified-frozen-replay-v2/` exits zero:
all 28 native-reference cases agree on acceptance and rejection codes, and the
five official compile cases pass. All five SOP comparisons have compatible
cohorts, observed environments and complete matching input fingerprints.
QualifiedDo and QualifiedAdo recover from P5 `NoInstanceFound`; the first
observed pass change is the coarse frontend-to-Core rejection becoming
completion. Canonical artifact comparison remains unavailable.

The final focused official runtime run in
`/tmp/psrs-qualified-runtime-focused-v2/` exits zero and agrees **5/5**, including
both unchanged qualified programs, with no losses. All agreeing guests exit
zero. It finishes in 28.505 seconds with four workers and unchanged limits.
This is a filtered cohort, not a replacement full-board count.
The complete 365-root measurement in `/tmp/psrs-qualified-runtime-full-v1/`
terminates zero in **1741.172 seconds**, agreeing **332/340** with 25 unchanged
FFI exclusions and 74 support sources. Both qualified programs recover; no
agreement is lost and all residual failure observations are unchanged. All
agreeing guests exit zero; no incomplete compiler verdict remains. The engine,
four workers, 10-second guest budget, 524288-byte stack, normal compiler bound,
and BigFunction's compiler-only 8 GiB / 90-second bound are unchanged.
`acceptance-audit.json` verifies all 1269 compiler inputs, 50 separate fixtures,
439 corpus sources, the archived runner and 483 locked library payloads. Its
unified validated input snapshot has 1320 entries. The locked library archive
is `/tmp/psrs-qualified-locked-inputs-v1/`; the lock remains e3ff8e6 /
`fnv1a64-v1:fdb4277b63c2ecb3`. The former fixture manifest also counted
`stdlib.lock.json`; this run counts it among compiler inputs, so no previous
input is omitted. `native-value-audit.json` verifies all native source bytes,
expected values/codes, the combined program and indexed helper hashes.
`reference-source-audit.json` records the exact v0.15.16 do/ado source blobs.
The remaining eight are two P5 typecheck, three P5 kinds, two intentional P0
lex differences and the unchanged TCOMutRec assertion trap. Output is recorded,
not compared with upstream goldens. The final Git-blob association is retained
separately in `committed-input-audit.json` after the topic commit.

## Requirements and evidence

| ID | Requirement | Current evidence | State |
| --- | --- | --- | --- |
| QN-01 | Preserve qualifier, dot, keyword and expression ranges; keyword record projections remain fields. | Four syntax regressions, full workspace and unchanged frozen L1 904/908 with exactly the existing DEC-16 differences. | Verified |
| QN-02 | AST retains lexical scopes; independent ado arguments remain outside the result abstraction. | AST regressions, strict/lenient composition, complete workspace and 28-case frozen native agreement. | Verified |
| QN-03 | Resolve only required operations through ordinary qualified, aliased and local lookup. | Selective-method and missing-prefix native cases agree; ordinary imported indexed classes actually execute. | Verified |
| QN-04 | P4 alone constructs calls; consumers retain child evidence and reject residual sugar. | Consumer/source audits, full workspace and HIR origin/scope/normalized-boundary rejections pass. | Verified |
| QN-05 | Preserve contextual source binder restrictions and rejection origins, with official evidence. | Strict/lenient negative origin checks pass; the two official CannotUseBindWithDo cases agree in frozen L2 78/78. | Verified |
| QN-06 | Execute qualified operations, keyword projections, hygiene and indexed classes; compare native values. | 17 combined values, two exact-source hygiene programs and both indexed operation families execute; wrong index transitions reject, matching native sources and values. | Verified |
| QN-07 | Recover both official programs without regressions under unchanged inventory and budgets. | Input-compatible SOP comparisons, focused 5/5 execution and complete 332/340 runtime agree; exactly both qualified programs recover, with no loss or changed residual failures. | Verified |
| QN-08 | Validate the full topic and update measurements with source/binary input audits. | 2579 mandatory-runtime workspace tests, fmt, Clippy, frontend boards, 33 frozen compile replays, full runtime and 1320-input association pass; broader roadmap rows remain Partial. | Verified |

## Ownership

CST contains syntax only. AST normalizes binding structure without selecting
library calls. P3 uses the ordinary resolver for implicit function references;
no unresolved name or successful-looking placeholder crosses into HIR.
The HIR applicative shape carries exactly the operations required by its arity.
P4 consumes those checked identities, and normalized verification rejects
residual sequencing. P5 does not re-desugar or reinterpret the qualifier.

The existing source string, scalar representation and primitive ABI contracts
are unchanged. This topic does not alter official library algorithms or source
files. Completing a focused slice or passing existing tests does not establish
the full QN-01..QN-08 acceptance or the broader #101 runtime gate.
